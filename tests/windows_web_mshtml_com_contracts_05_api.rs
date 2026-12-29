#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use win32_contract_bindings::Windows::Win32::System::Com::*;
use win32_contract_bindings::Windows::Win32::Web::MsHtml::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IBFCacheable,
    IDOMCloseEvent,
    IDispatch,
    IDOMMSAnimationEvent,
    IDOMMessageEvent,
    IDOMNodeIterator,
    IDOMSiteModeEvent,
    IDOMTreeWalker,
    IDOMXmlSerializer,
    IDeveloperConsoleMessageReceiver,
    IElementBehavior,
    IElementBehaviorCategory,
    IElementBehaviorSiteOM2,
    IElementBehaviorSiteOM,
    IElementBehaviorSubmit,
    IEventTarget,
    IGetSVGDocument,
    IHTMLAreasCollection,
    IHTMLBaseElement2,
    IHTMLBlockElement2,
    IHTMLBookmarkCollection,
    IHTMLButtonElement,
    IHTMLCSSMediaRule,
    IHTMLChangeLog,
    IHTMLComputedStyle,
    IHTMLCurrentStyle3,
    IHTMLDDElement,
    IHTMLDOMAttribute4,
    IHTMLDOMNode2,
    IHTMLDOMTextNode2,
    IHTMLDatabinding,
    IHTMLDivElement,
    IHTMLDocument6,
    IHTMLDocument7,
    IHTMLElement,
    IHTMLElementAppliedStyles,
    IHTMLEventObj4,
    IHTMLFormElement2,
    IHTMLFrameElement,
    IHTMLHtmlElement,
    IHTMLIFrameElement2,
    IHTMLInputFileElement,
    IHTMLInputImage,
    IHTMLLegendElement2,
    IHTMLListElement2,
    IHTMLMSImgElement,
    IHTMLMarqueeElement,
    IHTMLNamespace,
    IHTMLOListElement,
    IHTMLOptionElement,
    IHTMLOptionElement4,
    IHTMLPerformance,
    IHTMLRect,
    IHTMLRuleStyle6,
    IHTMLScreen4,
    IHTMLScriptElement2,
    IHTMLSelectElement6,
    IHTMLSelectElementEx,
    IHTMLStyle2,
    IHTMLStyleElement,
    IHTMLStyleElement2,
    IHTMLStyleMedia,
    IHTMLStyleSheetRulesCollection,
    IHTMLTableCaption,
    IHTMLTableRow,
    IHTMLTableSection,
    IHTMLTableSection3,
    IHTMLTextAreaElement,
    IHTMLTitleElement,
    IHTMLWindow7,
    IHighlightRenderingServices,
    IHostBehaviorInit,
    ILineInfo,
    IMarkupContainer2,
    IMarkupContainer,
    IMarkupPointer,
    ISVGAnimatedBoolean,
    ISVGAnimatedNumberList,
    ISVGAnimatedPathData,
    ISVGClipPathElement,
    ISVGDocument,
    ISVGFitToViewBox,
    ISVGLength,
    ISVGLinearGradientElement,
    ISVGLocatable,
    ISVGMarkerElement,
    ISVGMatrix,
    ISVGPathSegCurvetoCubicAbs,
    ISVGPathSegCurvetoQuadraticSmoothAbs,
    ISVGPathSegLinetoVerticalRel,
    ISVGPreserveAspectRatio,
    ISVGSVGElement,
    ISVGStringList,
    IScriptEventHandlerSourceInfo,
    IViewObjectPrint,
    IWebGeocoordinates,
    IWebGeoposition
)]
#[derive(Default)]
struct MsHtmlContractMock05 {
    invocations: AtomicUsize,
}

impl MsHtmlContractMock05_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IBFCacheable_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn EnterBFCache(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ExitBFCache(&self) -> windows_core::Result<()>;);
}

impl IDOMCloseEvent_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn wasClean(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn initCloseEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, wasclean: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, code: i32, reason: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IDispatch_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn GetTypeInfoCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetTypeInfo(&self, itinfo: u32, lcid: u32) -> windows_core::Result<ITypeInfo>;);
    impl_com_contract_result_method!(fn GetIDsOfNames(&self, riid: *const windows_core::GUID, rgsznames: *const windows_core::PCWSTR, cnames: u32, lcid: u32, rgdispid: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invoke(&self, dispidmember: i32, riid: *const windows_core::GUID, lcid: u32, wflags: win32_contract_bindings::Windows::Win32::System::Com::DISPATCH_FLAGS, pdispparams: *const win32_contract_bindings::Windows::Win32::System::Com::DISPPARAMS, pvarresult: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pexcepinfo: *mut win32_contract_bindings::Windows::Win32::System::Com::EXCEPINFO, puargerr: *mut u32) -> windows_core::Result<()>;);
}

impl IDOMMSAnimationEvent_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn animationName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn elapsedTime(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn initMSAnimationEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, animationname: &windows_core::BSTR, elapsedtime: f32) -> windows_core::Result<()>;);
}

impl IDOMMessageEvent_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn origin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn source(&self) -> windows_core::Result<IHTMLWindow2>;);
    impl_com_contract_result_method!(fn initMessageEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, data: &windows_core::BSTR, origin: &windows_core::BSTR, lasteventid: &windows_core::BSTR, source: windows_core::Ref<'_, IHTMLWindow2>) -> windows_core::Result<()>;);
}

impl IDOMNodeIterator_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn root(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn whatToShow(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn filter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn expandEntityReferences(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn nextNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn previousNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn detach(&self) -> windows_core::Result<()>;);
}

impl IDOMSiteModeEvent_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn buttonID(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn actionURL(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDOMTreeWalker_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn root(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn whatToShow(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn filter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn expandEntityReferences(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn putref_currentNode(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn currentNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn parentNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn firstChild(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn lastChild(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn previousSibling(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn nextSibling(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn previousNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn nextNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IDOMXmlSerializer_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn serializeToString(&self, pnode: windows_core::Ref<'_, IHTMLDOMNode>) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDeveloperConsoleMessageReceiver_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Write(&self, source: &windows_core::PCWSTR, level: win32_contract_bindings::Windows::Win32::Web::MsHtml::DEV_CONSOLE_MESSAGE_LEVEL, messageid: i32, messagetext: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteWithUrl(&self, source: &windows_core::PCWSTR, level: win32_contract_bindings::Windows::Win32::Web::MsHtml::DEV_CONSOLE_MESSAGE_LEVEL, messageid: i32, messagetext: &windows_core::PCWSTR, fileurl: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteWithUrlAndLine(&self, source: &windows_core::PCWSTR, level: win32_contract_bindings::Windows::Win32::Web::MsHtml::DEV_CONSOLE_MESSAGE_LEVEL, messageid: i32, messagetext: &windows_core::PCWSTR, fileurl: &windows_core::PCWSTR, line: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn WriteWithUrlLineAndColumn(&self, source: &windows_core::PCWSTR, level: win32_contract_bindings::Windows::Win32::Web::MsHtml::DEV_CONSOLE_MESSAGE_LEVEL, messageid: i32, messagetext: &windows_core::PCWSTR, fileurl: &windows_core::PCWSTR, line: u32, column: u32) -> windows_core::Result<()>;);
}

impl IElementBehavior_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Init(&self, pbehaviorsite: windows_core::Ref<'_, IElementBehaviorSite>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Notify(&self, levent: i32, pvar: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Detach(&self) -> windows_core::Result<()>;);
}

impl IElementBehaviorCategory_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn GetCategory(&self) -> windows_core::Result<windows_core::PWSTR>;);
}

impl IElementBehaviorSiteOM2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn GetDefaults(&self) -> windows_core::Result<IHTMLElementDefaults>;);
}

impl IElementBehaviorSiteOM_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn RegisterEvent(&self, pchevent: &windows_core::PCWSTR, lflags: i32) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn GetEventCookie(&self, pchevent: &windows_core::PCWSTR) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn FireEvent(&self, lcookie: i32, peventobject: windows_core::Ref<'_, IHTMLEventObj>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateEventObject(&self) -> windows_core::Result<IHTMLEventObj>;);
    impl_com_contract_result_method!(fn RegisterName(&self, pchname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterUrn(&self, pchurn: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IElementBehaviorSubmit_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn GetSubmitInfo(&self, psubmitdata: windows_core::Ref<'_, IHTMLSubmitData>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
}

impl IEventTarget_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn addEventListener(&self, r#type: &windows_core::BSTR, listener: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, usecapture: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn removeEventListener(&self, r#type: &windows_core::BSTR, listener: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, usecapture: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dispatchEvent(&self, evt: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMEvent>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IGetSVGDocument_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn getSVGDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLAreasCollection_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setlength(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, name: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, index: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn tags(&self, tagname: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn add(&self, element: windows_core::Ref<'_, IHTMLElement>, before: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn remove(&self, index: i32) -> windows_core::Result<()>;);
}

impl IHTMLBaseElement2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLBlockElement2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setcite(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cite(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLBookmarkCollection_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLButtonElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setstatus(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn status(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setdisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn disabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<IHTMLFormElement>;);
    impl_com_contract_result_method!(fn createTextRange(&self) -> windows_core::Result<IHTMLTxtRange>;);
}

impl IHTMLCSSMediaRule_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setmedia(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn media(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn cssRules(&self) -> windows_core::Result<IHTMLStyleSheetRulesCollection>;);
    impl_com_contract_result_method!(fn insertRule(&self, bstrrule: &windows_core::BSTR, lindex: i32) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn deleteRule(&self, lindex: i32) -> windows_core::Result<()>;);
}

impl IHTMLChangeLog_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn GetNextChange(&self, pbbuffer: *const u8, nbuffersize: i32) -> windows_core::Result<i32>;);
}

impl IHTMLComputedStyle_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn bold(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn italic(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn underline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn overline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn strikeOut(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn subScript(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn superScript(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn explicitFace(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn fontWeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn fontSize(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn fontName(&self) -> windows_core::Result<i8>;);
    impl_com_contract_result_method!(fn hasBgColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn textColor(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn backgroundColor(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn preFormatted(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn direction(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn blockDirection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn OL(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn IsEqual(&self, pcomputedstyle: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLComputedStyle>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLCurrentStyle3_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn textOverflow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn minHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn wordSpacing(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn whiteSpace(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLDDElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SetnoWrap(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn noWrap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDOMAttribute4_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SetnodeValue(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn nodeValue(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn nodeName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn firstChild(&self) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn lastChild(&self) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn childNodes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn hasAttributes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn hasChildNodes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn normalize(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn specified(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDOMNode2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn ownerDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLDOMTextNode2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn substringData(&self, offset: i32, count: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn appendData(&self, bstrstring: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn insertData(&self, offset: i32, bstrstring: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn deleteData(&self, offset: i32, count: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn replaceData(&self, offset: i32, count: i32, bstrstring: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IHTMLDatabinding_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SetdataFld(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dataFld(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetdataSrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dataSrc(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetdataFormatAs(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dataFormatAs(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLDivElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetnoWrap(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn noWrap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDocument6_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn compatible(&self) -> windows_core::Result<IHTMLDocumentCompatibleInfoCollection>;);
    impl_com_contract_result_method!(fn documentMode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonstorage(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onstorage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonstoragecommit(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onstoragecommit(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn getElementById(&self, bstrid: &windows_core::BSTR) -> windows_core::Result<IHTMLElement2>;);
    impl_com_contract_result_method!(fn updateSettings(&self) -> windows_core::Result<()>;);
}

impl IHTMLDocument7_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn defaultView(&self) -> windows_core::Result<IHTMLWindow2>;);
    impl_com_contract_result_method!(fn createCDATASection(&self, text: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn getSelection(&self) -> windows_core::Result<IHTMLSelection>;);
    impl_com_contract_result_method!(fn getElementsByTagNameNS(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, bstrlocalname: &windows_core::BSTR) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn createElementNS(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, bstrtag: &windows_core::BSTR) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn createAttributeNS(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, bstrattrname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn Setonmsthumbnailclick(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsthumbnailclick(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn characterSet(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn createElement(&self, bstrtag: &windows_core::BSTR) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn createAttribute(&self, bstrattrname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn getElementsByClassName(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn createProcessingInstruction(&self, bstrtarget: &windows_core::BSTR, bstrdata: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMProcessingInstruction>;);
    impl_com_contract_result_method!(fn adoptNode(&self, pnodesource: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode3>;);
    impl_com_contract_result_method!(fn Setonmssitemodejumplistitemremoved(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmssitemodejumplistitemremoved(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn all(&self) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn inputEncoding(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn xmlEncoding(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetxmlStandalone(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn xmlStandalone(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetxmlVersion(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn xmlVersion(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn hasAttributes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setonabort(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onabort(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonblur(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onblur(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncanplay(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncanplay(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncanplaythrough(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncanplaythrough(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondrag(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondrag(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragenter(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragenter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragleave(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragleave(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragover(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragover(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondrop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondrop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondurationchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondurationchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonemptied(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onemptied(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonended(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onended(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonerror(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerror(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonfocus(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoninput(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oninput(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonloadeddata(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onloadeddata(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonloadedmetadata(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onloadedmetadata(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonloadstart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onloadstart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonpause(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onpause(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonplay(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onplay(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonplaying(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onplaying(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonprogress(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onprogress(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonratechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onratechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonreset(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonscroll(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onscroll(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonseeked(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onseeked(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonseeking(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onseeking(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonselect(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onselect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonstalled(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onstalled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonsubmit(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onsubmit(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonsuspend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onsuspend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setontimeupdate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ontimeupdate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonvolumechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onvolumechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonwaiting(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onwaiting(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn normalize(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn importNode(&self, pnodesource: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>, fdeep: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode3>;);
    impl_com_contract_result_method!(fn parentWindow(&self) -> windows_core::Result<IHTMLWindow2>;);
    impl_com_contract_result_method!(fn putref_body(&self, v: windows_core::Ref<'_, IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn body(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn head(&self) -> windows_core::Result<IHTMLElement>;);
}

impl IHTMLElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn setAttribute(&self, strattributename: &windows_core::BSTR, attributevalue: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, lflags: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getAttribute(&self, strattributename: &windows_core::BSTR, lflags: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn removeAttribute(&self, strattributename: &windows_core::BSTR, lflags: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetclassName(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn className(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setid(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn id(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn tagName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn parentElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn style(&self) -> windows_core::Result<IHTMLStyle>;);
    impl_com_contract_result_method!(fn Setonhelp(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onhelp(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonclick(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onclick(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondblclick(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondblclick(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonkeydown(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onkeydown(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonkeyup(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onkeyup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonkeypress(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onkeypress(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseout(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseover(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseover(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmousemove(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmousemove(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmousedown(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmousedown(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseup(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn document(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Settitle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn title(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setlanguage(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn language(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonselectstart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onselectstart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn scrollIntoView(&self, varargstart: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn contains(&self, pchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn sourceIndex(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn recordNumber(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setlang(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lang(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn offsetLeft(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn offsetTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn offsetWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn offsetHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn offsetParent(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn SetinnerHTML(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn innerHTML(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetinnerText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn innerText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetouterHTML(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn outerHTML(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetouterText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn outerText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn insertAdjacentHTML(&self, r#where: &windows_core::BSTR, html: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn insertAdjacentText(&self, r#where: &windows_core::BSTR, text: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn parentTextEdit(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn isTextEdit(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn click(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn filters(&self) -> windows_core::Result<IHTMLFiltersCollection>;);
    impl_com_contract_result_method!(fn Setondragstart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragstart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonbeforeupdate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeupdate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonafterupdate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onafterupdate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonerrorupdate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerrorupdate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonrowexit(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onrowexit(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonrowenter(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onrowenter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondatasetchanged(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondatasetchanged(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondataavailable(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondataavailable(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondatasetcomplete(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondatasetcomplete(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonfilterchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfilterchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn children(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn all(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLElementAppliedStyles_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn msGetRulesApplied(&self) -> windows_core::Result<IRulesAppliedCollection>;);
    impl_com_contract_result_method!(fn msGetRulesAppliedWithAncestor(&self, varcontext: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IRulesAppliedCollection>;);
}

impl IHTMLEventObj4_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn wheelDelta(&self) -> windows_core::Result<i32>;);
}

impl IHTMLFormElement2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SetacceptCharset(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn acceptCharset(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn urns(&self, urn: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLFrameElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SetborderColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLHtmlElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setversion(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn version(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLIFrameElement2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setheight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLInputFileElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setstatus(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn status(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setdisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn disabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFormElement>;);
    impl_com_contract_result_method!(fn Setsize(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn size(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetmaxLength(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maxLength(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn select(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setonchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonselect(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onselect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLInputImage_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn disabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setborder(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn border(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setvspace(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vspace(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Sethspace(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hspace(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setalt(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn alt(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setlowsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lowsrc(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvrml(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vrml(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdynsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dynsrc(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn complete(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setloop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#loop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonerror(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerror(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonabort(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onabort(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setstart(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn start(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLLegendElement2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFormElement>;);
}

impl IHTMLListElement2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setcompact(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn compact(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLMSImgElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SetmsPlayToDisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msPlayToDisabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetmsPlayToPrimary(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msPlayToPrimary(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLMarqueeElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SetbgColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bgColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollDelay(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollDelay(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setdirection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn direction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setbehavior(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn behavior(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetscrollAmount(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollAmount(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setloop(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#loop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setvspace(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vspace(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Sethspace(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hspace(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setonfinish(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfinish(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonstart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onstart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonbounce(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbounce(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettrueSpeed(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn trueSpeed(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn start(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn stop(&self) -> windows_core::Result<()>;);
}

impl IHTMLNamespace_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn urn(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn tagNames(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonreadystatechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreadystatechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn doImport(&self, bstrimplementationurl: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn attachEvent(&self, event: &windows_core::BSTR, pdisp: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn detachEvent(&self, event: &windows_core::BSTR, pdisp: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
}

impl IHTMLOListElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setcompact(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn compact(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setstart(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn start(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLOptionElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setselected(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selected(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetdefaultSelected(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defaultSelected(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setindex(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn index(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Settext(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn text(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFormElement>;);
}

impl IHTMLOptionElement4_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLPerformance_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn navigation(&self) -> windows_core::Result<IHTMLPerformanceNavigation>;);
    impl_com_contract_result_method!(fn timing(&self) -> windows_core::Result<IHTMLPerformanceTiming>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn toJSON(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLRect_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setleft(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn left(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Settop(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn top(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setright(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn right(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setbottom(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bottom(&self) -> windows_core::Result<i32>;);
}

impl IHTMLRuleStyle6_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setcontent(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn content(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcaptionSide(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn captionSide(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcounterIncrement(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn counterIncrement(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcounterReset(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn counterReset(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setoutline(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn outline(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetoutlineWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn outlineWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetoutlineStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn outlineStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetoutlineColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn outlineColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetboxSizing(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn boxSizing(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderSpacing(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderSpacing(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setorphans(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn orphans(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setwidows(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn widows(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetpageBreakInside(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pageBreakInside(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetemptyCells(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn emptyCells(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsBlockProgression(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msBlockProgression(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setquotes(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn quotes(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLScreen4_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn pixelDepth(&self) -> windows_core::Result<i32>;);
}

impl IHTMLScriptElement2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setcharset(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn charset(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLSelectElement6_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn add(&self, pelem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLOptionElement>, pvarbefore: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLSelectElementEx_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn ShowDropdown(&self, fshow: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetSelectExFlags(&self, lflags: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSelectExFlags(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetDropdownOpen(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IHTMLStyle2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SettableLayout(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tableLayout(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderCollapse(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderCollapse(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdirection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn direction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setbehavior(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn behavior(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn setExpression(&self, propname: &windows_core::BSTR, expression: &windows_core::BSTR, language: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getExpression(&self, propname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn removeExpression(&self, propname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setposition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn position(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetunicodeBidi(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn unicodeBidi(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setbottom(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bottom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setright(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn right(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetpixelBottom(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pixelBottom(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetpixelRight(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pixelRight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetposBottom(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn posBottom(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetposRight(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn posRight(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetimeMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn imeMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetrubyAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rubyAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetrubyPosition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rubyPosition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetrubyOverhang(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rubyOverhang(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlayoutGridChar(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn layoutGridChar(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetlayoutGridLine(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn layoutGridLine(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetlayoutGridMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn layoutGridMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlayoutGridType(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn layoutGridType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlayoutGrid(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn layoutGrid(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwordBreak(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn wordBreak(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlineBreak(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lineBreak(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextJustify(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textJustify(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextJustifyTrim(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textJustifyTrim(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextKashida(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textKashida(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettextAutospace(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textAutospace(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetoverflowX(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn overflowX(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetoverflowY(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn overflowY(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setaccelerator(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn accelerator(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLStyleElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonreadystatechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreadystatechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonerror(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerror(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn styleSheet(&self) -> windows_core::Result<IHTMLStyleSheet>;);
    impl_com_contract_result_method!(fn Setdisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn disabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setmedia(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn media(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLStyleElement2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn sheet(&self) -> windows_core::Result<IHTMLStyleSheet>;);
}

impl IHTMLStyleMedia_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn matchMedium(&self, mediaquery: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLStyleSheetRulesCollection_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStyleSheetRule>;);
}

impl IHTMLTableCaption_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetvAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLTableRow_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetvAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbgColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bgColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderColorLight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColorLight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderColorDark(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColorDark(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn rowIndex(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn sectionRowIndex(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn cells(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn insertCell(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn deleteCell(&self, index: i32) -> windows_core::Result<()>;);
}

impl IHTMLTableSection_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetvAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbgColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bgColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn rows(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn insertRow(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn deleteRow(&self, index: i32) -> windows_core::Result<()>;);
}

impl IHTMLTableSection3_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ch(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetchOff(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn chOff(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLTextAreaElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setstatus(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn status(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setdisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn disabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFormElement>;);
    impl_com_contract_result_method!(fn SetdefaultValue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defaultValue(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn select(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setonchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonselect(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onselect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetreadOnly(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn readOnly(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setrows(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rows(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setcols(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cols(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setwrap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn wrap(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn createTextRange(&self) -> windows_core::Result<IHTMLTxtRange>;);
}

impl IHTMLTitleElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Settext(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn text(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLWindow7_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn getSelection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLSelection>;);
    impl_com_contract_result_method!(fn getComputedStyle(&self, varargin: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>, bstrpseudoelt: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLCSSStyleDeclaration>;);
    impl_com_contract_result_method!(fn styleMedia(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStyleMedia>;);
    impl_com_contract_result_method!(fn Setperformance(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn performance(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn innerWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn innerHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn pageXOffset(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn pageYOffset(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn screenX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn screenY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn outerWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn outerHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setonabort(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onabort(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncanplay(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncanplay(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncanplaythrough(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncanplaythrough(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonclick(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onclick(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncontextmenu(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncontextmenu(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondblclick(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondblclick(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondrag(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondrag(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragenter(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragenter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragleave(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragleave(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragover(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragover(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragstart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragstart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondrop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondrop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondurationchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondurationchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonfocusin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocusin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonfocusout(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocusout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoninput(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oninput(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonemptied(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onemptied(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonended(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onended(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonkeydown(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onkeydown(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonkeypress(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onkeypress(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonkeyup(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onkeyup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonloadeddata(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onloadeddata(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonloadedmetadata(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onloadedmetadata(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonloadstart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onloadstart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmousedown(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmousedown(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseenter(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseenter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseleave(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseleave(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmousemove(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmousemove(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseout(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseover(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseover(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseup(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmousewheel(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmousewheel(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonoffline(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onoffline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setononline(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ononline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonprogress(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onprogress(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonratechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onratechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonreadystatechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreadystatechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonreset(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonseeked(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onseeked(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonseeking(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onseeking(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonselect(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onselect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonstalled(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onstalled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonstorage(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onstorage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonsubmit(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onsubmit(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonsuspend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onsuspend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setontimeupdate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ontimeupdate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonpause(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onpause(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonplay(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onplay(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonplaying(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onplaying(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonvolumechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onvolumechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonwaiting(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onwaiting(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHighlightRenderingServices_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn AddSegment(&self, pdisppointerstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>, pdisppointerend: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>, pirenderstyle: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLRenderStyle>) -> windows_core::Result<IHighlightSegment>;);
    impl_com_contract_result_method!(fn MoveSegmentToPointers(&self, pisegment: windows_core::Ref<'_, IHighlightSegment>, pdisppointerstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>, pdisppointerend: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveSegment(&self, pisegment: windows_core::Ref<'_, IHighlightSegment>) -> windows_core::Result<()>;);
}

impl IHostBehaviorInit_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn PopulateNamespaceTable(&self) -> windows_core::Result<()>;);
}

impl ILineInfo_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn baseLine(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn textDescent(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn textHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn lineDirection(&self) -> windows_core::Result<i32>;);
}

impl IMarkupContainer2_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn CreateChangeLog(&self, pchangesink: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLChangeSink>, ppchangelog: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLChangeLog>, fforward: windows_core::BOOL, fbackward: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterForDirtyRange(&self, pchangesink: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLChangeSink>) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn UnRegisterForDirtyRange(&self, dwcookie: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetAndClearDirtyRange(&self, dwcookie: u32, pipointerbegin: windows_core::Ref<'_, IMarkupPointer>, pipointerend: windows_core::Ref<'_, IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_default_method!(fn GetVersionNumber(&self) -> i32;);
    impl_com_contract_result_method!(fn GetMasterElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
}

impl IMarkupContainer_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn OwningDoc(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>;);
}

impl IMarkupPointer_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn OwningDoc(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>;);
    impl_com_contract_result_method!(fn Gravity(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::POINTER_GRAVITY>;);
    impl_com_contract_result_method!(fn SetGravity(&self, gravity: win32_contract_bindings::Windows::Win32::Web::MsHtml::POINTER_GRAVITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Cling(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn SetCling(&self, fcling: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Unposition(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsPositioned(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetContainer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupContainer>;);
    impl_com_contract_result_method!(fn MoveAdjacentToElement(&self, pelement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>, eadj: win32_contract_bindings::Windows::Win32::Web::MsHtml::ELEMENT_ADJACENCY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveToPointer(&self, ppointer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveToContainer(&self, pcontainer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupContainer>, fatstart: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Left(&self, fmove: windows_core::BOOL, pcontext: *mut win32_contract_bindings::Windows::Win32::Web::MsHtml::MARKUP_CONTEXT_TYPE, ppelement: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>, pcch: *mut i32, pchtext: windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Right(&self, fmove: windows_core::BOOL, pcontext: *mut win32_contract_bindings::Windows::Win32::Web::MsHtml::MARKUP_CONTEXT_TYPE, ppelement: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>, pcch: *mut i32, pchtext: windows_core::PWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CurrentScope(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn IsLeftOf(&self, ppointerthat: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsLeftOfOrEqualTo(&self, ppointerthat: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsRightOf(&self, ppointerthat: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsRightOfOrEqualTo(&self, ppointerthat: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsEqualTo(&self, ppointerthat: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveUnit(&self, muaction: win32_contract_bindings::Windows::Win32::Web::MsHtml::MOVEUNIT_ACTION) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindText(&self, pchfindtext: &windows_core::PCWSTR, dwflags: u32, piendmatch: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, piendsearch: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
}

impl ISVGAnimatedBoolean_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SetbaseVal(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetanimVal(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl ISVGAnimatedNumberList_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn putref_baseVal(&self, v: windows_core::Ref<'_, ISVGNumberList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<ISVGNumberList>;);
    impl_com_contract_result_method!(fn putref_animVal(&self, v: windows_core::Ref<'_, ISVGNumberList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<ISVGNumberList>;);
}

impl ISVGAnimatedPathData_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn putref_pathSegList(&self, v: windows_core::Ref<'_, ISVGPathSegList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pathSegList(&self) -> windows_core::Result<ISVGPathSegList>;);
    impl_com_contract_result_method!(fn putref_normalizedPathSegList(&self, v: windows_core::Ref<'_, ISVGPathSegList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn normalizedPathSegList(&self) -> windows_core::Result<ISVGPathSegList>;);
    impl_com_contract_result_method!(fn putref_animatedPathSegList(&self, v: windows_core::Ref<'_, ISVGPathSegList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animatedPathSegList(&self) -> windows_core::Result<ISVGPathSegList>;);
    impl_com_contract_result_method!(fn putref_animatedNormalizedPathSegList(&self, v: windows_core::Ref<'_, ISVGPathSegList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animatedNormalizedPathSegList(&self) -> windows_core::Result<ISVGPathSegList>;);
}

impl ISVGClipPathElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn putref_clipPathUnits(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clipPathUnits(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
}

impl ISVGDocument_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn rootElement(&self) -> windows_core::Result<ISVGSVGElement>;);
}

impl ISVGFitToViewBox_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn viewBox(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedRect>;);
    impl_com_contract_result_method!(fn putref_preserveAspectRatio(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedPreserveAspectRatio>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn preserveAspectRatio(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedPreserveAspectRatio>;);
}

impl ISVGLength_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SetunitType(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn unitType(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetvalueInSpecifiedUnits(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn valueInSpecifiedUnits(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetvalueAsString(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn valueAsString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn newValueSpecifiedUnits(&self, unittype: i16, valueinspecifiedunits: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn convertToSpecifiedUnits(&self, unittype: i16) -> windows_core::Result<()>;);
}

impl ISVGLinearGradientElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn putref_x1(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x1(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_y1(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y1(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_x2(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x2(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_y2(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y2(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
}

impl ISVGLocatable_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn nearestViewportElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElement>;);
    impl_com_contract_result_method!(fn farthestViewportElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElement>;);
    impl_com_contract_result_method!(fn getBBox(&self) -> windows_core::Result<ISVGRect>;);
    impl_com_contract_result_method!(fn getCTM(&self) -> windows_core::Result<ISVGMatrix>;);
    impl_com_contract_result_method!(fn getScreenCTM(&self) -> windows_core::Result<ISVGMatrix>;);
    impl_com_contract_result_method!(fn getTransformToElement(&self, pelement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElement>) -> windows_core::Result<ISVGMatrix>;);
}

impl ISVGMarkerElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn putref_refX(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn refX(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_refY(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn refY(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_markerUnits(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn markerUnits(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
    impl_com_contract_result_method!(fn putref_markerWidth(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn markerWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_markerHeight(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn markerHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_orientType(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn orientType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
    impl_com_contract_result_method!(fn putref_orientAngle(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedAngle>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn orientAngle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedAngle>;);
    impl_com_contract_result_method!(fn setOrientToAuto(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setOrientToAngle(&self, psvgangle: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAngle>) -> windows_core::Result<()>;);
}

impl ISVGMatrix_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Seta(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn a(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setb(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn b(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setc(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn c(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setd(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn d(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sete(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn e(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setf(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn f(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn multiply(&self, secondmatrix: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn inverse(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn translate(&self, x: f32, y: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn scale(&self, scalefactor: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn scaleNonUniform(&self, scalefactorx: f32, scalefactory: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn rotate(&self, angle: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn rotateFromVector(&self, x: f32, y: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn flipX(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn flipY(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn skewX(&self, angle: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn skewY(&self, angle: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
}

impl ISVGPathSegCurvetoCubicAbs_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setx1(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x1(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety1(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y1(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setx2(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x2(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety2(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y2(&self) -> windows_core::Result<f32>;);
}

impl ISVGPathSegCurvetoQuadraticSmoothAbs_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
}

impl ISVGPathSegLinetoVerticalRel_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
}

impl ISVGPreserveAspectRatio_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn SetmeetOrSlice(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn meetOrSlice(&self) -> windows_core::Result<i16>;);
}

impl ISVGSVGElement_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn putref_x(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_y(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_width(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_height(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn SetcontentScriptType(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn contentScriptType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcontentStyleType(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn contentStyleType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn putref_viewport(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGRect>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn viewport(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGRect>;);
    impl_com_contract_result_method!(fn SetpixelUnitToMillimeterX(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pixelUnitToMillimeterX(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetpixelUnitToMillimeterY(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pixelUnitToMillimeterY(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetscreenPixelToMillimeterX(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn screenPixelToMillimeterX(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetscreenPixelToMillimeterY(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn screenPixelToMillimeterY(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetuseCurrentView(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn useCurrentView(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn putref_currentView(&self, v: windows_core::Ref<'_, ISVGViewSpec>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn currentView(&self) -> windows_core::Result<ISVGViewSpec>;);
    impl_com_contract_result_method!(fn SetcurrentScale(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn currentScale(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn putref_currentTranslate(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn currentTranslate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
    impl_com_contract_result_method!(fn suspendRedraw(&self, maxwaitmilliseconds: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn unsuspendRedraw(&self, suspendhandeid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn unsuspendRedrawAll(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn forceRedraw(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pauseAnimations(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn unpauseAnimations(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animationsPaused(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn getCurrentTime(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn setCurrentTime(&self, seconds: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getIntersectionList(&self, rect: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGRect>, referenceelement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElement>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn getEnclosureList(&self, rect: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGRect>, referenceelement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElement>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn checkIntersection(&self, element: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElement>, rect: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGRect>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn checkEnclosure(&self, element: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElement>, rect: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGRect>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn deselectAll(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn createSVGNumber(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>;);
    impl_com_contract_result_method!(fn createSVGLength(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>;);
    impl_com_contract_result_method!(fn createSVGAngle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAngle>;);
    impl_com_contract_result_method!(fn createSVGPoint(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
    impl_com_contract_result_method!(fn createSVGMatrix(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn createSVGRect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGRect>;);
    impl_com_contract_result_method!(fn createSVGTransform(&self) -> windows_core::Result<ISVGTransform>;);
    impl_com_contract_result_method!(fn createSVGTransformFromMatrix(&self, matrix: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>) -> windows_core::Result<ISVGTransform>;);
    impl_com_contract_result_method!(fn getElementById(&self, elementid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
}

impl ISVGStringList_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn SetnumberOfItems(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn numberOfItems(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn initialize(&self, newitem: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn getItem(&self, index: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn insertItemBefore(&self, newitem: &windows_core::BSTR, index: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn replaceItem(&self, newitem: &windows_core::BSTR, index: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn removeItem(&self, index: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn appendItem(&self, newitem: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
}

impl IScriptEventHandlerSourceInfo_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn GetSourceInfo(&self, pbstrfunctionname: *mut windows_core::BSTR, line: *mut u32, column: *mut u32, cchlength: *mut u32) -> windows_core::Result<()>;);
}

impl IViewObjectPrint_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn GetPrintBitmap(&self) -> windows_core::Result<windows_core::IUnknown>;);
}

impl IWebGeocoordinates_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn latitude(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn longitude(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn altitude(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn accuracy(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn altitudeAccuracy(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn heading(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn speed(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IWebGeoposition_Impl for MsHtmlContractMock05_Impl {
    impl_com_contract_result_method!(fn coords(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IWebGeocoordinates>;);
    impl_com_contract_result_method!(fn timestamp(&self) -> windows_core::Result<u64>;);
}

#[test]
fn mshtml_com_contract_vtables_dispatch_all_methods_05() {
    let object = ComObject::new(MsHtmlContractMock05::default());
    unsafe {
        {
            let interface = object.as_interface::<IBFCacheable>();
            let _ = (interface.vtable().EnterBFCache)(interface.as_raw());
            let _ = (interface.vtable().ExitBFCache)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDOMCloseEvent>();
            let _ = (interface.vtable().wasClean)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initCloseEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMMSAnimationEvent>();
            let _ = (interface.vtable().animationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().elapsedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initMSAnimationEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMMessageEvent>();
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().origin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().source)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initMessageEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMNodeIterator>();
            let _ = (interface.vtable().root)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().whatToShow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().filter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().expandEntityReferences)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().previousNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().detach)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDOMSiteModeEvent>();
            let _ = (interface.vtable().buttonID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().actionURL)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMTreeWalker>();
            let _ = (interface.vtable().root)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().whatToShow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().filter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().expandEntityReferences)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_currentNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().firstChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lastChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().previousSibling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextSibling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().previousNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextNode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMXmlSerializer>();
            let _ = (interface.vtable().serializeToString)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDeveloperConsoleMessageReceiver>();
            let _ = (interface.vtable().Write)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteWithUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteWithUrlAndLine)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().WriteWithUrlLineAndColumn)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehavior>();
            let _ = (interface.vtable().Init)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Detach)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IElementBehaviorCategory>();
            let _ = (interface.vtable().GetCategory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorSiteOM2>();
            let _ = (interface.vtable().GetDefaults)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorSiteOM>();
            let _ = (interface.vtable().RegisterEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEventCookie)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FireEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateEventObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterUrn)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorSubmit>();
            let _ = (interface.vtable().GetSubmitInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IEventTarget>();
            let _ = (interface.vtable().addEventListener)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeEventListener)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().dispatchEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetSVGDocument>();
            let _ = (interface.vtable().getSVGDocument)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAreasCollection>();
            let _ = (interface.vtable().Setlength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().tags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBaseElement2>();
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBlockElement2>();
            let _ = (interface.vtable().Setcite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBookmarkCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLButtonElement>();
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createTextRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCSSMediaRule>();
            let _ = (interface.vtable().Setmedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().media)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cssRules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertRule)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteRule)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLChangeLog>();
            let _ = (interface.vtable().GetNextChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLComputedStyle>();
            let _ = (interface.vtable().bold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().italic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().underline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().overline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().strikeOut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().subScript)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().superScript)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().explicitFace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontWeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hasBgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().preFormatted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().direction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().blockDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqual)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCurrentStyle3>();
            let _ = (interface.vtable().textOverflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().minHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().wordSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().whiteSpace)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDDElement>();
            let _ = (interface.vtable().SetnoWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().noWrap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMAttribute4>();
            let _ = (interface.vtable().SetnodeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nodeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nodeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().firstChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lastChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().childNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hasAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hasChildNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().normalize)(interface.as_raw());
            let _ = (interface.vtable().specified)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMNode2>();
            let _ = (interface.vtable().ownerDocument)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMTextNode2>();
            let _ = (interface.vtable().substringData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().appendData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDatabinding>();
            let _ = (interface.vtable().SetdataFld)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dataFld)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdataSrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dataSrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdataFormatAs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dataFormatAs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDivElement>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnoWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().noWrap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDocument6>();
            let _ = (interface.vtable().compatible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().documentMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonstorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onstorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonstoragecommit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onstoragecommit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getElementById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().updateSettings)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTMLDocument7>();
            let _ = (interface.vtable().defaultView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createCDATASection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getElementsByTagNameNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createElementNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createAttributeNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Setonmsthumbnailclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsthumbnailclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().characterSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getElementsByClassName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createProcessingInstruction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().adoptNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setonmssitemodejumplistitemremoved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmssitemodejumplistitemremoved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().all)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().inputEncoding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().xmlEncoding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetxmlStandalone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().xmlStandalone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetxmlVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().xmlVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hasAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonabort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onabort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonblur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onblur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncanplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncanplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncanplaythrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncanplaythrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondrag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondrag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragleave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragleave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondrop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondrop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondurationchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondurationchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonemptied)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onemptied)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonended)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onended)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoninput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oninput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonloadeddata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onloadeddata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonloadedmetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onloadedmetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonloadstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onloadstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonpause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onpause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonplaying)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onplaying)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonprogress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onprogress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonratechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onratechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonscroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onscroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonseeked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onseeked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonseeking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onseeking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonstalled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onstalled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonsubmit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onsubmit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonsuspend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onsuspend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setontimeupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ontimeupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonvolumechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onvolumechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonwaiting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onwaiting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().normalize)(interface.as_raw());
            let _ = (interface.vtable().importNode)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().parentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_body)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().body)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().head)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElement>();
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetclassName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().className)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tagName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().style)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonhelp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onhelp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondblclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondblclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonkeydown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onkeydown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonkeyup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onkeyup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonkeypress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onkeypress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmousemove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmousemove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmousedown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmousedown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().document)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setlanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().language)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonselectstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onselectstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollIntoView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contains)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().sourceIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().recordNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setlang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetinnerHTML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().innerHTML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetinnerText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().innerText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetouterHTML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outerHTML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetouterText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outerText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertAdjacentHTML)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().insertAdjacentText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().parentTextEdit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isTextEdit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().click)(interface.as_raw());
            let _ = (interface.vtable().filters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforeupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonafterupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onafterupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerrorupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerrorupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonrowexit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onrowexit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonrowenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onrowenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondatasetchanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondatasetchanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondataavailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondataavailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondatasetcomplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondatasetcomplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfilterchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfilterchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().children)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().all)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElementAppliedStyles>();
            let _ = (interface.vtable().msGetRulesApplied)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msGetRulesAppliedWithAncestor)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEventObj4>();
            let _ = (interface.vtable().wheelDelta)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFormElement2>();
            let _ = (interface.vtable().SetacceptCharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().acceptCharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().urns)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFrameElement>();
            let _ = (interface.vtable().SetborderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLHtmlElement>();
            let _ = (interface.vtable().Setversion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().version)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLIFrameElement2>();
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLInputFileElement>();
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().select)(interface.as_raw());
            let _ = (interface.vtable().Setonchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLInputImage>();
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setborder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().border)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setalt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().alt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setlowsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lowsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvrml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vrml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdynsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dynsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().complete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setloop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#loop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonabort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onabort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().start)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLLegendElement2>();
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLListElement2>();
            let _ = (interface.vtable().Setcompact)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().compact)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMSImgElement>();
            let _ = (interface.vtable().SetmsPlayToDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msPlayToDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsPlayToPrimary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msPlayToPrimary)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMarqueeElement>();
            let _ = (interface.vtable().SetbgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().direction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbehavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().behavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollAmount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollAmount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setloop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#loop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfinish)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfinish)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbounce)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbounce)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettrueSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().trueSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().start)(interface.as_raw());
            let _ = (interface.vtable().stop)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTMLNamespace>();
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().urn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tagNames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().doImport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attachEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().detachEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLOListElement>();
            let _ = (interface.vtable().Setcompact)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().compact)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().start)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLOptionElement>();
            let _ = (interface.vtable().Setselected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setindex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().index)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLOptionElement4>();
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPerformance>();
            let _ = (interface.vtable().navigation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().timing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toJSON)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLRect>();
            let _ = (interface.vtable().Setleft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().left)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().top)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setright)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().right)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bottom)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLRuleStyle6>();
            let _ = (interface.vtable().Setcontent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().content)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcaptionSide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().captionSide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcounterIncrement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().counterIncrement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcounterReset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().counterReset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoutline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetoutlineWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outlineWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetoutlineStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outlineStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetoutlineColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outlineColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetboxSizing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().boxSizing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setorphans)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().orphans)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().widows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpageBreakInside)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageBreakInside)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetemptyCells)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().emptyCells)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsBlockProgression)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msBlockProgression)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setquotes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().quotes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLScreen4>();
            let _ = (interface.vtable().pixelDepth)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLScriptElement2>();
            let _ = (interface.vtable().Setcharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().charset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSelectElement6>();
            let _ = (interface.vtable().add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSelectElementEx>();
            let _ = (interface.vtable().ShowDropdown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelectExFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectExFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDropdownOpen)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyle2>();
            let _ = (interface.vtable().SettableLayout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tableLayout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderCollapse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderCollapse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().direction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbehavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().behavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setExpression)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getExpression)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeExpression)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setposition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().position)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetunicodeBidi)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unicodeBidi)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setright)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().right)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpixelBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pixelBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpixelRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pixelRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetposBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().posBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetposRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().posRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetimeMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().imeMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetrubyAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rubyAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetrubyPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rubyPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetrubyOverhang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rubyOverhang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlayoutGridChar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutGridChar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlayoutGridLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutGridLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlayoutGridMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutGridMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlayoutGridType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutGridType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlayoutGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwordBreak)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().wordBreak)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlineBreak)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lineBreak)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextJustify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textJustify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextJustifyTrim)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textJustifyTrim)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextKashida)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textKashida)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextAutospace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textAutospace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetoverflowX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().overflowX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetoverflowY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().overflowY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setaccelerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accelerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleElement>();
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().styleSheet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().media)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleElement2>();
            let _ = (interface.vtable().sheet)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleMedia>();
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().matchMedium)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetRulesCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableCaption>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vAlign)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableRow>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColorLight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColorLight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColorDark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColorDark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rowIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().sectionRowIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cells)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertCell)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteCell)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableSection>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertRow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteRow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableSection3>();
            let _ = (interface.vtable().Setch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetchOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().chOff)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTextAreaElement>();
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().select)(interface.as_raw());
            let _ = (interface.vtable().Setonchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetreadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setrows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().wrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createTextRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTitleElement>();
            let _ = (interface.vtable().Settext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().text)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLWindow7>();
            let _ = (interface.vtable().getSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getComputedStyle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().styleMedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setperformance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().performance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().innerWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().innerHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageXOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageYOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().screenX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().screenY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outerWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outerHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonabort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onabort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncanplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncanplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncanplaythrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncanplaythrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncontextmenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncontextmenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondblclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondblclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondrag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondrag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragleave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragleave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondrop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondrop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondurationchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondurationchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfocusin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocusin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfocusout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocusout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoninput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oninput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonemptied)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onemptied)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonended)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onended)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonkeydown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onkeydown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonkeypress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onkeypress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonkeyup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onkeyup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonloadeddata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onloadeddata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonloadedmetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onloadedmetadata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonloadstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onloadstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmousedown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmousedown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseleave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseleave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmousemove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmousemove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmousewheel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmousewheel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonoffline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onoffline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setononline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ononline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonprogress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onprogress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonratechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onratechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonseeked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onseeked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonseeking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onseeking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonstalled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onstalled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonstorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onstorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonsubmit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onsubmit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonsuspend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onsuspend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setontimeupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ontimeupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonpause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onpause)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonplaying)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onplaying)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonvolumechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onvolumechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonwaiting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onwaiting)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHighlightRenderingServices>();
            let _ = (interface.vtable().AddSegment)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveSegmentToPointers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSegment)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostBehaviorInit>();
            let _ = (interface.vtable().PopulateNamespaceTable)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ILineInfo>();
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textDescent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lineDirection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMarkupContainer2>();
            let _ = (interface.vtable().CreateChangeLog)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForDirtyRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnRegisterForDirtyRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAndClearDirtyRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetVersionNumber)(interface.as_raw());
            let _ = (interface.vtable().GetMasterElement)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMarkupContainer>();
            let _ = (interface.vtable().OwningDoc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMarkupPointer>();
            let _ = (interface.vtable().OwningDoc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Gravity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGravity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unposition)(interface.as_raw());
            let _ = (interface.vtable().IsPositioned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveAdjacentToElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveToPointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveToContainer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Left)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Right)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CurrentScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsLeftOf)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsLeftOfOrEqualTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsRightOf)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsRightOfOrEqualTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsEqualTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveUnit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedBoolean>();
            let _ = (interface.vtable().SetbaseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedNumberList>();
            let _ = (interface.vtable().putref_baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedPathData>();
            let _ = (interface.vtable().putref_pathSegList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pathSegList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_normalizedPathSegList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().normalizedPathSegList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animatedPathSegList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animatedPathSegList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animatedNormalizedPathSegList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animatedNormalizedPathSegList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGClipPathElement>();
            let _ = (interface.vtable().putref_clipPathUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipPathUnits)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGDocument>();
            let _ = (interface.vtable().rootElement)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGFitToViewBox>();
            let _ = (interface.vtable().viewBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_preserveAspectRatio)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().preserveAspectRatio)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGLength>();
            let _ = (interface.vtable().SetunitType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unitType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvalueInSpecifiedUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().valueInSpecifiedUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvalueAsString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().valueAsString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().newValueSpecifiedUnits)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().convertToSpecifiedUnits)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGLinearGradientElement>();
            let _ = (interface.vtable().putref_x1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_y1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_x2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_y2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGLocatable>();
            let _ = (interface.vtable().nearestViewportElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().farthestViewportElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getBBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getCTM)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getScreenCTM)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getTransformToElement)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGMarkerElement>();
            let _ = (interface.vtable().putref_refX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().refX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_refY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().refY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_markerUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().markerUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_markerWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().markerWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_markerHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().markerHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_orientType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().orientType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_orientAngle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().orientAngle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setOrientToAuto)(interface.as_raw());
            let _ = (interface.vtable().setOrientToAngle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGMatrix>();
            let _ = (interface.vtable().Seta)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().a)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().b)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().c)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().d)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().e)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setf)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().f)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().multiply)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().inverse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().translate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().scale)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().scaleNonUniform)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().rotate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().rotateFromVector)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().flipX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().flipY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().skewX)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().skewY)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegCurvetoCubicAbs>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setx1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setx2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegCurvetoQuadraticSmoothAbs>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegLinetoVerticalRel>();
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPreserveAspectRatio>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmeetOrSlice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().meetOrSlice)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGSVGElement>();
            let _ = (interface.vtable().putref_x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcontentScriptType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentScriptType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcontentStyleType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentStyleType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_viewport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().viewport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpixelUnitToMillimeterX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pixelUnitToMillimeterX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpixelUnitToMillimeterY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pixelUnitToMillimeterY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscreenPixelToMillimeterX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().screenPixelToMillimeterX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscreenPixelToMillimeterY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().screenPixelToMillimeterY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuseCurrentView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().useCurrentView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_currentView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcurrentScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_currentTranslate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentTranslate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().suspendRedraw)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().unsuspendRedraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unsuspendRedrawAll)(interface.as_raw());
            let _ = (interface.vtable().forceRedraw)(interface.as_raw());
            let _ = (interface.vtable().pauseAnimations)(interface.as_raw());
            let _ = (interface.vtable().unpauseAnimations)(interface.as_raw());
            let _ = (interface.vtable().animationsPaused)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getCurrentTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setCurrentTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getIntersectionList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getEnclosureList)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().checkIntersection)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().checkEnclosure)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().deselectAll)(interface.as_raw());
            let _ = (interface.vtable().createSVGNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createSVGLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createSVGAngle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createSVGPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createSVGMatrix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createSVGRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createSVGTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createSVGTransformFromMatrix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getElementById)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGStringList>();
            let _ = (interface.vtable().SetnumberOfItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().numberOfItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clear)(interface.as_raw());
            let _ = (interface.vtable().initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().insertItemBefore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().appendItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IScriptEventHandlerSourceInfo>();
            let _ = (interface.vtable().GetSourceInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewObjectPrint>();
            let _ = (interface.vtable().GetPrintBitmap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebGeocoordinates>();
            let _ = (interface.vtable().latitude)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().longitude)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().altitude)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accuracy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().altitudeAccuracy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().heading)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().speed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebGeoposition>();
            let _ = (interface.vtable().coords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().timestamp)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1016,
        "every cataloged Windows.Win32.Web.MsHtml COM method and required base vtable slot was dispatched"
    );
}
