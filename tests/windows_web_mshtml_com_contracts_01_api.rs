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
    ICSSFilterSite,
    ICanvasGradient,
    IDispatch,
    IClassFactoryEx,
    IClassFactory,
    IDOMDragEvent,
    IDOMKeyboardEvent,
    IDOMMSTransitionEvent,
    IDOMMutationEvent,
    IDOMTextEvent,
    IDiagnosticsScriptEngineProvider,
    IDisplayServices,
    IDocHostShowUI,
    IDocHostUIHandler,
    IElementBehaviorFocus,
    IElementBehaviorSiteLayout,
    IElementNamespaceFactory,
    IEnumPrivacyRecords,
    IHTCAttachBehavior,
    IHTCEventBehavior,
    IHTCPropertyBehavior,
    IHTMLAnchorElement2,
    IHTMLBaseFontElement,
    IHTMLBlockElement3,
    IHTMLBodyElement4,
    IHTMLCSSStyleDeclaration,
    IHTMLChangeSink,
    IHTMLControlElement,
    IHTMLDOMAttribute,
    IHTMLDOMNode,
    IHTMLDTElement,
    IHTMLDocument3,
    IHTMLEditHost,
    IHTMLEditServices2,
    IHTMLEditServices,
    IHTMLElementCollection,
    IHTMLElementCollection4,
    IHTMLEventObj,
    IHTMLEventObj6,
    IHTMLFormElement3,
    IHTMLFrameBase,
    IHTMLFrameElement3,
    IHTMLGenericElement,
    IHTMLImgElement3,
    IHTMLImgElement4,
    IHTMLInputHiddenElement,
    IHTMLIsIndexElement,
    IHTMLMSCSSKeyframeRule,
    IHTMLMediaElement2,
    IHTMLMediaError,
    IHTMLMetaElement3,
    IHTMLModelessInit,
    IHTMLObjectElement,
    IHTMLObjectElement2,
    IHTMLPhraseElement2,
    IHTMLPhraseElement3,
    IHTMLSelectElement,
    IHTMLSelectElement2,
    IHTMLSelectionObject2,
    IHTMLSourceElement,
    IHTMLStyle3,
    IHTMLStyle4,
    IHTMLStyle5,
    IHTMLStyleSheetPage,
    IHTMLStyleSheetsCollection,
    IHTMLStyleSheetsCollection2,
    IHTMLTable,
    IHTMLTable3,
    IHTMLTableCol2,
    IHTMLUrnCollection,
    IHTMLXMLHttpRequest,
    IHTMLXMLHttpRequest2,
    IIMEServices,
    IMarkupServices,
    IPrintManagerTemplatePrinter,
    IPrintManagerTemplatePrinter2,
    ISVGAnimatedInteger,
    ISVGAnimatedPreserveAspectRatio,
    ISVGElementInstance,
    ISVGLengthList,
    ISVGNumber,
    ISVGPathSegCurvetoCubicSmoothRel,
    ISVGPathSegLinetoAbs,
    ISVGPoint,
    ISVGRectElement,
    ISVGStopElement,
    ISVGStylable,
    ISVGTests,
    ISVGTextContentElement,
    ISVGTextPositioningElement,
    ISegment,
    ISegmentList,
    ISelectionServices,
    IWebBridge
)]
#[derive(Default)]
struct MsHtmlContractMock01 {
    invocations: AtomicUsize,
}

impl MsHtmlContractMock01_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl ICSSFilterSite_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn GetElement(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn FireOnFilterChangeEvent(&self) -> windows_core::Result<()>;);
}

impl ICanvasGradient_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn addColorStop(&self, offset: f32, color: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IDispatch_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn GetTypeInfoCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetTypeInfo(&self, itinfo: u32, lcid: u32) -> windows_core::Result<ITypeInfo>;);
    impl_com_contract_result_method!(fn GetIDsOfNames(&self, riid: *const windows_core::GUID, rgsznames: *const windows_core::PCWSTR, cnames: u32, lcid: u32, rgdispid: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invoke(&self, dispidmember: i32, riid: *const windows_core::GUID, lcid: u32, wflags: win32_contract_bindings::Windows::Win32::System::Com::DISPATCH_FLAGS, pdispparams: *const win32_contract_bindings::Windows::Win32::System::Com::DISPPARAMS, pvarresult: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pexcepinfo: *mut win32_contract_bindings::Windows::Win32::System::Com::EXCEPINFO, puargerr: *mut u32) -> windows_core::Result<()>;);
}

impl IClassFactoryEx_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn CreateInstanceWithContext(&self, punkcontext: windows_core::Ref<'_, windows_core::IUnknown>, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppv: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
}

impl IClassFactory_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn CreateInstance(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn LockServer(&self, flock: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IDOMDragEvent_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn dataTransfer(&self) -> windows_core::Result<IHTMLDataTransfer>;);
    impl_com_contract_result_method!(fn initDragEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, viewarg: windows_core::Ref<'_, IHTMLWindow2>, detailarg: i32, screenxarg: i32, screenyarg: i32, clientxarg: i32, clientyarg: i32, ctrlkeyarg: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, altkeyarg: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, shiftkeyarg: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, metakeyarg: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, buttonarg: u16, relatedtargetarg: windows_core::Ref<'_, IEventTarget>, datatransferarg: windows_core::Ref<'_, IHTMLDataTransfer>) -> windows_core::Result<()>;);
}

impl IDOMKeyboardEvent_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn key(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn location(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn ctrlKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn shiftKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn altKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn metaKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn repeat(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn getModifierState(&self, keyarg: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn initKeyboardEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, viewarg: windows_core::Ref<'_, IHTMLWindow2>, keyarg: &windows_core::BSTR, locationarg: u32, modifierslistarg: &windows_core::BSTR, repeat: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, locale: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn keyCode(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn charCode(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn which(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ie9_char(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn locale(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDOMMSTransitionEvent_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn propertyName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn elapsedTime(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn initMSTransitionEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, propertyname: &windows_core::BSTR, elapsedtime: f32) -> windows_core::Result<()>;);
}

impl IDOMMutationEvent_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn relatedNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn prevValue(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn newValue(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn attrName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn attrChange(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn initMutationEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, relatednodearg: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, prevvaluearg: &windows_core::BSTR, newvaluearg: &windows_core::BSTR, attrnamearg: &windows_core::BSTR, attrchangearg: u16) -> windows_core::Result<()>;);
}

impl IDOMTextEvent_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn inputMethod(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn initTextEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, viewarg: windows_core::Ref<'_, IHTMLWindow2>, dataarg: &windows_core::BSTR, inputmethod: u32, locale: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn locale(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDiagnosticsScriptEngineProvider_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn CreateDiagnosticsScriptEngine(&self, pscriptsite: windows_core::Ref<'_, IDiagnosticsScriptEngineSite>, fdebuggingenabled: windows_core::BOOL, ulprocessid: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IDiagnosticsScriptEngine>;);
}

impl IDisplayServices_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn CreateDisplayPointer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>;);
    impl_com_contract_result_method!(fn TransformRect(&self, prect: *mut win32_contract_bindings::Windows::Win32::Foundation::RECT, esource: win32_contract_bindings::Windows::Win32::Web::MsHtml::COORD_SYSTEM, edestination: win32_contract_bindings::Windows::Win32::Web::MsHtml::COORD_SYSTEM, pielement: windows_core::Ref<'_, IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TransformPoint(&self, ppoint: *mut win32_contract_bindings::Windows::Win32::Foundation::POINT, esource: win32_contract_bindings::Windows::Win32::Web::MsHtml::COORD_SYSTEM, edestination: win32_contract_bindings::Windows::Win32::Web::MsHtml::COORD_SYSTEM, pielement: windows_core::Ref<'_, IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCaret(&self) -> windows_core::Result<IHTMLCaret>;);
    impl_com_contract_result_method!(fn GetComputedStyle(&self, ppointer: windows_core::Ref<'_, IMarkupPointer>) -> windows_core::Result<IHTMLComputedStyle>;);
    impl_com_contract_result_method!(fn ScrollRectIntoView(&self, pielement: windows_core::Ref<'_, IHTMLElement>, rect: &win32_contract_bindings::Windows::Win32::Foundation::RECT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HasFlowLayout(&self, pielement: windows_core::Ref<'_, IHTMLElement>) -> windows_core::Result<windows_core::BOOL>;);
}

impl IDocHostShowUI_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn ShowMessage(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, lpstrtext: &windows_core::PCWSTR, lpstrcaption: &windows_core::PCWSTR, dwtype: u32, lpstrhelpfile: &windows_core::PCWSTR, dwhelpcontext: u32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::LRESULT>;);
    impl_com_contract_result_method!(fn ShowHelp(&self, hwnd: win32_contract_bindings::Windows::Win32::Foundation::HWND, pszhelpfile: &windows_core::PCWSTR, ucommand: u32, dwdata: u32, ptmouse: &win32_contract_bindings::Windows::Win32::Foundation::POINT, pdispatchobjecthit: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
}

impl IDocHostUIHandler_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn ShowContextMenu(&self, dwid: u32, ppt: *const win32_contract_bindings::Windows::Win32::Foundation::POINT, pcmdtreserved: windows_core::Ref<'_, windows_core::IUnknown>, pdispreserved: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetHostInfo(&self, pinfo: *mut win32_contract_bindings::Windows::Win32::Web::MsHtml::DOCHOSTUIINFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ShowUI(&self, dwid: u32, pactiveobject: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Ole::IOleInPlaceActiveObject>, pcommandtarget: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Ole::IOleCommandTarget>, pframe: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Ole::IOleInPlaceFrame>, pdoc: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Ole::IOleInPlaceUIWindow>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HideUI(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UpdateUI(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EnableModeless(&self, fenable: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnDocWindowActivate(&self, factivate: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnFrameWindowActivate(&self, factivate: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ResizeBorder(&self, prcborder: *const win32_contract_bindings::Windows::Win32::Foundation::RECT, puiwindow: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Ole::IOleInPlaceUIWindow>, framewindow: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TranslateAccelerator(&self, lpmsg: *const win32_contract_bindings::Windows::Win32::UI::WindowsAndMessaging::MSG, pguidcmdgroup: *const windows_core::GUID, ncmdid: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetOptionKeyPath(&self, pchkey: *mut windows_core::PWSTR, dw: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDropTarget(&self, pdroptarget: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Ole::IDropTarget>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Ole::IDropTarget>;);
    impl_com_contract_result_method!(fn GetExternal(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn TranslateUrl(&self, dwtranslate: u32, pchurlin: &windows_core::PCWSTR) -> windows_core::Result<windows_core::PWSTR>;);
    impl_com_contract_result_method!(fn FilterDataObject(&self, pdo: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDataObject>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDataObject>;);
}

impl IElementBehaviorFocus_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn GetFocusRect(&self, prect: *const win32_contract_bindings::Windows::Win32::Foundation::RECT) -> windows_core::Result<()>;);
}

impl IElementBehaviorSiteLayout_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn InvalidateLayoutInfo(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvalidateSize(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMediaResolution(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::SIZE>;);
}

impl IElementNamespaceFactory_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Create(&self, pnamespace: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IElementNamespace>) -> windows_core::Result<()>;);
}

impl IEnumPrivacyRecords_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSize(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetPrivacyImpacted(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn Next(&self, pbstrurl: *mut windows_core::BSTR, pbstrpolicyref: *mut windows_core::BSTR, pdwreserved: *mut i32, pdwprivacyflags: *mut u32) -> windows_core::Result<()>;);
}

impl IHTCAttachBehavior_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn fireEvent(&self, evt: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn detachEvent(&self) -> windows_core::Result<()>;);
}

impl IHTCEventBehavior_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn fire(&self, pvar: windows_core::Ref<'_, IHTMLEventObj>) -> windows_core::Result<()>;);
}

impl IHTCPropertyBehavior_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn fireChange(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLAnchorElement2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setcharset(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn charset(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcoords(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn coords(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethreflang(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hreflang(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setshape(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn shape(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLBaseFontElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setcolor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn color(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setface(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn face(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setsize(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn size(&self) -> windows_core::Result<i32>;);
}

impl IHTMLBlockElement3_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setcite(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cite(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLBodyElement4_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setonmessage(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmessage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonstorage(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onstorage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLCSSStyleDeclaration_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn parentRule(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn getPropertyValue(&self, bstrpropertyname: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn getPropertyPriority(&self, bstrpropertyname: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn removeProperty(&self, bstrpropertyname: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn setProperty(&self, bstrpropertyname: &windows_core::BSTR, pvarpropertyvalue: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pvarpropertypriority: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetfontFamily(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fontFamily(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetfontStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fontStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetfontVariant(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fontVariant(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetfontWeight(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fontWeight(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetfontSize(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fontSize(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setfont(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn font(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcolor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn color(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setbackground(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn background(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbackgroundColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backgroundColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetbackgroundImage(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backgroundImage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbackgroundRepeat(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backgroundRepeat(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbackgroundAttachment(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backgroundAttachment(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbackgroundPosition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backgroundPosition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbackgroundPositionX(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backgroundPositionX(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetbackgroundPositionY(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backgroundPositionY(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwordSpacing(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn wordSpacing(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetletterSpacing(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn letterSpacing(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettextDecoration(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textDecoration(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetverticalAlign(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn verticalAlign(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettextTransform(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textTransform(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextIndent(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textIndent(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetlineHeight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lineHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmarginTop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marginTop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmarginRight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marginRight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmarginBottom(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marginBottom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmarginLeft(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marginLeft(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setmargin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn margin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetpaddingTop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn paddingTop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetpaddingRight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn paddingRight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetpaddingBottom(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn paddingBottom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetpaddingLeft(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn paddingLeft(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setpadding(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn padding(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setborder(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn border(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderTop(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderTop(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderRight(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderRight(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderBottom(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderBottom(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderLeft(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderLeft(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderColor(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColor(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderTopColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderTopColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderRightColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderRightColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderBottomColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderBottomColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderLeftColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderLeftColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderWidth(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderWidth(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderTopWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderTopWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderRightWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderRightWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderBottomWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderBottomWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderLeftWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderLeftWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderTopStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderTopStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderRightStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderRightStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderBottomStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderBottomStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderLeftStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderLeftStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetstyleFloat(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn styleFloat(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setclear(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdisplay(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn display(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvisibility(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn visibility(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlistStyleType(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn listStyleType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlistStylePosition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn listStylePosition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlistStyleImage(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn listStyleImage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlistStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn listStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwhiteSpace(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn whiteSpace(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn top(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setleft(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn left(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetzIndex(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn zIndex(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoverflow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn overflow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetpageBreakBefore(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pageBreakBefore(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetpageBreakAfter(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pageBreakAfter(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcssText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cssText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcursor(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cursor(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setclip(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clip(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setfilter(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn filter(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettableLayout(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tableLayout(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderCollapse(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderCollapse(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdirection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn direction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setbehavior(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn behavior(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setposition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn position(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetunicodeBidi(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn unicodeBidi(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setbottom(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bottom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setright(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn right(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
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
    impl_com_contract_result_method!(fn SettextAutospace(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textAutospace(&self) -> windows_core::Result<windows_core::BSTR>;);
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
    impl_com_contract_result_method!(fn SetoverflowX(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn overflowX(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetoverflowY(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn overflowY(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setaccelerator(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn accelerator(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlayoutFlow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn layoutFlow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setzoom(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn zoom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwordWrap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn wordWrap(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextUnderlinePosition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textUnderlinePosition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetscrollbarBaseColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarBaseColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarFaceColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarFaceColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setscrollbar3dLightColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbar3dLightColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarShadowColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarShadowColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarHighlightColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarHighlightColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarDarkShadowColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarDarkShadowColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarArrowColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarArrowColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarTrackColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarTrackColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwritingMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn writingMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextAlignLast(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textAlignLast(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextKashidaSpace(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textKashidaSpace(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettextOverflow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textOverflow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetminHeight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn minHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsInterpolationMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msInterpolationMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmaxHeight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maxHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetminWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn minWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmaxWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maxWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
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
    impl_com_contract_result_method!(fn SetalignmentBaseline(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn alignmentBaseline(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbaselineShift(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baselineShift(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetdominantBaseline(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dominantBaseline(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetfontSizeAdjust(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fontSizeAdjust(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetfontStretch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fontStretch(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setopacity(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn opacity(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetclipPath(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clipPath(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetclipRule(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clipRule(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setfill(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fill(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetfillOpacity(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fillOpacity(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetfillRule(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fillRule(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setkerning(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn kerning(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setmarker(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marker(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmarkerEnd(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn markerEnd(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmarkerMid(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn markerMid(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmarkerStart(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn markerStart(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setmask(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn mask(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetpointerEvents(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pointerEvents(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetstopColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn stopColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetstopOpacity(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn stopOpacity(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setstroke(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn stroke(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetstrokeDasharray(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn strokeDasharray(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetstrokeDashoffset(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn strokeDashoffset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetstrokeLinecap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn strokeLinecap(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetstrokeLinejoin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn strokeLinejoin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetstrokeMiterlimit(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn strokeMiterlimit(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetstrokeOpacity(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn strokeOpacity(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetstrokeWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn strokeWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettextAnchor(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textAnchor(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetglyphOrientationHorizontal(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn glyphOrientationHorizontal(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetglyphOrientationVertical(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn glyphOrientationVertical(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderRadius(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderRadius(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderTopLeftRadius(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderTopLeftRadius(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderTopRightRadius(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderTopRightRadius(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderBottomRightRadius(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderBottomRightRadius(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderBottomLeftRadius(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderBottomLeftRadius(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetclipTop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clipTop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetclipRight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clipRight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn clipBottom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetclipLeft(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clipLeft(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetcssFloat(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cssFloat(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbackgroundClip(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backgroundClip(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbackgroundOrigin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backgroundOrigin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbackgroundSize(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backgroundSize(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetboxShadow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn boxShadow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTransform(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTransform(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTransformOrigin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTransformOrigin(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLChangeSink_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Notify(&self) -> windows_core::Result<()>;);
}

impl IHTMLControlElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SettabIndex(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tabIndex(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn focus(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetaccessKey(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn accessKey(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonblur(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onblur(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonfocus(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonresize(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onresize(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn blur(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn addFilter(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn removeFilter(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clientHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clientWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clientTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clientLeft(&self) -> windows_core::Result<i32>;);
}

impl IHTMLDOMAttribute_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn nodeName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetnodeValue(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn nodeValue(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn specified(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDOMNode_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn nodeType(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn parentNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn hasChildNodes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn childNodes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn attributes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn insertBefore(&self, newchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>, refchild: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn removeChild(&self, oldchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn replaceChild(&self, newchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>, oldchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn cloneNode(&self, fdeep: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn removeNode(&self, fdeep: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn swapNode(&self, othernode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn replaceNode(&self, replacement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn appendChild(&self, newchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn nodeName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetnodeValue(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn nodeValue(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn firstChild(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn lastChild(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn previousSibling(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn nextSibling(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
}

impl IHTMLDTElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SetnoWrap(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn noWrap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDocument3_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn releaseCapture(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn recalc(&self, fforce: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn createTextNode(&self, text: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn documentElement(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn uniqueID(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn attachEvent(&self, event: &windows_core::BSTR, pdisp: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn detachEvent(&self, event: &windows_core::BSTR, pdisp: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setonrowsdelete(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onrowsdelete(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonrowsinserted(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onrowsinserted(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncellchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncellchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondatasetchanged(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondatasetchanged(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondataavailable(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondataavailable(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondatasetcomplete(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondatasetcomplete(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonpropertychange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onpropertychange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setdir(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dir(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setoncontextmenu(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncontextmenu(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonstop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onstop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn createDocumentFragment(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>;);
    impl_com_contract_result_method!(fn parentDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>;);
    impl_com_contract_result_method!(fn SetenableDownload(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn enableDownload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetbaseUrl(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseUrl(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn childNodes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn SetinheritStyleSheets(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn inheritStyleSheets(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setonbeforeeditfocus(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeeditfocus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn getElementsByName(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn getElementById(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn getElementsByTagName(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLElementCollection>;);
}

impl IHTMLEditHost_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SnapRect(&self, pielement: windows_core::Ref<'_, IHTMLElement>, prcnew: *mut win32_contract_bindings::Windows::Win32::Foundation::RECT, ehandle: win32_contract_bindings::Windows::Win32::Web::MsHtml::ELEMENT_CORNER) -> windows_core::Result<()>;);
}

impl IHTMLEditServices2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn MoveToSelectionAnchorEx(&self, pistartanchor: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveToSelectionEndEx(&self, piendanchor: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FreezeVirtualCaretPos(&self, frecompute: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnFreezeVirtualCaretPos(&self, freset: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IHTMLEditServices_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn AddDesigner(&self, pidesigner: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLEditDesigner>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveDesigner(&self, pidesigner: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLEditDesigner>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSelectionServices(&self, picontainer: windows_core::Ref<'_, IMarkupContainer>) -> windows_core::Result<ISelectionServices>;);
    impl_com_contract_result_method!(fn MoveToSelectionAnchor(&self, pistartanchor: windows_core::Ref<'_, IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveToSelectionEnd(&self, piendanchor: windows_core::Ref<'_, IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SelectRange(&self, pstart: windows_core::Ref<'_, IMarkupPointer>, pend: windows_core::Ref<'_, IMarkupPointer>, etype: win32_contract_bindings::Windows::Win32::Web::MsHtml::SELECTION_TYPE) -> windows_core::Result<()>;);
}

impl IHTMLElementCollection_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setlength(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, name: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, index: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn tags(&self, tagname: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLElementCollection4_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement2>;);
    impl_com_contract_result_method!(fn namedItem(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement2>;);
}

impl IHTMLEventObj_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn srcElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn altKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn ctrlKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn shiftKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetreturnValue(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn returnValue(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetcancelBubble(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cancelBubble(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn fromElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn toElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn SetkeyCode(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn keyCode(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn button(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn qualifier(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn reason(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clientX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clientY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn offsetX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn offsetY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn screenX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn screenY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn srcFilter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLEventObj6_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn actionURL(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn buttonID(&self) -> windows_core::Result<i32>;);
}

impl IHTMLFormElement3_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn namedItem(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLFrameBase_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setborder(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn border(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetframeBorder(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frameBorder(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetframeSpacing(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frameSpacing(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmarginWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marginWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmarginHeight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marginHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetnoResize(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn noResize(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setscrolling(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrolling(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLFrameElement3_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn contentDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlongDesc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn longDesc(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetframeBorder(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frameBorder(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLGenericElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn recordset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn namedRecordset(&self, datamember: &windows_core::BSTR, hierarchy: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLImgElement3_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SetlongDesc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn longDesc(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvrml(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vrml(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setlowsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lowsrc(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdynsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dynsrc(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLImgElement4_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn naturalWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn naturalHeight(&self) -> windows_core::Result<i32>;);
}

impl IHTMLInputHiddenElement_Impl for MsHtmlContractMock01_Impl {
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
    impl_com_contract_result_method!(fn createTextRange(&self) -> windows_core::Result<IHTMLTxtRange>;);
}

impl IHTMLIsIndexElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setprompt(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn prompt(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setaction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn action(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLMSCSSKeyframeRule_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SetkeyText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn keyText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn style(&self) -> windows_core::Result<IHTMLRuleStyle>;);
}

impl IHTMLMediaElement2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SetcurrentTimeDouble(&self, v: f64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn currentTimeDouble(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn initialTimeDouble(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn durationDouble(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn SetdefaultPlaybackRateDouble(&self, v: f64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defaultPlaybackRateDouble(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn SetplaybackRateDouble(&self, v: f64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn playbackRateDouble(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn SetvolumeDouble(&self, v: f64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn volumeDouble(&self) -> windows_core::Result<f64>;);
}

impl IHTMLMediaError_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn code(&self) -> windows_core::Result<i16>;);
}

impl IHTMLMetaElement3_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Seturl(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn url(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLModelessInit_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn parameters(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn optionString(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn moniker(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn document(&self) -> windows_core::Result<windows_core::IUnknown>;);
}

impl IHTMLObjectElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn object(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn classid(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn putref_recordset(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn recordset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcodeBase(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn codeBase(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcodeType(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn codeType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn code(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn BaseHref(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFormElement>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setonreadystatechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreadystatechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonerror(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerror(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetaltHtml(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn altHtml(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvspace(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vspace(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Sethspace(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hspace(&self) -> windows_core::Result<i32>;);
}

impl IHTMLObjectElement2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn namedRecordset(&self, datamember: &windows_core::BSTR, hierarchy: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Setclassid(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn classid(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdata(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLPhraseElement2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setcite(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cite(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetdateTime(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dateTime(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLPhraseElement3_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setcite(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cite(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLSelectElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setsize(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn size(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setmultiple(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn multiple(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn options(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Setonchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetselectedIndex(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectedIndex(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn disabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFormElement>;);
    impl_com_contract_result_method!(fn add(&self, element: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>, before: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn remove(&self, index: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setlength(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, name: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, index: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn tags(&self, tagname: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLSelectElement2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn urns(&self, urn: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLSelectionObject2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn createRangeCollection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn typeDetail(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLSourceElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setmedia(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn media(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLStyle3_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SetlayoutFlow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn layoutFlow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setzoom(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn zoom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwordWrap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn wordWrap(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextUnderlinePosition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textUnderlinePosition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetscrollbarBaseColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarBaseColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarFaceColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarFaceColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setscrollbar3dLightColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbar3dLightColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarShadowColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarShadowColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarHighlightColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarHighlightColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarDarkShadowColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarDarkShadowColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarArrowColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarArrowColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetscrollbarTrackColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbarTrackColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwritingMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn writingMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextAlignLast(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textAlignLast(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextKashidaSpace(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textKashidaSpace(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLStyle4_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SettextOverflow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textOverflow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetminHeight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn minHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLStyle5_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SetmsInterpolationMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msInterpolationMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmaxHeight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maxHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetminWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn minWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmaxWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maxWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLStyleSheetPage_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn selector(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn pseudoClass(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLStyleSheetsCollection_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, pvarindex: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLStyleSheetsCollection2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLTable_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setcols(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cols(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setborder(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn border(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setframe(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frame(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setrules(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rules(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcellSpacing(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cellSpacing(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetcellPadding(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cellPadding(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setbackground(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn background(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbgColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bgColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderColorLight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColorLight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderColorDark(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColorDark(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn refresh(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rows(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetdataPageSize(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dataPageSize(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn nextPage(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn previousPage(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tHead(&self) -> windows_core::Result<IHTMLTableSection>;);
    impl_com_contract_result_method!(fn tFoot(&self) -> windows_core::Result<IHTMLTableSection>;);
    impl_com_contract_result_method!(fn tBodies(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn caption(&self) -> windows_core::Result<IHTMLTableCaption>;);
    impl_com_contract_result_method!(fn createTHead(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn deleteTHead(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn createTFoot(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn deleteTFoot(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn createCaption(&self) -> windows_core::Result<IHTMLTableCaption>;);
    impl_com_contract_result_method!(fn deleteCaption(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn insertRow(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn deleteRow(&self, index: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonreadystatechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreadystatechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLTable3_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setsummary(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn summary(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLTableCol2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ch(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetchOff(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn chOff(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLUrnCollection_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLXMLHttpRequest_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn responseBody(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn responseText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn responseXML(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn status(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn statusText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonreadystatechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreadystatechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn abort(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn open(&self, bstrmethod: &windows_core::BSTR, bstrurl: &windows_core::BSTR, varasync: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, varuser: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, varpassword: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn send(&self, varbody: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getAllResponseHeaders(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn getResponseHeader(&self, bstrheader: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn setRequestHeader(&self, bstrheader: &windows_core::BSTR, bstrvalue: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IHTMLXMLHttpRequest2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Settimeout(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn timeout(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setontimeout(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ontimeout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IIMEServices_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn GetActiveIMM(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::UI::Input::Ime::IActiveIMMApp>;);
}

impl IMarkupServices_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn CreateMarkupPointer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>;);
    impl_com_contract_result_method!(fn CreateMarkupContainer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupContainer>;);
    impl_com_contract_result_method!(fn CreateElement(&self, tagid: win32_contract_bindings::Windows::Win32::Web::MsHtml::ELEMENT_TAG_ID, pchattributes: &windows_core::PCWSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn CloneElement(&self, pelemclonethis: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn InsertElement(&self, pelementinsert: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>, ppointerstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointerfinish: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveElement(&self, pelementremove: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Remove(&self, ppointerstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointerfinish: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Copy(&self, ppointersourcestart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointersourcefinish: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointertarget: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Move(&self, ppointersourcestart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointersourcefinish: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointertarget: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InsertText(&self, pchtext: &windows_core::PCWSTR, cch: i32, ppointertarget: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ParseString(&self, pchhtml: &windows_core::PCWSTR, dwflags: u32, ppcontainerresult: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupContainer>, pppointerstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, pppointerfinish: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ParseGlobal(&self, hglobalhtml: win32_contract_bindings::Windows::Win32::Foundation::HGLOBAL, dwflags: u32, ppcontainerresult: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupContainer>, ppointerstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointerfinish: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsScopedElement(&self, pelement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetElementTagId(&self, pelement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ELEMENT_TAG_ID>;);
    impl_com_contract_result_method!(fn GetTagIDForName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ELEMENT_TAG_ID>;);
    impl_com_contract_result_method!(fn GetNameForTagID(&self, tagid: win32_contract_bindings::Windows::Win32::Web::MsHtml::ELEMENT_TAG_ID) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn MovePointersToRange(&self, pirange: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLTxtRange>, ppointerstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointerfinish: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveRangeToPointers(&self, ppointerstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointerfinish: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, pirange: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLTxtRange>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeginUndoUnit(&self, pchtitle: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndUndoUnit(&self) -> windows_core::Result<()>;);
}

impl IPrintManagerTemplatePrinter_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn startPrint(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn drawPreviewPage(&self, pelemdisp: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, npage: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setPageCount(&self, npage: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn invalidatePreview(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getPrintTaskOptionValue(&self, bstrkey: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn endPrint(&self) -> windows_core::Result<()>;);
}

impl IPrintManagerTemplatePrinter2_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn showHeaderFooter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn shrinkToFit(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn percentScale(&self) -> windows_core::Result<f32>;);
}

impl ISVGAnimatedInteger_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SetbaseVal(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetanimVal(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<i32>;);
}

impl ISVGAnimatedPreserveAspectRatio_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn putref_baseVal(&self, v: windows_core::Ref<'_, ISVGPreserveAspectRatio>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<ISVGPreserveAspectRatio>;);
    impl_com_contract_result_method!(fn putref_animVal(&self, v: windows_core::Ref<'_, ISVGPreserveAspectRatio>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<ISVGPreserveAspectRatio>;);
}

impl ISVGElementInstance_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn correspondingElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElement>;);
    impl_com_contract_result_method!(fn correspondingUseElement(&self) -> windows_core::Result<ISVGUseElement>;);
    impl_com_contract_result_method!(fn parentNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElementInstance>;);
    impl_com_contract_result_method!(fn childNodes(&self) -> windows_core::Result<ISVGElementInstanceList>;);
    impl_com_contract_result_method!(fn firstChild(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElementInstance>;);
    impl_com_contract_result_method!(fn lastChild(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElementInstance>;);
    impl_com_contract_result_method!(fn previousSibling(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElementInstance>;);
    impl_com_contract_result_method!(fn nextSibling(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElementInstance>;);
}

impl ISVGLengthList_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SetnumberOfItems(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn numberOfItems(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn initialize(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>;);
    impl_com_contract_result_method!(fn getItem(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>;);
    impl_com_contract_result_method!(fn insertItemBefore(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>;);
    impl_com_contract_result_method!(fn replaceItem(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>;);
    impl_com_contract_result_method!(fn removeItem(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>;);
    impl_com_contract_result_method!(fn appendItem(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGLength>;);
}

impl ISVGNumber_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setvalue(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<f32>;);
}

impl ISVGPathSegCurvetoCubicSmoothRel_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setx2(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x2(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety2(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y2(&self) -> windows_core::Result<f32>;);
}

impl ISVGPathSegLinetoAbs_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
}

impl ISVGPoint_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn matrixTransform(&self, pmatrix: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
}

impl ISVGRectElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn putref_x(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_y(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_width(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_height(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_rx(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rx(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_ry(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ry(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
}

impl ISVGStopElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn putref_offset(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedNumber>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn offset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedNumber>;);
}

impl ISVGStylable_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn className(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedString>;);
}

impl ISVGTests_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn requiredFeatures(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGStringList>;);
    impl_com_contract_result_method!(fn requiredExtensions(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGStringList>;);
    impl_com_contract_result_method!(fn systemLanguage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGStringList>;);
    impl_com_contract_result_method!(fn hasExtension(&self, extension: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl ISVGTextContentElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn putref_textLength(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textLength(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_lengthAdjust(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lengthAdjust(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
    impl_com_contract_result_method!(fn getNumberOfChars(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn getComputedTextLength(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn getSubStringLength(&self, charnum: i32, nchars: i32) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn getStartPositionOfChar(&self, charnum: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
    impl_com_contract_result_method!(fn getEndPositionOfChar(&self, charnum: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
    impl_com_contract_result_method!(fn getExtentOfChar(&self, charnum: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGRect>;);
    impl_com_contract_result_method!(fn getRotationOfChar(&self, charnum: i32) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn getCharNumAtPosition(&self, point: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn selectSubString(&self, charnum: i32, nchars: i32) -> windows_core::Result<()>;);
}

impl ISVGTextPositioningElement_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn putref_x(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLengthList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLengthList>;);
    impl_com_contract_result_method!(fn putref_y(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLengthList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLengthList>;);
    impl_com_contract_result_method!(fn putref_dx(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLengthList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dx(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLengthList>;);
    impl_com_contract_result_method!(fn putref_dy(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLengthList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dy(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLengthList>;);
    impl_com_contract_result_method!(fn putref_rotate(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedNumberList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rotate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedNumberList>;);
}

impl ISegment_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn GetPointers(&self, pistart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, piend: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
}

impl ISegmentList_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn CreateIterator(&self) -> windows_core::Result<ISegmentListIterator>;);
    impl_com_contract_result_method!(fn GetType(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::SELECTION_TYPE>;);
    impl_com_contract_result_method!(fn IsEmpty(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl ISelectionServices_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SetSelectionType(&self, etype: win32_contract_bindings::Windows::Win32::Web::MsHtml::SELECTION_TYPE, pilistener: windows_core::Ref<'_, ISelectionServicesListener>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetMarkupContainer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupContainer>;);
    impl_com_contract_result_method!(fn AddSegment(&self, pistart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, piend: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISegment>;);
    impl_com_contract_result_method!(fn AddElementSegment(&self, pielement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IElementSegment>;);
    impl_com_contract_result_method!(fn RemoveSegment(&self, pisegment: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISegment>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSelectionServicesListener(&self) -> windows_core::Result<ISelectionServicesListener>;);
}

impl IWebBridge_Impl for MsHtmlContractMock01_Impl {
    impl_com_contract_result_method!(fn SetURL(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn URL(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetScrollbar(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Scrollbar(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setembed(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn embed(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn event(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn AboutBox(&self) -> windows_core::Result<()>;);
}

#[test]
fn mshtml_com_contract_vtables_dispatch_all_methods_01() {
    let object = ComObject::new(MsHtmlContractMock01::default());
    unsafe {
        {
            let interface = object.as_interface::<ICSSFilterSite>();
            let _ = (interface.vtable().GetElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FireOnFilterChangeEvent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICanvasGradient>();
            let _ = (interface.vtable().addColorStop)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IClassFactoryEx>();
            let _ = (interface.vtable().CreateInstanceWithContext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IClassFactory>();
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LockServer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMDragEvent>();
            let _ = (interface.vtable().dataTransfer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initDragEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMKeyboardEvent>();
            let _ = (interface.vtable().key)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().location)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ctrlKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shiftKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().altKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().metaKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().repeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getModifierState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().initKeyboardEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().keyCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().charCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().which)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ie9_char)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().locale)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMMSTransitionEvent>();
            let _ = (interface.vtable().propertyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().elapsedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initMSTransitionEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMMutationEvent>();
            let _ = (interface.vtable().relatedNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().prevValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().newValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attrName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attrChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initMutationEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMTextEvent>();
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().inputMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initTextEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().locale)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiagnosticsScriptEngineProvider>();
            let _ = (interface.vtable().CreateDiagnosticsScriptEngine)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDisplayServices>();
            let _ = (interface.vtable().CreateDisplayPointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransformRect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TransformPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCaret)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetComputedStyle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ScrollRectIntoView)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HasFlowLayout)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDocHostShowUI>();
            let _ = (interface.vtable().ShowMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ShowHelp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDocHostUIHandler>();
            let _ = (interface.vtable().ShowContextMenu)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHostInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowUI)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HideUI)(interface.as_raw());
            let _ = (interface.vtable().UpdateUI)(interface.as_raw());
            let _ = (interface.vtable().EnableModeless)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDocWindowActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnFrameWindowActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResizeBorder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOptionKeyPath)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDropTarget)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExternal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TranslateUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FilterDataObject)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorFocus>();
            let _ = (interface.vtable().GetFocusRect)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorSiteLayout>();
            let _ = (interface.vtable().InvalidateLayoutInfo)(interface.as_raw());
            let _ = (interface.vtable().InvalidateSize)(interface.as_raw());
            let _ = (interface.vtable().GetMediaResolution)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementNamespaceFactory>();
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumPrivacyRecords>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPrivacyImpacted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTCAttachBehavior>();
            let _ = (interface.vtable().fireEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().detachEvent)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTCEventBehavior>();
            let _ = (interface.vtable().fire)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTCPropertyBehavior>();
            let _ = (interface.vtable().fireChange)(interface.as_raw());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAnchorElement2>();
            let _ = (interface.vtable().Setcharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().charset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcoords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().coords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethreflang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hreflang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setshape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBaseFontElement>();
            let _ = (interface.vtable().Setcolor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().color)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().face)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().size)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBlockElement3>();
            let _ = (interface.vtable().Setcite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cite)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBodyElement4>();
            let _ = (interface.vtable().Setonmessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonstorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onstorage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCSSStyleDeclaration>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getPropertyValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getPropertyPriority)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetfontFamily)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontFamily)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfontStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfontVariant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontVariant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfontWeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontWeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfontSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setfont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().font)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcolor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().color)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbackground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().background)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackgroundImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackgroundRepeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundRepeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackgroundAttachment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundAttachment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackgroundPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackgroundPositionX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundPositionX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackgroundPositionY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundPositionY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwordSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().wordSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetletterSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().letterSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextDecoration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textDecoration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetverticalAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().verticalAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextIndent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textIndent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlineHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lineHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarginTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarginRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarginBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarginLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().margin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpaddingTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().paddingTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpaddingRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().paddingRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpaddingBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().paddingBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpaddingLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().paddingLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setpadding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().padding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setborder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().border)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderTopColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderTopColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderRightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderRightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderBottomColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderBottomColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderLeftColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderLeftColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderTopWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderTopWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderRightWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderRightWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderBottomWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderBottomWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderLeftWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderLeftWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderTopStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderTopStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderRightStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderRightStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderBottomStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderBottomStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderLeftStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderLeftStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstyleFloat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().styleFloat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setclear)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clear)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdisplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().display)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvisibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().visibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlistStyleType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().listStyleType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlistStylePosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().listStylePosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlistStyleImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().listStyleImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlistStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().listStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwhiteSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().whiteSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().top)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setleft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().left)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetzIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().zIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoverflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().overflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpageBreakBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageBreakBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpageBreakAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageBreakAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcssText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cssText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcursor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cursor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setclip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setfilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().filter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettableLayout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tableLayout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderCollapse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderCollapse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().direction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbehavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().behavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setposition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().position)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetunicodeBidi)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unicodeBidi)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setright)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().right)(interface.as_raw(), Default::default());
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
            let _ = (interface.vtable().SettextAutospace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textAutospace)(interface.as_raw(), Default::default());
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
            let _ = (interface.vtable().SetoverflowX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().overflowX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetoverflowY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().overflowY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setaccelerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accelerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlayoutFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setzoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().zoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwordWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().wordWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextUnderlinePosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textUnderlinePosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarBaseColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarBaseColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarFaceColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarFaceColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setscrollbar3dLightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbar3dLightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarShadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarShadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarHighlightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarHighlightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarDarkShadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarDarkShadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarArrowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarArrowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarTrackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarTrackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwritingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().writingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextAlignLast)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textAlignLast)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextKashidaSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textKashidaSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextOverflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textOverflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetminHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().minHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsInterpolationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msInterpolationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmaxHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetminWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().minWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmaxWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxWidth)(interface.as_raw(), Default::default());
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
            let _ = (interface.vtable().SetalignmentBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().alignmentBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbaselineShift)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baselineShift)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdominantBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dominantBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfontSizeAdjust)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontSizeAdjust)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfontStretch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontStretch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setopacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().opacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetclipPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetclipRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setfill)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fill)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfillOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fillOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfillRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fillRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setkerning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().kerning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmarker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarkerEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().markerEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarkerMid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().markerMid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarkerStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().markerStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpointerEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pointerEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstopColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().stopColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstopOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().stopOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstroke)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().stroke)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstrokeDasharray)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().strokeDasharray)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstrokeDashoffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().strokeDashoffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstrokeLinecap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().strokeLinecap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstrokeLinejoin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().strokeLinejoin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstrokeMiterlimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().strokeMiterlimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstrokeOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().strokeOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstrokeWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().strokeWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextAnchor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textAnchor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetglyphOrientationHorizontal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().glyphOrientationHorizontal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetglyphOrientationVertical)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().glyphOrientationVertical)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderTopLeftRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderTopLeftRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderTopRightRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderTopRightRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderBottomRightRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderBottomRightRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderBottomLeftRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderBottomLeftRadius)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetclipTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetclipRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetclipLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcssFloat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cssFloat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackgroundClip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundClip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackgroundOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackgroundSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetboxShadow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().boxShadow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTransformOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTransformOrigin)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLChangeSink>();
            let _ = (interface.vtable().Notify)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTMLControlElement>();
            let _ = (interface.vtable().SettabIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tabIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().focus)(interface.as_raw());
            let _ = (interface.vtable().SetaccessKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accessKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonblur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onblur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonresize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onresize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().blur)(interface.as_raw());
            let _ = (interface.vtable().addFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().removeFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientLeft)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMAttribute>();
            let _ = (interface.vtable().nodeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnodeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nodeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().specified)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMNode>();
            let _ = (interface.vtable().nodeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hasChildNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().childNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertBefore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceChild)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().cloneNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().swapNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().appendChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().nodeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnodeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nodeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().firstChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lastChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().previousSibling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextSibling)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDTElement>();
            let _ = (interface.vtable().SetnoWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().noWrap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDocument3>();
            let _ = (interface.vtable().releaseCapture)(interface.as_raw());
            let _ = (interface.vtable().recalc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createTextNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().documentElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().uniqueID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attachEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().detachEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setonrowsdelete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onrowsdelete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonrowsinserted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onrowsinserted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncellchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncellchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondatasetchanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondatasetchanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondataavailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondataavailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondatasetcomplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondatasetcomplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonpropertychange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onpropertychange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdir)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dir)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncontextmenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncontextmenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonstop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onstop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createDocumentFragment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetenableDownload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().enableDownload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbaseUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().childNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetinheritStyleSheets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().inheritStyleSheets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforeeditfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeeditfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getElementsByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getElementById)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getElementsByTagName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEditHost>();
            let _ = (interface.vtable().SnapRect)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEditServices2>();
            let _ = (interface.vtable().MoveToSelectionAnchorEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveToSelectionEndEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreezeVirtualCaretPos)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnFreezeVirtualCaretPos)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEditServices>();
            let _ = (interface.vtable().AddDesigner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveDesigner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectionServices)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveToSelectionAnchor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveToSelectionEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElementCollection>();
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setlength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().tags)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElementCollection4>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().namedItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEventObj>();
            let _ = (interface.vtable().srcElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().altKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ctrlKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shiftKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetreturnValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().returnValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcancelBubble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cancelBubble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fromElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetkeyCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().keyCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().button)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().qualifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().reason)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().screenX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().screenY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().srcFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEventObj6>();
            let _ = (interface.vtable().actionURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().buttonID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFormElement3>();
            let _ = (interface.vtable().namedItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFrameBase>();
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setborder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().border)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetframeBorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frameBorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetframeSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frameSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarginWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarginHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnoResize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().noResize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setscrolling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrolling)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFrameElement3>();
            let _ = (interface.vtable().contentDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlongDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().longDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetframeBorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frameBorder)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLGenericElement>();
            let _ = (interface.vtable().recordset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().namedRecordset)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLImgElement3>();
            let _ = (interface.vtable().SetlongDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().longDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvrml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vrml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setlowsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lowsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdynsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dynsrc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLImgElement4>();
            let _ = (interface.vtable().naturalWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().naturalHeight)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLInputHiddenElement>();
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
            let interface = object.as_interface::<IHTMLIsIndexElement>();
            let _ = (interface.vtable().Setprompt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().prompt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().action)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMSCSSKeyframeRule>();
            let _ = (interface.vtable().SetkeyText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().keyText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().style)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMediaElement2>();
            let _ = (interface.vtable().SetcurrentTimeDouble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentTimeDouble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initialTimeDouble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().durationDouble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultPlaybackRateDouble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultPlaybackRateDouble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetplaybackRateDouble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().playbackRateDouble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvolumeDouble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().volumeDouble)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMediaError>();
            let _ = (interface.vtable().code)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMetaElement3>();
            let _ = (interface.vtable().Seturl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().url)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLModelessInit>();
            let _ = (interface.vtable().parameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().optionString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().moniker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().document)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLObjectElement>();
            let _ = (interface.vtable().object)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().classid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_recordset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().recordset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcodeBase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().codeBase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcodeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().codeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().code)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BaseHref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetaltHtml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().altHtml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hspace)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLObjectElement2>();
            let _ = (interface.vtable().namedRecordset)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Setclassid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().classid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPhraseElement2>();
            let _ = (interface.vtable().Setcite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dateTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPhraseElement3>();
            let _ = (interface.vtable().Setcite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cite)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSelectElement>();
            let _ = (interface.vtable().Setsize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmultiple)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().multiple)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().options)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetselectedIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectedIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setlength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().tags)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSelectElement2>();
            let _ = (interface.vtable().urns)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSelectionObject2>();
            let _ = (interface.vtable().createRangeCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().typeDetail)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSourceElement>();
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().media)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyle3>();
            let _ = (interface.vtable().SetlayoutFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setzoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().zoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwordWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().wordWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextUnderlinePosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textUnderlinePosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarBaseColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarBaseColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarFaceColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarFaceColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setscrollbar3dLightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbar3dLightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarShadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarShadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarHighlightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarHighlightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarDarkShadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarDarkShadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarArrowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarArrowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollbarTrackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarTrackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwritingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().writingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextAlignLast)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textAlignLast)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextKashidaSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textKashidaSpace)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyle4>();
            let _ = (interface.vtable().SettextOverflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textOverflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetminHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().minHeight)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyle5>();
            let _ = (interface.vtable().SetmsInterpolationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msInterpolationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmaxHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetminWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().minWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmaxWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxWidth)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetPage>();
            let _ = (interface.vtable().selector)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pseudoClass)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetsCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetsCollection2>();
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTable>();
            let _ = (interface.vtable().Setcols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setborder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().border)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setframe)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setrules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcellSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cellSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcellPadding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cellPadding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbackground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().background)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColorLight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColorLight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColorDark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColorDark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().refresh)(interface.as_raw());
            let _ = (interface.vtable().rows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdataPageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dataPageSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextPage)(interface.as_raw());
            let _ = (interface.vtable().previousPage)(interface.as_raw());
            let _ = (interface.vtable().tHead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tFoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tBodies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().caption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createTHead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deleteTHead)(interface.as_raw());
            let _ = (interface.vtable().createTFoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deleteTFoot)(interface.as_raw());
            let _ = (interface.vtable().createCaption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deleteCaption)(interface.as_raw());
            let _ = (interface.vtable().insertRow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreadystatechange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTable3>();
            let _ = (interface.vtable().Setsummary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().summary)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableCol2>();
            let _ = (interface.vtable().Setch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetchOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().chOff)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLUrnCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLXMLHttpRequest>();
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().responseBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().responseText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().responseXML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().statusText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().abort)(interface.as_raw());
            let _ = (interface.vtable().open)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().send)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAllResponseHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getResponseHeader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setRequestHeader)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLXMLHttpRequest2>();
            let _ = (interface.vtable().Settimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().timeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setontimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ontimeout)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IIMEServices>();
            let _ = (interface.vtable().GetActiveIMM)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMarkupServices>();
            let _ = (interface.vtable().CreateMarkupPointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateMarkupContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateElement)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CloneElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertElement)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Copy)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ParseString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ParseGlobal)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsScopedElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetElementTagId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTagIDForName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNameForTagID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MovePointersToRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveRangeToPointers)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginUndoUnit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EndUndoUnit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintManagerTemplatePrinter>();
            let _ = (interface.vtable().startPrint)(interface.as_raw());
            let _ = (interface.vtable().drawPreviewPage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setPageCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().invalidatePreview)(interface.as_raw());
            let _ = (interface.vtable().getPrintTaskOptionValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().endPrint)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPrintManagerTemplatePrinter2>();
            let _ = (interface.vtable().showHeaderFooter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shrinkToFit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().percentScale)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedInteger>();
            let _ = (interface.vtable().SetbaseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedPreserveAspectRatio>();
            let _ = (interface.vtable().putref_baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGElementInstance>();
            let _ = (interface.vtable().correspondingElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().correspondingUseElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().childNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().firstChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lastChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().previousSibling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextSibling)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGLengthList>();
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
            let interface = object.as_interface::<ISVGNumber>();
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegCurvetoCubicSmoothRel>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setx2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegLinetoAbs>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPoint>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().matrixTransform)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGRectElement>();
            let _ = (interface.vtable().putref_x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_rx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ry)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGStopElement>();
            let _ = (interface.vtable().putref_offset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGStylable>();
            let _ = (interface.vtable().className)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGTests>();
            let _ = (interface.vtable().requiredFeatures)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().requiredExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().systemLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hasExtension)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGTextContentElement>();
            let _ = (interface.vtable().putref_textLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_lengthAdjust)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lengthAdjust)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getNumberOfChars)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getComputedTextLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getSubStringLength)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getStartPositionOfChar)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getEndPositionOfChar)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getExtentOfChar)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getRotationOfChar)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getCharNumAtPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().selectSubString)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGTextPositioningElement>();
            let _ = (interface.vtable().putref_x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_dx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_dy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_rotate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rotate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISegment>();
            let _ = (interface.vtable().GetPointers)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISegmentList>();
            let _ = (interface.vtable().CreateIterator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEmpty)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISelectionServices>();
            let _ = (interface.vtable().SetSelectionType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMarkupContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSegment)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddElementSegment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveSegment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelectionServicesListener)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebBridge>();
            let _ = (interface.vtable().SetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().URL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScrollbar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Scrollbar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setembed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().embed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AboutBox)(interface.as_raw());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1017,
        "every cataloged Windows.Win32.Web.MsHtml COM method and required base vtable slot was dispatched"
    );
}
