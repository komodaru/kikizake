#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::Web::InternetExplorer::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IActiveXUIHandlerSite,
    IActiveXUIHandlerSite2,
    IActiveXUIHandlerSite3,
    IAnchorClick,
    IDispatch,
    IAudioSessionSite,
    ICaretPositionProvider,
    IDithererImpl,
    IDownloadBehavior,
    IDownloadManager,
    IEnumManagerFrames,
    IEnumOpenServiceActivity,
    IEnumOpenServiceActivityCategory,
    IEnumSTATURL,
    IHTMLPersistData,
    IHTMLPersistDataOM,
    IHTMLUserDataOM,
    IHeaderFooter,
    IHeaderFooter2,
    IHomePage,
    IHomePageSetting,
    IIEWebDriverManager,
    IIEWebDriverSite,
    IImageDecodeEventSink,
    IImageDecodeEventSink2,
    IImageDecodeFilter,
    IIntelliForms,
    IInternetExplorerManager,
    IInternetExplorerManager2,
    ILayoutRect,
    IMapMIMEToCLSID,
    IMediaActivityNotifySite,
    IOpenService,
    IOpenServiceActivity,
    IOpenServiceActivityCategory,
    IOpenServiceActivityInput,
    IOpenServiceActivityManager,
    IOpenServiceActivityOutputContext,
    IOpenServiceManager,
    IPersistHistory,
    IPersist,
    IPrintTaskRequestFactory,
    IPrintTaskRequestHandler,
    IScrollableContextMenu,
    IScrollableContextMenu2,
    ISniffStream,
    ISurfacePresenterFlip,
    ISurfacePresenterFlip2,
    ISurfacePresenterFlipBuffer,
    ITargetContainer,
    ITargetEmbedding,
    ITargetFrame,
    ITargetFrame2,
    ITargetFramePriv,
    ITargetFramePriv2,
    ITargetNotify,
    ITargetNotify2,
    ITimer,
    ITimerEx,
    ITimerService,
    ITimerSink,
    ITridentTouchInput,
    IUrlHistoryStg,
    IUrlHistoryStg2,
    IViewObjectPresentFlip,
    IViewObjectPresentFlip2,
    IViewObjectPresentFlipSite2,
    IWebBrowserEventsService,
    IWebBrowserEventsUrlService,
    Iwfolders
)]
#[derive(Default)]
struct InternetExplorerContractMock {
    invocations: AtomicUsize,
}

impl InternetExplorerContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(InternetExplorerContractMock_Impl);

impl IActiveXUIHandlerSite_Impl for InternetExplorerContractMock_Impl {
    fn CreateScrollableContextMenu(&self) -> windows_core::Result<IScrollableContextMenu> {
        self.not_implemented()
    }
    fn PickFileAndGetResult(&self, filepicker: windows_core::Ref<'_, windows_core::IUnknown>, allowmultipleselections: windows_core::BOOL) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IActiveXUIHandlerSite2_Impl for InternetExplorerContractMock_Impl {
    fn AddSuspensionExemption(&self) -> windows_core::Result<u64> {
        self.not_implemented()
    }
    fn RemoveSuspensionExemption(&self, ullcookie: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IActiveXUIHandlerSite3_Impl for InternetExplorerContractMock_Impl {
    fn MessageBoxW(&self, hwnd: windows::Win32::Foundation::HWND, text: &windows_core::PCWSTR, caption: &windows_core::PCWSTR, r#type: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IAnchorClick_Impl for InternetExplorerContractMock_Impl {
    fn ProcOnClick(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAudioSessionSite_Impl for InternetExplorerContractMock_Impl {
    fn GetAudioSessionGuid(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn OnAudioStreamCreated(&self, endpointid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAudioStreamDestroyed(&self, endpointid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICaretPositionProvider_Impl for InternetExplorerContractMock_Impl {
    fn GetCaretPosition(&self, pptcaret: *mut windows::Win32::Foundation::POINT, pflheight: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDithererImpl_Impl for InternetExplorerContractMock_Impl {
    fn SetDestColorTable(&self, ncolors: u32, prgbcolors: *const windows::Win32::Graphics::Gdi::RGBQUAD) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEventSink(&self, peventsink: windows_core::Ref<'_, IImageDecodeEventSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDownloadBehavior_Impl for InternetExplorerContractMock_Impl {
    fn startDownload(&self, bstrurl: &windows_core::BSTR, pdispcallback: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDownloadManager_Impl for InternetExplorerContractMock_Impl {
    fn Download(&self, pmk: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, dwbindverb: u32, grfbindf: i32, pbindinfo: *const windows::Win32::System::Com::BINDINFO, pszheaders: &windows_core::PCWSTR, pszredir: &windows_core::PCWSTR, uicp: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumManagerFrames_Impl for InternetExplorerContractMock_Impl {
    fn Next(&self, celt: u32, ppwindows: *mut *mut windows::Win32::Foundation::HWND, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumManagerFrames> {
        self.not_implemented()
    }
}

impl IEnumOpenServiceActivity_Impl for InternetExplorerContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<IOpenServiceActivity>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumOpenServiceActivity> {
        self.not_implemented()
    }
}

impl IEnumOpenServiceActivityCategory_Impl for InternetExplorerContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<IOpenServiceActivityCategory>, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumOpenServiceActivityCategory> {
        self.not_implemented()
    }
}

impl IEnumSTATURL_Impl for InternetExplorerContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut STATURL, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumSTATURL> {
        self.not_implemented()
    }
    fn SetFilter(&self, poszfilter: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHTMLPersistData_Impl for InternetExplorerContractMock_Impl {
    fn save(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, ltype: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn load(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>, ltype: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn queryType(&self, ltype: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IHTMLPersistDataOM_Impl for InternetExplorerContractMock_Impl {
    fn XMLDocument(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn getAttribute(&self, name: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn setAttribute(&self, name: &windows_core::BSTR, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn removeAttribute(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHTMLUserDataOM_Impl for InternetExplorerContractMock_Impl {
    fn XMLDocument(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn save(&self, strname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn load(&self, strname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getAttribute(&self, name: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn setAttribute(&self, name: &windows_core::BSTR, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn removeAttribute(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setexpires(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn expires(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IHeaderFooter_Impl for InternetExplorerContractMock_Impl {
    fn htmlHead(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn htmlFoot(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SettextHead(&self, v: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn textHead(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SettextFoot(&self, v: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn textFoot(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Setpage(&self, v: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn page(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetpageTotal(&self, v: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn pageTotal(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetURL(&self, v: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn URL(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Settitle(&self, v: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn title(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetdateShort(&self, v: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn dateShort(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetdateLong(&self, v: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn dateLong(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SettimeShort(&self, v: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn timeShort(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SettimeLong(&self, v: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn timeLong(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IHeaderFooter2_Impl for InternetExplorerContractMock_Impl {
    fn Setfont(&self, v: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn font(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IHomePage_Impl for InternetExplorerContractMock_Impl {
    fn navigateHomePage(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setHomePage(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn isHomePage(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IHomePageSetting_Impl for InternetExplorerContractMock_Impl {
    fn SetHomePage(&self, hwnd: windows::Win32::Foundation::HWND, homepageuri: &windows_core::PCWSTR, brandingmessage: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsHomePage(&self, uri: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetHomePageToBrowserDefault(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIEWebDriverManager_Impl for InternetExplorerContractMock_Impl {
    fn ExecuteCommand(&self, command: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IIEWebDriverSite_Impl for InternetExplorerContractMock_Impl {
    fn WindowOperation(&self, operationcode: u32, hwnd: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DetachWebdriver(&self, punkwd: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCapabilityValue(&self, punkwd: windows_core::Ref<'_, windows_core::IUnknown>, capname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IImageDecodeEventSink_Impl for InternetExplorerContractMock_Impl {
    fn GetSurface(&self, nwidth: i32, nheight: i32, bfid: *const windows_core::GUID, npasses: u32, dwhints: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn OnBeginDecode(&self, pdwevents: *mut u32, pnformats: *mut u32, ppformats: *mut *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnBitsComplete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDecodeComplete(&self, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPalette(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnProgress(&self, pbounds: *const windows::Win32::Foundation::RECT, bcomplete: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IImageDecodeEventSink2_Impl for InternetExplorerContractMock_Impl {
    fn IsAlphaPremultRequired(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IImageDecodeFilter_Impl for InternetExplorerContractMock_Impl {
    fn Initialize(&self, peventsink: windows_core::Ref<'_, IImageDecodeEventSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Process(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Terminate(&self, hrstatus: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IIntelliForms_Impl for InternetExplorerContractMock_Impl {
    fn enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Setenabled(&self, bval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInternetExplorerManager_Impl for InternetExplorerContractMock_Impl {
    fn CreateObject(&self, dwconfig: u32, pszurl: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInternetExplorerManager2_Impl for InternetExplorerContractMock_Impl {
    fn EnumFrameWindows(&self) -> windows_core::Result<IEnumManagerFrames> {
        self.not_implemented()
    }
}

impl ILayoutRect_Impl for InternetExplorerContractMock_Impl {
    fn SetnextRect(&self, bstrelementid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn nextRect(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetcontentSrc(&self, varcontentsrc: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn contentSrc(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SethonorPageBreaks(&self, v: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn honorPageBreaks(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SethonorPageRules(&self, v: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn honorPageRules(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetnextRectElement(&self, pelem: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn nextRectElement(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn contentDocument(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IMapMIMEToCLSID_Impl for InternetExplorerContractMock_Impl {
    fn EnableDefaultMappings(&self, benable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MapMIMEToCLSID(&self, pszmimetype: &windows_core::PCWSTR, pclsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMapping(&self, pszmimetype: &windows_core::PCWSTR, dwmapmode: u32, clsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMediaActivityNotifySite_Impl for InternetExplorerContractMock_Impl {
    fn OnMediaActivityStarted(&self, mediaactivitytype: MEDIA_ACTIVITY_NOTIFY_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMediaActivityStopped(&self, mediaactivitytype: MEDIA_ACTIVITY_NOTIFY_TYPE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOpenService_Impl for InternetExplorerContractMock_Impl {
    fn IsDefault(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetDefault(&self, fdefault: windows_core::BOOL, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IOpenServiceActivity_Impl for InternetExplorerContractMock_Impl {
    fn Execute(&self, pinput: windows_core::Ref<'_, IOpenServiceActivityInput>, poutput: windows_core::Ref<'_, IOpenServiceActivityOutputContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanExecute(&self, pinput: windows_core::Ref<'_, IOpenServiceActivityInput>, poutput: windows_core::Ref<'_, IOpenServiceActivityOutputContext>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CanExecuteType(&self, r#type: OpenServiceActivityContentType) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Preview(&self, pinput: windows_core::Ref<'_, IOpenServiceActivityInput>, poutput: windows_core::Ref<'_, IOpenServiceActivityOutputContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanPreview(&self, pinput: windows_core::Ref<'_, IOpenServiceActivityInput>, poutput: windows_core::Ref<'_, IOpenServiceActivityOutputContext>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CanPreviewType(&self, r#type: OpenServiceActivityContentType) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetStatusText(&self, pinput: windows_core::Ref<'_, IOpenServiceActivityInput>) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetHomepageUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCategoryName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetIconPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetIcon(&self, fsmallicon: windows_core::BOOL) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::HICON> {
        self.not_implemented()
    }
    fn GetDescriptionFilePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDownloadUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetInstallUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOpenServiceActivityCategory_Impl for InternetExplorerContractMock_Impl {
    fn HasDefaultActivity(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetDefaultActivity(&self) -> windows_core::Result<IOpenServiceActivity> {
        self.not_implemented()
    }
    fn SetDefaultActivity(&self, pactivity: windows_core::Ref<'_, IOpenServiceActivity>, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetActivityEnumerator(&self, pinput: windows_core::Ref<'_, IOpenServiceActivityInput>, poutput: windows_core::Ref<'_, IOpenServiceActivityOutputContext>) -> windows_core::Result<IEnumOpenServiceActivity> {
        self.not_implemented()
    }
}

impl IOpenServiceActivityInput_Impl for InternetExplorerContractMock_Impl {
    fn GetVariable(&self, pwzvariablename: &windows_core::PCWSTR, pwzvariabletype: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn HasVariable(&self, pwzvariablename: &windows_core::PCWSTR, pwzvariabletype: &windows_core::PCWSTR) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<OpenServiceActivityContentType> {
        self.not_implemented()
    }
}

impl IOpenServiceActivityManager_Impl for InternetExplorerContractMock_Impl {
    fn GetCategoryEnumerator(&self, etype: OpenServiceActivityContentType) -> windows_core::Result<IEnumOpenServiceActivityCategory> {
        self.not_implemented()
    }
    fn GetActivityByID(&self, pwzactivityid: &windows_core::PCWSTR) -> windows_core::Result<IOpenServiceActivity> {
        self.not_implemented()
    }
    fn GetActivityByHomepageAndCategory(&self, pwzhomepage: &windows_core::PCWSTR, pwzcategory: &windows_core::PCWSTR) -> windows_core::Result<IOpenServiceActivity> {
        self.not_implemented()
    }
    fn GetVersionCookie(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IOpenServiceActivityOutputContext_Impl for InternetExplorerContractMock_Impl {
    fn Navigate(&self, pwzuri: &windows_core::PCWSTR, pwzmethod: &windows_core::PCWSTR, pwzheaders: &windows_core::PCWSTR, ppostdata: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanNavigate(&self, pwzuri: &windows_core::PCWSTR, pwzmethod: &windows_core::PCWSTR, pwzheaders: &windows_core::PCWSTR, ppostdata: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IOpenServiceManager_Impl for InternetExplorerContractMock_Impl {
    fn InstallService(&self, pwzserviceurl: &windows_core::PCWSTR) -> windows_core::Result<IOpenService> {
        self.not_implemented()
    }
    fn UninstallService(&self, pservice: windows_core::Ref<'_, IOpenService>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetServiceByID(&self, pwzid: &windows_core::PCWSTR) -> windows_core::Result<IOpenService> {
        self.not_implemented()
    }
}

impl IPersistHistory_Impl for InternetExplorerContractMock_Impl {
    fn LoadHistory(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveHistory(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPositionCookie(&self, dwpositioncookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPositionCookie(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IPersist_Impl for InternetExplorerContractMock_Impl {
    fn GetClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IPrintTaskRequestFactory_Impl for InternetExplorerContractMock_Impl {
    fn CreatePrintTaskRequest(&self, pprinttaskrequesthandler: windows_core::Ref<'_, IPrintTaskRequestHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrintTaskRequestHandler_Impl for InternetExplorerContractMock_Impl {
    fn HandlePrintTaskRequest(&self, pprinttaskrequest: windows_core::Ref<'_, windows_core::IInspectable>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IScrollableContextMenu_Impl for InternetExplorerContractMock_Impl {
    fn AddItem(&self, itemtext: &windows_core::PCWSTR, cmdid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowModal(&self, x: i32, y: i32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IScrollableContextMenu2_Impl for InternetExplorerContractMock_Impl {
    fn AddSeparator(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPlacement(&self, scmp: SCROLLABLECONTEXTMENU_PLACEMENT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISniffStream_Impl for InternetExplorerContractMock_Impl {
    fn Init(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Peek(&self, pbuffer: *mut core::ffi::c_void, nbytes: u32, pnbytesread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISurfacePresenterFlip_Impl for InternetExplorerContractMock_Impl {
    fn Present(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBuffer(&self, backbufferindex: u32, riid: *const windows_core::GUID, ppbuffer: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISurfacePresenterFlip2_Impl for InternetExplorerContractMock_Impl {
    fn SetRotation(&self, dxgirotation: windows::Win32::Graphics::Dxgi::Common::DXGI_MODE_ROTATION) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISurfacePresenterFlipBuffer_Impl for InternetExplorerContractMock_Impl {
    fn BeginDraw(&self, riid: *const windows_core::GUID, ppbuffer: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndDraw(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITargetContainer_Impl for InternetExplorerContractMock_Impl {
    fn GetFrameUrl(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetFramesContainer(&self) -> windows_core::Result<windows::Win32::System::Ole::IOleContainer> {
        self.not_implemented()
    }
}

impl ITargetEmbedding_Impl for InternetExplorerContractMock_Impl {
    fn GetTargetFrame(&self) -> windows_core::Result<ITargetFrame> {
        self.not_implemented()
    }
}

impl ITargetFrame_Impl for InternetExplorerContractMock_Impl {
    fn SetFrameName(&self, pszframename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFrameName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetParentFrame(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn FindFrame(&self, psztargetname: &windows_core::PCWSTR, ppunkcontextframe: windows_core::Ref<'_, windows_core::IUnknown>, dwflags: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetFrameSrc(&self, pszframesrc: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFrameSrc(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetFramesContainer(&self) -> windows_core::Result<windows::Win32::System::Ole::IOleContainer> {
        self.not_implemented()
    }
    fn SetFrameOptions(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFrameOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFrameMargins(&self, dwwidth: u32, dwheight: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFrameMargins(&self, pdwwidth: *mut u32, pdwheight: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteNavigate(&self, clength: u32, puldata: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnChildFrameActivate(&self, punkchildframe: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnChildFrameDeactivate(&self, punkchildframe: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITargetFrame2_Impl for InternetExplorerContractMock_Impl {
    fn SetFrameName(&self, pszframename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFrameName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetParentFrame(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetFrameSrc(&self, pszframesrc: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFrameSrc(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetFramesContainer(&self) -> windows_core::Result<windows::Win32::System::Ole::IOleContainer> {
        self.not_implemented()
    }
    fn SetFrameOptions(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFrameOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFrameMargins(&self, dwwidth: u32, dwheight: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFrameMargins(&self, pdwwidth: *mut u32, pdwheight: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindFrame(&self, psztargetname: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetTargetAlias(&self, psztargetname: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ITargetFramePriv_Impl for InternetExplorerContractMock_Impl {
    fn FindFrameDownwards(&self, psztargetname: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn FindFrameInContext(&self, psztargetname: &windows_core::PCWSTR, punkcontextframe: windows_core::Ref<'_, windows_core::IUnknown>, dwflags: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn OnChildFrameActivate(&self, punkchildframe: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnChildFrameDeactivate(&self, punkchildframe: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NavigateHack(&self, grfhlnf: u32, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, pibsc: windows_core::Ref<'_, windows::Win32::System::Com::IBindStatusCallback>, psztargetname: &windows_core::PCWSTR, pszurl: &windows_core::PCWSTR, pszlocation: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindBrowserByIndex(&self, dwid: u32) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ITargetFramePriv2_Impl for InternetExplorerContractMock_Impl {
    fn AggregatedNavigation2(&self, grfhlnf: u32, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, pibsc: windows_core::Ref<'_, windows::Win32::System::Com::IBindStatusCallback>, psztargetname: &windows_core::PCWSTR, puri: windows_core::Ref<'_, windows::Win32::System::Com::IUri>, pszlocation: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITargetNotify_Impl for InternetExplorerContractMock_Impl {
    fn OnCreate(&self, punkdestination: windows_core::Ref<'_, windows_core::IUnknown>, cbcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnReuse(&self, punkdestination: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITargetNotify2_Impl for InternetExplorerContractMock_Impl {
    fn GetOptionString(&self, pbstroptions: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITimer_Impl for InternetExplorerContractMock_Impl {
    fn Advise(&self, vtimemin: &windows::Win32::System::Variant::VARIANT, vtimemax: &windows::Win32::System::Variant::VARIANT, vtimeinterval: &windows::Win32::System::Variant::VARIANT, dwflags: u32, ptimersink: windows_core::Ref<'_, ITimerSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Freeze(&self, ffreeze: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTime(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ITimerEx_Impl for InternetExplorerContractMock_Impl {
    fn SetMode(&self, dwmode: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITimerService_Impl for InternetExplorerContractMock_Impl {
    fn CreateTimer(&self, preferencetimer: windows_core::Ref<'_, ITimer>) -> windows_core::Result<ITimer> {
        self.not_implemented()
    }
    fn GetNamedTimer(&self, rguidname: *const windows_core::GUID) -> windows_core::Result<ITimer> {
        self.not_implemented()
    }
    fn SetNamedTimerReference(&self, rguidname: *const windows_core::GUID, preferencetimer: windows_core::Ref<'_, ITimer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITimerSink_Impl for InternetExplorerContractMock_Impl {
    fn OnTimer(&self, vtimeadvise: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITridentTouchInput_Impl for InternetExplorerContractMock_Impl {
    fn OnPointerMessage(&self, msg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUrlHistoryStg_Impl for InternetExplorerContractMock_Impl {
    fn AddUrl(&self, pocsurl: &windows_core::PCWSTR, pocstitle: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteUrl(&self, pocsurl: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryUrl(&self, pocsurl: &windows_core::PCWSTR, dwflags: u32, lpstaturl: *mut STATURL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BindToObject(&self, pocsurl: &windows_core::PCWSTR, riid: *const windows_core::GUID, ppvout: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumUrls(&self) -> windows_core::Result<IEnumSTATURL> {
        self.not_implemented()
    }
}

impl IUrlHistoryStg2_Impl for InternetExplorerContractMock_Impl {
    fn AddUrlAndNotify(&self, pocsurl: &windows_core::PCWSTR, pocstitle: &windows_core::PCWSTR, dwflags: u32, fwritehistory: windows_core::BOOL, poctnotify: windows_core::Ref<'_, windows::Win32::System::Ole::IOleCommandTarget>, punkisfolder: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearHistory(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IViewObjectPresentFlip_Impl for InternetExplorerContractMock_Impl {
    fn NotifyRender(&self, frecreatepresenter: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenderObjectToBitmap(&self, pbitmap: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenderObjectToSharedBuffer(&self, pbuffer: windows_core::Ref<'_, ISurfacePresenterFlipBuffer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IViewObjectPresentFlip2_Impl for InternetExplorerContractMock_Impl {
    fn NotifyLeavingView(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IViewObjectPresentFlipSite2_Impl for InternetExplorerContractMock_Impl {
    fn GetRotationForCurrentOutput(&self) -> windows_core::Result<windows::Win32::Graphics::Dxgi::Common::DXGI_MODE_ROTATION> {
        self.not_implemented()
    }
}

impl IWebBrowserEventsService_Impl for InternetExplorerContractMock_Impl {
    fn FireBeforeNavigate2Event(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn FireNavigateComplete2Event(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FireDownloadBeginEvent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FireDownloadCompleteEvent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FireDocumentCompleteEvent(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWebBrowserEventsUrlService_Impl for InternetExplorerContractMock_Impl {
    fn GetUrlForEvents(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl Iwfolders_Impl for InternetExplorerContractMock_Impl {
    fn navigate(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn navigateFrame(&self, bstrurl: &windows_core::BSTR, bstrtargetframe: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn navigateNoSite(&self, bstrurl: &windows_core::BSTR, bstrtargetframe: &windows_core::BSTR, dwhwnd: u32, pwb: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn internetexplorer_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(InternetExplorerContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IActiveXUIHandlerSite>();
            let _ = (interface.vtable().CreateScrollableContextMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PickFileAndGetResult)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveXUIHandlerSite2>();
            let _ = (interface.vtable().AddSuspensionExemption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSuspensionExemption)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IActiveXUIHandlerSite3>();
            let _ = (interface.vtable().MessageBoxW)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAnchorClick>();
            let _ = (interface.vtable().ProcOnClick)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAudioSessionSite>();
            let _ = (interface.vtable().GetAudioSessionGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnAudioStreamCreated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnAudioStreamDestroyed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICaretPositionProvider>();
            let _ = (interface.vtable().GetCaretPosition)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDithererImpl>();
            let _ = (interface.vtable().SetDestColorTable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventSink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDownloadBehavior>();
            let _ = (interface.vtable().startDownload)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDownloadManager>();
            let _ = (interface.vtable().Download)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumManagerFrames>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumOpenServiceActivity>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumOpenServiceActivityCategory>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumSTATURL>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFilter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPersistData>();
            let _ = (interface.vtable().save)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().load)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().queryType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPersistDataOM>();
            let _ = (interface.vtable().XMLDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLUserDataOM>();
            let _ = (interface.vtable().XMLDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().save)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().load)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setexpires)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().expires)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHeaderFooter>();
            let _ = (interface.vtable().htmlHead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().htmlFoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextHead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textHead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextFoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textFoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setpage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().page)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpageTotal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageTotal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().URL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdateShort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dateShort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdateLong)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dateLong)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettimeShort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().timeShort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettimeLong)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().timeLong)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHeaderFooter2>();
            let _ = (interface.vtable().Setfont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().font)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHomePage>();
            let _ = (interface.vtable().navigateHomePage)(interface.as_raw());
            let _ = (interface.vtable().setHomePage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isHomePage)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHomePageSetting>();
            let _ = (interface.vtable().SetHomePage)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsHomePage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHomePageToBrowserDefault)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IIEWebDriverManager>();
            let _ = (interface.vtable().ExecuteCommand)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IIEWebDriverSite>();
            let _ = (interface.vtable().WindowOperation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DetachWebdriver)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCapabilityValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IImageDecodeEventSink>();
            let _ = (interface.vtable().GetSurface)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnBeginDecode)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnBitsComplete)(interface.as_raw());
            let _ = (interface.vtable().OnDecodeComplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnPalette)(interface.as_raw());
            let _ = (interface.vtable().OnProgress)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IImageDecodeEventSink2>();
            let _ = (interface.vtable().IsAlphaPremultRequired)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IImageDecodeFilter>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Process)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Terminate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIntelliForms>();
            let _ = (interface.vtable().enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setenabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetExplorerManager>();
            let _ = (interface.vtable().CreateObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInternetExplorerManager2>();
            let _ = (interface.vtable().EnumFrameWindows)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ILayoutRect>();
            let _ = (interface.vtable().SetnextRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcontentSrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentSrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SethonorPageBreaks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().honorPageBreaks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SethonorPageRules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().honorPageRules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnextRectElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextRectElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentDocument)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMapMIMEToCLSID>();
            let _ = (interface.vtable().EnableDefaultMappings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MapMIMEToCLSID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMediaActivityNotifySite>();
            let _ = (interface.vtable().OnMediaActivityStarted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnMediaActivityStopped)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpenService>();
            let _ = (interface.vtable().IsDefault)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefault)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpenServiceActivity>();
            let _ = (interface.vtable().Execute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CanExecute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CanExecuteType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Preview)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CanPreview)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CanPreviewType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStatusText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHomepageUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCategoryName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIconPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIcon)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDescriptionFilePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDownloadUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInstallUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpenServiceActivityCategory>();
            let _ = (interface.vtable().HasDefaultActivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultActivity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultActivity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetActivityEnumerator)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpenServiceActivityInput>();
            let _ = (interface.vtable().GetVariable)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HasVariable)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpenServiceActivityManager>();
            let _ = (interface.vtable().GetCategoryEnumerator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActivityByID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetActivityByHomepageAndCategory)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionCookie)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpenServiceActivityOutputContext>();
            let _ = (interface.vtable().Navigate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CanNavigate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpenServiceManager>();
            let _ = (interface.vtable().InstallService)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UninstallService)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetServiceByID)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistHistory>();
            let _ = (interface.vtable().LoadHistory)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveHistory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPositionCookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPositionCookie)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersist>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintTaskRequestFactory>();
            let _ = (interface.vtable().CreatePrintTaskRequest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrintTaskRequestHandler>();
            let _ = (interface.vtable().HandlePrintTaskRequest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IScrollableContextMenu>();
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowModal)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IScrollableContextMenu2>();
            let _ = (interface.vtable().AddSeparator)(interface.as_raw());
            let _ = (interface.vtable().SetPlacement)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISniffStream>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Peek)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISurfacePresenterFlip>();
            let _ = (interface.vtable().Present)(interface.as_raw());
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISurfacePresenterFlip2>();
            let _ = (interface.vtable().SetRotation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISurfacePresenterFlipBuffer>();
            let _ = (interface.vtable().BeginDraw)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().EndDraw)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITargetContainer>();
            let _ = (interface.vtable().GetFrameUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFramesContainer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITargetEmbedding>();
            let _ = (interface.vtable().GetTargetFrame)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITargetFrame>();
            let _ = (interface.vtable().SetFrameName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrameName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParentFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindFrame)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFrameSrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrameSrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFramesContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrameOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrameOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrameMargins)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFrameMargins)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoteNavigate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnChildFrameActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnChildFrameDeactivate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITargetFrame2>();
            let _ = (interface.vtable().SetFrameName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrameName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParentFrame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrameSrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrameSrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFramesContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrameOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFrameOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFrameMargins)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFrameMargins)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindFrame)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTargetAlias)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITargetFramePriv>();
            let _ = (interface.vtable().FindFrameDownwards)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindFrameInContext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnChildFrameActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnChildFrameDeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NavigateHack)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindBrowserByIndex)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITargetFramePriv2>();
            let _ = (interface.vtable().AggregatedNavigation2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITargetNotify>();
            let _ = (interface.vtable().OnCreate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnReuse)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITargetNotify2>();
            let _ = (interface.vtable().GetOptionString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITimer>();
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Freeze)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITimerEx>();
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITimerService>();
            let _ = (interface.vtable().CreateTimer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNamedTimer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetNamedTimerReference)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITimerSink>();
            let _ = (interface.vtable().OnTimer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITridentTouchInput>();
            let _ = (interface.vtable().OnPointerMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUrlHistoryStg>();
            let _ = (interface.vtable().AddUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteUrl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BindToObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumUrls)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUrlHistoryStg2>();
            let _ = (interface.vtable().AddUrlAndNotify)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearHistory)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IViewObjectPresentFlip>();
            let _ = (interface.vtable().NotifyRender)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RenderObjectToBitmap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RenderObjectToSharedBuffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewObjectPresentFlip2>();
            let _ = (interface.vtable().NotifyLeavingView)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IViewObjectPresentFlipSite2>();
            let _ = (interface.vtable().GetRotationForCurrentOutput)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebBrowserEventsService>();
            let _ = (interface.vtable().FireBeforeNavigate2Event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FireNavigateComplete2Event)(interface.as_raw());
            let _ = (interface.vtable().FireDownloadBeginEvent)(interface.as_raw());
            let _ = (interface.vtable().FireDownloadCompleteEvent)(interface.as_raw());
            let _ = (interface.vtable().FireDocumentCompleteEvent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWebBrowserEventsUrlService>();
            let _ = (interface.vtable().GetUrlForEvents)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<Iwfolders>();
            let _ = (interface.vtable().navigate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().navigateFrame)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().navigateNoSite)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        241,
        "every cataloged Windows.Win32.Web.InternetExplorer COM method and required base vtable slot was dispatched"
    );
}
