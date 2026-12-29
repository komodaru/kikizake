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
    ICanvasImageData,
    IDispatch,
    ICanvasTextMetrics,
    IDOMException,
    IDOMMouseEvent,
    IDOMMouseWheelEvent,
    IDOMParserFactory,
    IDiagnosticsScriptEngine,
    IDisplayPointer,
    IDocumentRange,
    IElementBehaviorSite,
    IElementBehaviorSiteLayout2,
    IElementNamespaceTable,
    IEventException,
    IHTMLAnchorElement3,
    IHTMLAttributeCollection2,
    IHTMLAttributeCollection3,
    IHTMLAudioElementFactory,
    IHTMLBRElement,
    IHTMLBaseElement,
    IHTMLCSSNamespaceRule,
    IHTMLCommentElement2,
    IHTMLCommentElement3,
    IHTMLDOMAttribute3,
    IHTMLDOMImplementation,
    IHTMLDOMNode3,
    IHTMLDOMRange,
    IHTMLDOMTextNode,
    IHTMLDialog3,
    IHTMLDocument5,
    IHTMLDocument8,
    IHTMLDocumentCompatibleInfoCollection,
    IHTMLElement2,
    IHTMLElementCollection3,
    IHTMLEmbedElement,
    IHTMLEventObj5,
    IHTMLFontNamesCollection,
    IHTMLFrameBase3,
    IHTMLFrameSetElement2,
    IHTMLHRElement,
    IHTMLHeaderElement,
    IHTMLImgElement,
    IHTMLLabelElement2,
    IHTMLLinkElement3,
    IHTMLLinkElement4,
    IHTMLMSCSSKeyframesRule,
    IHTMLObjectElement3,
    IHTMLOptionElement3,
    IHTMLPainterEventInfo,
    IHTMLPainterOverlay,
    IHTMLParamElement2,
    IHTMLPerformanceTiming,
    IHTMLRectCollection,
    IHTMLRuleStyle,
    IHTMLRuleStyle2,
    IHTMLScreen2,
    IHTMLScreen3,
    IHTMLSelection,
    IHTMLStorage,
    IHTMLStorage2,
    IHTMLStyleFontFace,
    IHTMLStyleSheet,
    IHTMLStyleSheetRuleApplied,
    IHTMLTable2,
    IHTMLTable4,
    IHTMLTableRowMetrics,
    IHTMLTextAreaElement2,
    IHTMLTextRangeMetrics,
    IHTMLTimeRanges2,
    IHTMLTxtRangeCollection,
    IHTMLWindow2,
    IHTMLFramesCollection2,
    IHTMLWindow8,
    IHTMLXMLHttpRequestFactory,
    INavigatorGeolocation,
    IRulesAppliedCollection,
    ISVGAElement,
    ISVGAngle,
    ISVGAnimatedAngle,
    ISVGAnimatedNumber,
    ISVGException,
    ISVGGradientElement,
    ISVGLangSpace,
    ISVGLineElement,
    ISVGMaskElement,
    ISVGPathSegLinetoVerticalAbs,
    ISVGPathSegMovetoRel,
    ISVGPatternElement,
    ISVGPointList,
    ISVGRect,
    ISVGZoomAndPan,
    ISelectionServicesListener,
    IViewObjectPresentNotifySite,
    IViewObjectPresentSite,
    IWBScriptControl,
    IWPCBlockedUrls,
    IWebGeolocation
)]
#[derive(Default)]
struct MsHtmlContractMock04 {
    invocations: AtomicUsize,
}

impl MsHtmlContractMock04_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl ICanvasImageData_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IDispatch_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn GetTypeInfoCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetTypeInfo(&self, itinfo: u32, lcid: u32) -> windows_core::Result<ITypeInfo>;);
    impl_com_contract_result_method!(fn GetIDsOfNames(&self, riid: *const windows_core::GUID, rgsznames: *const windows_core::PCWSTR, cnames: u32, lcid: u32, rgdispid: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invoke(&self, dispidmember: i32, riid: *const windows_core::GUID, lcid: u32, wflags: win32_contract_bindings::Windows::Win32::System::Com::DISPATCH_FLAGS, pdispparams: *const win32_contract_bindings::Windows::Win32::System::Com::DISPPARAMS, pvarresult: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pexcepinfo: *mut win32_contract_bindings::Windows::Win32::System::Com::EXCEPINFO, puargerr: *mut u32) -> windows_core::Result<()>;);
}

impl ICanvasTextMetrics_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<f32>;);
}

impl IDOMException_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setcode(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn code(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn message(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDOMMouseEvent_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn screenX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn screenY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clientX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clientY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn ctrlKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn shiftKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn altKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn metaKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn button(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn relatedTarget(&self) -> windows_core::Result<IEventTarget>;);
    impl_com_contract_result_method!(fn initMouseEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, viewarg: windows_core::Ref<'_, IHTMLWindow2>, detailarg: i32, screenxarg: i32, screenyarg: i32, clientxarg: i32, clientyarg: i32, ctrlkeyarg: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, altkeyarg: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, shiftkeyarg: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, metakeyarg: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, buttonarg: u16, relatedtargetarg: windows_core::Ref<'_, IEventTarget>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getModifierState(&self, keyarg: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn buttons(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn fromElement(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn toElement(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn offsetX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn offsetY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn pageX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn pageY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn layerX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn layerY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn which(&self) -> windows_core::Result<u16>;);
}

impl IDOMMouseWheelEvent_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn wheelDelta(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn initMouseWheelEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, viewarg: windows_core::Ref<'_, IHTMLWindow2>, detailarg: i32, screenxarg: i32, screenyarg: i32, clientxarg: i32, clientyarg: i32, buttonarg: u16, relatedtargetarg: windows_core::Ref<'_, IEventTarget>, modifierslistarg: &windows_core::BSTR, wheeldeltaarg: i32) -> windows_core::Result<()>;);
}

impl IDOMParserFactory_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn create(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMParser>;);
}

impl IDiagnosticsScriptEngine_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn EvaluateScript(&self, pszscript: &windows_core::PCWSTR, pszscriptname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FireScriptMessageEvent(&self, psznames: *const windows_core::PCWSTR, pszvalues: *const windows_core::PCWSTR, ulpropertycount: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Detach(&self) -> windows_core::Result<()>;);
}

impl IDisplayPointer_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn MoveToPoint(&self, ptpoint: &win32_contract_bindings::Windows::Win32::Foundation::POINT, ecoordsystem: win32_contract_bindings::Windows::Win32::Web::MsHtml::COORD_SYSTEM, pelementcontext: windows_core::Ref<'_, IHTMLElement>, dwhittestoptions: u32) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn MoveUnit(&self, emoveunit: win32_contract_bindings::Windows::Win32::Web::MsHtml::DISPLAY_MOVEUNIT, lxpos: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PositionMarkupPointer(&self, pmarkuppointer: windows_core::Ref<'_, IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveToPointer(&self, pdisppointer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetPointerGravity(&self, egravity: win32_contract_bindings::Windows::Win32::Web::MsHtml::POINTER_GRAVITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPointerGravity(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::POINTER_GRAVITY>;);
    impl_com_contract_result_method!(fn SetDisplayGravity(&self, egravity: win32_contract_bindings::Windows::Win32::Web::MsHtml::DISPLAY_GRAVITY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDisplayGravity(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::DISPLAY_GRAVITY>;);
    impl_com_contract_result_method!(fn IsPositioned(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn Unposition(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsEqualTo(&self, pdisppointer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsLeftOf(&self, pdisppointer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsRightOf(&self, pdisppointer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn IsAtBOL(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveToMarkupPointer(&self, ppointer: windows_core::Ref<'_, IMarkupPointer>, pdisplinecontext: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ScrollIntoView(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLineInfo(&self) -> windows_core::Result<ILineInfo>;);
    impl_com_contract_result_method!(fn GetFlowElement(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn QueryBreaks(&self) -> windows_core::Result<u32>;);
}

impl IDocumentRange_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn createRange(&self) -> windows_core::Result<IHTMLDOMRange>;);
}

impl IElementBehaviorSite_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn GetElement(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn RegisterNotification(&self, levent: i32) -> windows_core::Result<()>;);
}

impl IElementBehaviorSiteLayout2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn GetFontInfo(&self, plf: *mut win32_contract_bindings::Windows::Win32::Graphics::Gdi::LOGFONTW) -> windows_core::Result<()>;);
}

impl IElementNamespaceTable_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn AddNamespace(&self, bstrnamespace: &windows_core::BSTR, bstrurn: &windows_core::BSTR, lflags: i32, pvarfactory: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IEventException_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setcode(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn code(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn message(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLAnchorElement3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setshape(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn shape(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcoords(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn coords(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLAttributeCollection2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn getNamedItem(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn setNamedItem(&self, ppnode: windows_core::Ref<'_, IHTMLDOMAttribute>) -> windows_core::Result<IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn removeNamedItem(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<IHTMLDOMAttribute>;);
}

impl IHTMLAttributeCollection3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn getNamedItem(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn setNamedItem(&self, pnodein: windows_core::Ref<'_, IHTMLDOMAttribute>) -> windows_core::Result<IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn removeNamedItem(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
}

impl IHTMLAudioElementFactory_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn create(&self, src: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLAudioElement>;);
}

impl IHTMLBRElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setclear(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLBaseElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settarget(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn target(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLCSSNamespaceRule_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn namespaceURI(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn prefix(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLCommentElement2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setdata(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn substringData(&self, offset: i32, count: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn appendData(&self, bstrstring: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn insertData(&self, offset: i32, bstrstring: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn deleteData(&self, offset: i32, count: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn replaceData(&self, offset: i32, count: i32, bstrstring: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IHTMLCommentElement3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn substringData(&self, offset: i32, count: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn insertData(&self, offset: i32, bstrstring: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn deleteData(&self, offset: i32, count: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn replaceData(&self, offset: i32, count: i32, bstrstring: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IHTMLDOMAttribute3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn SetnodeValue(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn nodeValue(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn specified(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn ownerElement(&self) -> windows_core::Result<IHTMLElement2>;);
}

impl IHTMLDOMImplementation_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn hasFeature(&self, bstrfeature: &windows_core::BSTR, version: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDOMNode3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setprefix(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn prefix(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn localName(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn namespaceURI(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettextContent(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textContent(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn isEqualNode(&self, othernode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode3>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn lookupNamespaceURI(&self, pvarprefix: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn lookupPrefix(&self, pvarnamespaceuri: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn isDefaultNamespace(&self, pvarnamespace: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn appendChild(&self, newchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn insertBefore(&self, newchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>, refchild: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn removeChild(&self, oldchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn replaceChild(&self, newchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>, oldchild: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn isSameNode(&self, othernode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode3>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn compareDocumentPosition(&self, othernode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn isSupported(&self, feature: &windows_core::BSTR, version: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDOMRange_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn startContainer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn startOffset(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn endContainer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn endOffset(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn collapsed(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn commonAncestorContainer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn setStart(&self, refnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, offset: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setEnd(&self, refnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, offset: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setStartBefore(&self, refnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setStartAfter(&self, refnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setEndBefore(&self, refnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setEndAfter(&self, refnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn collapse(&self, tostart: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectNode(&self, refnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectNodeContents(&self, refnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn compareBoundaryPoints(&self, how: i16, sourcerange: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn deleteContents(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn extractContents(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn cloneContents(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn insertNode(&self, newnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn surroundContents(&self, newparent: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cloneRange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMRange>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn detach(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getClientRects(&self) -> windows_core::Result<IHTMLRectCollection>;);
    impl_com_contract_result_method!(fn getBoundingClientRect(&self) -> windows_core::Result<IHTMLRect>;);
}

impl IHTMLDOMTextNode_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setdata(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn splitText(&self, offset: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
}

impl IHTMLDialog3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setunadorned(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn unadorned(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetdialogHide(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dialogHide(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLDocument5_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setonmousewheel(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmousewheel(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn doctype(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn implementation(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMImplementation>;);
    impl_com_contract_result_method!(fn createAttribute(&self, bstrattrname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn createComment(&self, bstrdata: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn Setonfocusin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocusin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonfocusout(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocusout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonactivate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onactivate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondeactivate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondeactivate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonbeforeactivate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeactivate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonbeforedeactivate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforedeactivate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn compatMode(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLDocument8_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setonmscontentzoom(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmscontentzoom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointerdown(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointerdown(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointermove(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointermove(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointerup(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointerup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointerover(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointerover(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointerout(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointerout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointercancel(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointercancel(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointerhover(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointerhover(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgesturestart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgesturestart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgesturechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgesturechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgestureend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgestureend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgesturehold(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgesturehold(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgesturetap(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgesturetap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgesturedoubletap(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgesturedoubletap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsinertiastart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsinertiastart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn elementsFromPoint(&self, x: f32, y: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMChildrenCollection>;);
    impl_com_contract_result_method!(fn elementsFromRect(&self, left: f32, top: f32, width: f32, height: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMChildrenCollection>;);
    impl_com_contract_result_method!(fn Setonmsmanipulationstatechanged(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsmanipulationstatechanged(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsCapsLockWarningOff(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msCapsLockWarningOff(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDocumentCompatibleInfoCollection_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocumentCompatibleInfo>;);
}

impl IHTMLElement2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn scopeName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn setCapture(&self, containercapture: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn releaseCapture(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setonlosecapture(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onlosecapture(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn componentFromPoint(&self, x: i32, y: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn doScroll(&self, component: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setonscroll(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onscroll(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondrag(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondrag(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragenter(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragenter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragover(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragover(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragleave(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragleave(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondrop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondrop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonbeforecut(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforecut(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncut(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncut(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonbeforecopy(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforecopy(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncopy(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncopy(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonbeforepaste(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforepaste(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonpaste(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onpaste(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn currentStyle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLCurrentStyle>;);
    impl_com_contract_result_method!(fn Setonpropertychange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onpropertychange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn getClientRects(&self) -> windows_core::Result<IHTMLRectCollection>;);
    impl_com_contract_result_method!(fn getBoundingClientRect(&self) -> windows_core::Result<IHTMLRect>;);
    impl_com_contract_result_method!(fn setExpression(&self, propname: &windows_core::BSTR, expression: &windows_core::BSTR, language: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getExpression(&self, propname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn removeExpression(&self, propname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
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
    impl_com_contract_result_method!(fn attachEvent(&self, event: &windows_core::BSTR, pdisp: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn detachEvent(&self, event: &windows_core::BSTR, pdisp: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonreadystatechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreadystatechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonrowsdelete(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onrowsdelete(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonrowsinserted(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onrowsinserted(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncellchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncellchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setdir(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dir(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn createControlRange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn scrollHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn scrollWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetscrollTop(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetscrollLeft(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollLeft(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clearAttributes(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn mergeAttributes(&self, mergethis: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setoncontextmenu(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncontextmenu(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn insertAdjacentElement(&self, r#where: &windows_core::BSTR, insertedelement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn applyElement(&self, apply: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>, r#where: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn getAdjacentText(&self, r#where: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn replaceAdjacentText(&self, r#where: &windows_core::BSTR, newtext: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn canHaveChildren(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn addBehavior(&self, bstrurl: &windows_core::BSTR, pvarfactory: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn removeBehavior(&self, cookie: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn runtimeStyle(&self) -> windows_core::Result<IHTMLStyle>;);
    impl_com_contract_result_method!(fn behaviorUrns(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn SettagUrn(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tagUrn(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonbeforeeditfocus(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeeditfocus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn readyStateValue(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn getElementsByTagName(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLElementCollection>;);
}

impl IHTMLElementCollection3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn namedItem(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLEmbedElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Sethidden(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hidden(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn palette(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn pluginspage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setunits(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn units(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLEventObj5_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Seturl(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn url(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdata(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn source(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Setorigin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn origin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setissession(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn issession(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLFontNamesCollection_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLFrameBase3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn SetlongDesc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn longDesc(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLFrameSetElement2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setonbeforeprint(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeprint(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonafterprint(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onafterprint(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLHRElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcolor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn color(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetnoShade(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn noShade(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setsize(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn size(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLHeaderElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLImgElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn SetisMap(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn isMap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetuseMap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn useMap(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn mimeType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fileSize(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fileCreatedDate(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fileModifiedDate(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fileUpdatedDate(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn protocol(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn nameProp(&self) -> windows_core::Result<windows_core::BSTR>;);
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

impl IHTMLLabelElement2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFormElement>;);
}

impl IHTMLLinkElement3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setcharset(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn charset(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethreflang(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hreflang(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLLinkElement4_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLMSCSSKeyframesRule_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn cssRules(&self) -> windows_core::Result<IHTMLStyleSheetRulesCollection>;);
    impl_com_contract_result_method!(fn appendRule(&self, bstrrule: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn deleteRule(&self, bstrkey: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn findRule(&self, bstrkey: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLMSCSSKeyframeRule>;);
}

impl IHTMLObjectElement3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setarchive(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn archive(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setalt(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn alt(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdeclare(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn declare(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setstandby(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn standby(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setborder(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn border(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetuseMap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn useMap(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLOptionElement3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setlabel(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn label(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLPainterEventInfo_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn GetEventInfoFlags(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn GetEventTarget(&self, ppelement: *const Option<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetCursor(&self, lpartid: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn StringFromPartID(&self, lpartid: i32) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLPainterOverlay_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn OnMove(&self, rcdevice: &win32_contract_bindings::Windows::Win32::Foundation::RECT) -> windows_core::Result<()>;);
}

impl IHTMLParamElement2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetvalueType(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn valueType(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLPerformanceTiming_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn navigationStart(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn unloadEventStart(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn unloadEventEnd(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn redirectStart(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn redirectEnd(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn fetchStart(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn domainLookupStart(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn domainLookupEnd(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn connectStart(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn connectEnd(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn requestStart(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn responseStart(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn responseEnd(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn domLoading(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn domInteractive(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn domContentLoadedEventStart(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn domContentLoadedEventEnd(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn domComplete(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn loadEventStart(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn loadEventEnd(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn msFirstPaint(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn toJSON(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLRectCollection_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, pvarindex: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLRuleStyle_Impl for MsHtmlContractMock04_Impl {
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
    impl_com_contract_result_method!(fn SettextDecorationNone(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textDecorationNone(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SettextDecorationUnderline(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textDecorationUnderline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SettextDecorationOverline(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textDecorationOverline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SettextDecorationLineThrough(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textDecorationLineThrough(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SettextDecorationBlink(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textDecorationBlink(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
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
    impl_com_contract_result_method!(fn position(&self) -> windows_core::Result<windows_core::BSTR>;);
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
    impl_com_contract_result_method!(fn setAttribute(&self, strattributename: &windows_core::BSTR, attributevalue: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, lflags: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getAttribute(&self, strattributename: &windows_core::BSTR, lflags: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn removeAttribute(&self, strattributename: &windows_core::BSTR, lflags: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLRuleStyle2_Impl for MsHtmlContractMock04_Impl {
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
}

impl IHTMLScreen2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn logicalXDPI(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn logicalYDPI(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn deviceXDPI(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn deviceYDPI(&self) -> windows_core::Result<i32>;);
}

impl IHTMLScreen3_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn systemXDPI(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn systemYDPI(&self) -> windows_core::Result<i32>;);
}

impl IHTMLSelection_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn anchorNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn anchorOffset(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn focusNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn focusOffset(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn isCollapsed(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn collapse(&self, parentnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, offfset: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn collapseToStart(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn collapseToEnd(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectAllChildren(&self, parentnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn deleteFromDocument(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rangeCount(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn getRangeAt(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMRange>;);
    impl_com_contract_result_method!(fn addRange(&self, range: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn removeRange(&self, range: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn removeAllRanges(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLStorage_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn remainingSpace(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn key(&self, lindex: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn getItem(&self, bstrkey: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn setItem(&self, bstrkey: &windows_core::BSTR, bstrvalue: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn removeItem(&self, bstrkey: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<()>;);
}

impl IHTMLStorage2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn setItem(&self, bstrkey: &windows_core::BSTR, bstrvalue: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IHTMLStyleFontFace_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setfontsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fontsrc(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLStyleSheet_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Settitle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn title(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn parentStyleSheet(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStyleSheet>;);
    impl_com_contract_result_method!(fn owningElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn Setdisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn disabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn readOnly(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn imports(&self) -> windows_core::Result<IHTMLStyleSheetsCollection>;);
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn id(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn addImport(&self, bstrurl: &windows_core::BSTR, lindex: i32) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn addRule(&self, bstrselector: &windows_core::BSTR, bstrstyle: &windows_core::BSTR, lindex: i32) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn removeImport(&self, lindex: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn removeRule(&self, lindex: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setmedia(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn media(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcssText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cssText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn rules(&self) -> windows_core::Result<IHTMLStyleSheetRulesCollection>;);
}

impl IHTMLStyleSheetRuleApplied_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn msSpecificity(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn msGetSpecificity(&self, index: i32) -> windows_core::Result<i32>;);
}

impl IHTMLTable2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn firstPage(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lastPage(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cells(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn moveRow(&self, indexfrom: i32, indexto: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLTable4_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn putref_tHead(&self, v: windows_core::Ref<'_, IHTMLTableSection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tHead(&self) -> windows_core::Result<IHTMLTableSection>;);
    impl_com_contract_result_method!(fn putref_tFoot(&self, v: windows_core::Ref<'_, IHTMLTableSection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tFoot(&self) -> windows_core::Result<IHTMLTableSection>;);
    impl_com_contract_result_method!(fn putref_caption(&self, v: windows_core::Ref<'_, IHTMLTableCaption>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn caption(&self) -> windows_core::Result<IHTMLTableCaption>;);
    impl_com_contract_result_method!(fn insertRow(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn deleteRow(&self, index: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn createTBody(&self) -> windows_core::Result<IHTMLTableSection>;);
}

impl IHTMLTableRowMetrics_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn clientHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clientWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clientTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clientLeft(&self) -> windows_core::Result<i32>;);
}

impl IHTMLTextAreaElement2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn SetselectionStart(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectionStart(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetselectionEnd(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectionEnd(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn setSelectionRange(&self, start: i32, end: i32) -> windows_core::Result<()>;);
}

impl IHTMLTextRangeMetrics_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn offsetTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn offsetLeft(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn boundingTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn boundingLeft(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn boundingWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn boundingHeight(&self) -> windows_core::Result<i32>;);
}

impl IHTMLTimeRanges2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn startDouble(&self, index: i32) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn endDouble(&self, index: i32) -> windows_core::Result<f64>;);
}

impl IHTMLTxtRangeCollection_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, pvarindex: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLWindow2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn frames(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFramesCollection2>;);
    impl_com_contract_result_method!(fn SetdefaultStatus(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defaultStatus(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setstatus(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn status(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn setTimeout(&self, expression: &windows_core::BSTR, msec: i32, language: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clearTimeout(&self, timerid: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn alert(&self, message: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn confirm(&self, message: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn prompt(&self, message: &windows_core::BSTR, defstr: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Image(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLImageElementFactory>;);
    impl_com_contract_result_method!(fn location(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLLocation>;);
    impl_com_contract_result_method!(fn history(&self) -> windows_core::Result<IOmHistory>;);
    impl_com_contract_result_method!(fn close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setopener(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn opener(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn navigator(&self) -> windows_core::Result<IOmNavigator>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn parent(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>;);
    impl_com_contract_result_method!(fn open(&self, url: &windows_core::BSTR, name: &windows_core::BSTR, features: &windows_core::BSTR, replace: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>;);
    impl_com_contract_result_method!(fn self_(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>;);
    impl_com_contract_result_method!(fn top(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>;);
    impl_com_contract_result_method!(fn window(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>;);
    impl_com_contract_result_method!(fn navigate(&self, url: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setonfocus(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonblur(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onblur(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonbeforeunload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeunload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonunload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onunload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonhelp(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onhelp(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonerror(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerror(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonresize(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onresize(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonscroll(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onscroll(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn document(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>;);
    impl_com_contract_result_method!(fn event(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLEventObj>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn showModalDialog(&self, dialog: &windows_core::BSTR, varargin: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, varoptions: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn showHelp(&self, helpurl: &windows_core::BSTR, helparg: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, features: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn screen(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLScreen>;);
    impl_com_contract_result_method!(fn Option(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLOptionElementFactory>;);
    impl_com_contract_result_method!(fn focus(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn closed(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn blur(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scroll(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clientInformation(&self) -> windows_core::Result<IOmNavigator>;);
    impl_com_contract_result_method!(fn setInterval(&self, expression: &windows_core::BSTR, msec: i32, language: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clearInterval(&self, timerid: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetoffscreenBuffering(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn offscreenBuffering(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn execScript(&self, code: &windows_core::BSTR, language: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn scrollBy(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollTo(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn moveTo(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn moveBy(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn resizeTo(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn resizeBy(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn external(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLFramesCollection2_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn item(&self, pvarindex: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
}

impl IHTMLWindow8_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setonmspointerdown(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointerdown(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointermove(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointermove(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointerup(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointerup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointerover(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointerover(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointerout(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointerout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointercancel(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointercancel(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmspointerhover(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmspointerhover(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgesturestart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgesturestart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgesturechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgesturechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgestureend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgestureend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgesturehold(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgesturehold(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgesturetap(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgesturetap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgesturedoubletap(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgesturedoubletap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsinertiastart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsinertiastart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn applicationCache(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLApplicationCache>;);
    impl_com_contract_result_method!(fn Setonpopstate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onpopstate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLXMLHttpRequestFactory_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn create(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLXMLHttpRequest>;);
}

impl INavigatorGeolocation_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn geolocation(&self) -> windows_core::Result<IWebGeolocation>;);
}

impl IRulesAppliedCollection_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IRulesApplied>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn element(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn propertyInheritedFrom(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IRulesApplied>;);
    impl_com_contract_result_method!(fn propertyCount(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn property(&self, index: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn propertyInheritedTrace(&self, name: &windows_core::BSTR, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IRulesApplied>;);
    impl_com_contract_result_method!(fn propertyInheritedTraceLength(&self, name: &windows_core::BSTR) -> windows_core::Result<i32>;);
}

impl ISVGAElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn putref_target(&self, v: windows_core::Ref<'_, ISVGAnimatedString>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn target(&self) -> windows_core::Result<ISVGAnimatedString>;);
}

impl ISVGAngle_Impl for MsHtmlContractMock04_Impl {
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

impl ISVGAnimatedAngle_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn putref_baseVal(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAngle>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAngle>;);
    impl_com_contract_result_method!(fn putref_animVal(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAngle>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAngle>;);
}

impl ISVGAnimatedNumber_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn SetbaseVal(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetanimVal(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<f32>;);
}

impl ISVGException_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setcode(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn code(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn message(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl ISVGGradientElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn putref_gradientUnits(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn gradientUnits(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
    impl_com_contract_result_method!(fn putref_gradientTransform(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedTransformList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn gradientTransform(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedTransformList>;);
    impl_com_contract_result_method!(fn putref_spreadMethod(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn spreadMethod(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
}

impl ISVGLangSpace_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setxmllang(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn xmllang(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setxmlspace(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn xmlspace(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl ISVGLineElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn putref_x1(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x1(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_y1(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y1(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_x2(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x2(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_y2(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y2(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
}

impl ISVGMaskElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn putref_maskUnits(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maskUnits(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
    impl_com_contract_result_method!(fn putref_maskContentUnits(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maskContentUnits(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
    impl_com_contract_result_method!(fn putref_x(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_y(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_width(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_height(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
}

impl ISVGPathSegLinetoVerticalAbs_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
}

impl ISVGPathSegMovetoRel_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
}

impl ISVGPatternElement_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn putref_patternUnits(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn patternUnits(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
    impl_com_contract_result_method!(fn putref_patternContentUnits(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn patternContentUnits(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
    impl_com_contract_result_method!(fn putref_patternTransform(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedTransformList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn patternTransform(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedTransformList>;);
    impl_com_contract_result_method!(fn putref_x(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_y(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_width(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_height(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
}

impl ISVGPointList_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn SetnumberOfItems(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn numberOfItems(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn initialize(&self, pnewitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
    impl_com_contract_result_method!(fn getItem(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
    impl_com_contract_result_method!(fn insertItemBefore(&self, pnewitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
    impl_com_contract_result_method!(fn replaceItem(&self, pnewitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
    impl_com_contract_result_method!(fn removeItem(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
    impl_com_contract_result_method!(fn appendItem(&self, pnewitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
}

impl ISVGRect_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<f32>;);
}

impl ISVGZoomAndPan_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn zoomAndPan(&self) -> windows_core::Result<i16>;);
}

impl ISelectionServicesListener_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn BeginSelectionUndo(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn EndSelectionUndo(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnSelectedElementExit(&self, pielementstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, pielementend: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, pielementcontentstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, pielementcontentend: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnChangeType(&self, etype: win32_contract_bindings::Windows::Win32::Web::MsHtml::SELECTION_TYPE, pilistener: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISelectionServicesListener>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetTypeDetail(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IViewObjectPresentNotifySite_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn RequestFrame(&self) -> windows_core::Result<()>;);
}

impl IViewObjectPresentSite_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn CreateSurfacePresenter(&self, pdevice: windows_core::Ref<'_, windows_core::IUnknown>, width: u32, height: u32, backbuffercount: u32, format: win32_contract_bindings::Windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT, mode: win32_contract_bindings::Windows::Win32::Web::MsHtml::VIEW_OBJECT_ALPHA_MODE) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISurfacePresenter>;);
    impl_com_contract_result_method!(fn IsHardwareComposition(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn SetCompositionMode(&self, mode: win32_contract_bindings::Windows::Win32::Web::MsHtml::VIEW_OBJECT_COMPOSITION_MODE) -> windows_core::Result<()>;);
}

impl IWBScriptControl_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn raiseEvent(&self, name: &windows_core::BSTR, eventdata: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bubbleEvent(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setContextMenu(&self, menuitempairs: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetselectableContent(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectableContent(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn frozen(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setscrollbar(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollbar(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn version(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn visibility(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setonvisibilitychange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onvisibilitychange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IWPCBlockedUrls_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn GetCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetUrl(&self, dwidx: u32) -> windows_core::Result<windows_core::BSTR>;);
}

impl IWebGeolocation_Impl for MsHtmlContractMock04_Impl {
    impl_com_contract_result_method!(fn getCurrentPosition(&self, successcallback: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, errorcallback: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, options: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn watchPosition(&self, successcallback: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, errorcallback: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, options: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clearWatch(&self, watchid: i32) -> windows_core::Result<()>;);
}

#[test]
fn mshtml_com_contract_vtables_dispatch_all_methods_04() {
    let object = ComObject::new(MsHtmlContractMock04::default());
    unsafe {
        {
            let interface = object.as_interface::<ICanvasImageData>();
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICanvasTextMetrics>();
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMException>();
            let _ = (interface.vtable().Setcode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().code)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().message)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMMouseEvent>();
            let _ = (interface.vtable().screenX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().screenY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ctrlKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shiftKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().altKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().metaKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().button)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().relatedTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initMouseEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getModifierState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().buttons)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fromElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layerX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layerY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().which)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMMouseWheelEvent>();
            let _ = (interface.vtable().wheelDelta)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initMouseWheelEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMParserFactory>();
            let _ = (interface.vtable().create)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiagnosticsScriptEngine>();
            let _ = (interface.vtable().EvaluateScript)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FireScriptMessageEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Detach)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDisplayPointer>();
            let _ = (interface.vtable().MoveToPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveUnit)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PositionMarkupPointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveToPointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPointerGravity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPointerGravity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayGravity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayGravity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPositioned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unposition)(interface.as_raw());
            let _ = (interface.vtable().IsEqualTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsLeftOf)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsRightOf)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsAtBOL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveToMarkupPointer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ScrollIntoView)(interface.as_raw());
            let _ = (interface.vtable().GetLineInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlowElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryBreaks)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDocumentRange>();
            let _ = (interface.vtable().createRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorSite>();
            let _ = (interface.vtable().GetElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RegisterNotification)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorSiteLayout2>();
            let _ = (interface.vtable().GetFontInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementNamespaceTable>();
            let _ = (interface.vtable().AddNamespace)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEventException>();
            let _ = (interface.vtable().Setcode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().code)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().message)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAnchorElement3>();
            let _ = (interface.vtable().Setshape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcoords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().coords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAttributeCollection2>();
            let _ = (interface.vtable().getNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeNamedItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAttributeCollection3>();
            let _ = (interface.vtable().getNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAudioElementFactory>();
            let _ = (interface.vtable().create)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBRElement>();
            let _ = (interface.vtable().Setclear)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clear)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBaseElement>();
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().target)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCSSNamespaceRule>();
            let _ = (interface.vtable().namespaceURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().prefix)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCommentElement2>();
            let _ = (interface.vtable().Setdata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().substringData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().appendData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCommentElement3>();
            let _ = (interface.vtable().substringData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().insertData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMAttribute3>();
            let _ = (interface.vtable().SetnodeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nodeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().specified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ownerElement)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMImplementation>();
            let _ = (interface.vtable().hasFeature)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMNode3>();
            let _ = (interface.vtable().Setprefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().prefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().localName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().namespaceURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isEqualNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().lookupNamespaceURI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().lookupPrefix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().isDefaultNamespace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().appendChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().insertBefore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceChild)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().isSameNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().compareDocumentPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().isSupported)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMRange>();
            let _ = (interface.vtable().startContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().startOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().endContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().endOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().collapsed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().commonAncestorContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setStart)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setEnd)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setStartBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setStartAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setEndBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setEndAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().collapse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectNodeContents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().compareBoundaryPoints)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteContents)(interface.as_raw());
            let _ = (interface.vtable().extractContents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cloneContents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().surroundContents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cloneRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().detach)(interface.as_raw());
            let _ = (interface.vtable().getClientRects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getBoundingClientRect)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMTextNode>();
            let _ = (interface.vtable().Setdata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().splitText)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDialog3>();
            let _ = (interface.vtable().Setunadorned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unadorned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdialogHide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dialogHide)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDocument5>();
            let _ = (interface.vtable().Setonmousewheel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmousewheel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().doctype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().implementation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createComment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setonfocusin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocusin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfocusout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocusout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforedeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforedeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().compatMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDocument8>();
            let _ = (interface.vtable().Setonmscontentzoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmscontentzoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointerdown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointerdown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointermove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointermove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointerup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointerup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointerover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointerover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointerout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointerout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointercancel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointercancel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointerhover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointerhover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgesturestart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgesturestart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgesturechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgesturechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgestureend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgestureend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgesturehold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgesturehold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgesturetap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgesturetap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgesturedoubletap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgesturedoubletap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsinertiastart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsinertiastart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().elementsFromPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().elementsFromRect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Setonmsmanipulationstatechanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsmanipulationstatechanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsCapsLockWarningOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msCapsLockWarningOff)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDocumentCompatibleInfoCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElement2>();
            let _ = (interface.vtable().scopeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setCapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().releaseCapture)(interface.as_raw());
            let _ = (interface.vtable().Setonlosecapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onlosecapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().componentFromPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().doScroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonscroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onscroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondrag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondrag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragleave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragleave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondrop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondrop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforecut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforecut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforecopy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforecopy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncopy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncopy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforepaste)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforepaste)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonpaste)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onpaste)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonpropertychange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onpropertychange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getClientRects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getBoundingClientRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setExpression)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getExpression)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeExpression)(interface.as_raw(), Default::default(), Default::default());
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
            let _ = (interface.vtable().attachEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().detachEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonrowsdelete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onrowsdelete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonrowsinserted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onrowsinserted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncellchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncellchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdir)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dir)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createControlRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clearAttributes)(interface.as_raw());
            let _ = (interface.vtable().mergeAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncontextmenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncontextmenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertAdjacentElement)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().applyElement)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getAdjacentText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceAdjacentText)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().canHaveChildren)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addBehavior)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeBehavior)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().runtimeStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().behaviorUrns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettagUrn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tagUrn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforeeditfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeeditfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyStateValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getElementsByTagName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElementCollection3>();
            let _ = (interface.vtable().namedItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEmbedElement>();
            let _ = (interface.vtable().Sethidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().palette)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pluginspage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setunits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().units)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEventObj5>();
            let _ = (interface.vtable().Seturl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().source)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setorigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().origin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setissession)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().issession)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFontNamesCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFrameBase3>();
            let _ = (interface.vtable().SetlongDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().longDesc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFrameSetElement2>();
            let _ = (interface.vtable().Setonbeforeprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonafterprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onafterprint)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLHRElement>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcolor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().color)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnoShade)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().noShade)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().size)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLHeaderElement>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLImgElement>();
            let _ = (interface.vtable().SetisMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuseMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().useMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileCreatedDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileModifiedDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileUpdatedDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nameProp)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IHTMLLabelElement2>();
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLLinkElement3>();
            let _ = (interface.vtable().Setcharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().charset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethreflang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hreflang)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLLinkElement4>();
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMSCSSKeyframesRule>();
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cssRules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().appendRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deleteRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().findRule)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLObjectElement3>();
            let _ = (interface.vtable().Setarchive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().archive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setalt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().alt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdeclare)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().declare)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstandby)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().standby)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setborder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().border)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuseMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().useMap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLOptionElement3>();
            let _ = (interface.vtable().Setlabel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().label)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPainterEventInfo>();
            let _ = (interface.vtable().GetEventInfoFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCursor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StringFromPartID)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPainterOverlay>();
            let _ = (interface.vtable().OnMove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLParamElement2>();
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvalueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().valueType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPerformanceTiming>();
            let _ = (interface.vtable().navigationStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unloadEventStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unloadEventEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().redirectStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().redirectEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fetchStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().domainLookupStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().domainLookupEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().connectStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().connectEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().requestStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().responseStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().responseEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().domLoading)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().domInteractive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().domContentLoadedEventStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().domContentLoadedEventEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().domComplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().loadEventStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().loadEventEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFirstPaint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toJSON)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLRectCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLRuleStyle>();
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
            let _ = (interface.vtable().SettextDecorationNone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textDecorationNone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextDecorationUnderline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textDecorationUnderline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextDecorationOverline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textDecorationOverline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextDecorationLineThrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textDecorationLineThrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextDecorationBlink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textDecorationBlink)(interface.as_raw(), Default::default());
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
            let _ = (interface.vtable().position)(interface.as_raw(), Default::default());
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
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLRuleStyle2>();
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
        }
        {
            let interface = object.as_interface::<IHTMLScreen2>();
            let _ = (interface.vtable().logicalXDPI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().logicalYDPI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deviceXDPI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deviceYDPI)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLScreen3>();
            let _ = (interface.vtable().systemXDPI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().systemYDPI)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSelection>();
            let _ = (interface.vtable().anchorNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().anchorOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().focusNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().focusOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isCollapsed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().collapse)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().collapseToStart)(interface.as_raw());
            let _ = (interface.vtable().collapseToEnd)(interface.as_raw());
            let _ = (interface.vtable().selectAllChildren)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deleteFromDocument)(interface.as_raw());
            let _ = (interface.vtable().rangeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getRangeAt)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().addRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().removeRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().removeAllRanges)(interface.as_raw());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStorage>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().remainingSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().key)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTMLStorage2>();
            let _ = (interface.vtable().setItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleFontFace>();
            let _ = (interface.vtable().Setfontsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontsrc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheet>();
            let _ = (interface.vtable().Settitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentStyleSheet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().owningElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().imports)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addImport)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().addRule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeImport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().removeRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().media)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcssText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cssText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rules)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetRuleApplied>();
            let _ = (interface.vtable().msSpecificity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msGetSpecificity)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTable2>();
            let _ = (interface.vtable().firstPage)(interface.as_raw());
            let _ = (interface.vtable().lastPage)(interface.as_raw());
            let _ = (interface.vtable().cells)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().moveRow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTable4>();
            let _ = (interface.vtable().putref_tHead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tHead)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_tFoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tFoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_caption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().caption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertRow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createTBody)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableRowMetrics>();
            let _ = (interface.vtable().clientHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientLeft)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTextAreaElement2>();
            let _ = (interface.vtable().SetselectionStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectionStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetselectionEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectionEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setSelectionRange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTextRangeMetrics>();
            let _ = (interface.vtable().offsetTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().boundingTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().boundingLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().boundingWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().boundingHeight)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTimeRanges2>();
            let _ = (interface.vtable().startDouble)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().endDouble)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTxtRangeCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLWindow2>();
            let _ = (interface.vtable().frames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setTimeout)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().clearTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().alert)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().confirm)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().prompt)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Image)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().location)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().history)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().close)(interface.as_raw());
            let _ = (interface.vtable().Setopener)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().opener)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().navigator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().open)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().self_)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().top)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().window)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().navigate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonblur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onblur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforeunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonhelp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onhelp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonresize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onresize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonscroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onscroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().document)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().showModalDialog)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().showHelp)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().screen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Option)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().focus)(interface.as_raw());
            let _ = (interface.vtable().closed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().blur)(interface.as_raw());
            let _ = (interface.vtable().scroll)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().clientInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setInterval)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().clearInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetoffscreenBuffering)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offscreenBuffering)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().execScript)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollBy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().scrollTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().moveTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().moveBy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().resizeTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().resizeBy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().external)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFramesCollection2>();
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLWindow8>();
            let _ = (interface.vtable().Setonmspointerdown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointerdown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointermove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointermove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointerup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointerup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointerover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointerover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointerout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointerout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointercancel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointercancel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmspointerhover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmspointerhover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgesturestart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgesturestart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgesturechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgesturechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgestureend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgestureend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgesturehold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgesturehold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgesturetap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgesturetap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgesturedoubletap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgesturedoubletap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsinertiastart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsinertiastart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().applicationCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonpopstate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onpopstate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLXMLHttpRequestFactory>();
            let _ = (interface.vtable().create)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INavigatorGeolocation>();
            let _ = (interface.vtable().geolocation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRulesAppliedCollection>();
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().element)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().propertyInheritedFrom)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().propertyCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().property)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().propertyInheritedTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().propertyInheritedTraceLength)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAElement>();
            let _ = (interface.vtable().putref_target)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().target)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAngle>();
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
            let interface = object.as_interface::<ISVGAnimatedAngle>();
            let _ = (interface.vtable().putref_baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedNumber>();
            let _ = (interface.vtable().SetbaseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGException>();
            let _ = (interface.vtable().Setcode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().code)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().message)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGGradientElement>();
            let _ = (interface.vtable().putref_gradientUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().gradientUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_gradientTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().gradientTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_spreadMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().spreadMethod)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGLangSpace>();
            let _ = (interface.vtable().Setxmllang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().xmllang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setxmlspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().xmlspace)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGLineElement>();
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
            let interface = object.as_interface::<ISVGMaskElement>();
            let _ = (interface.vtable().putref_maskUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maskUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_maskContentUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maskContentUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegLinetoVerticalAbs>();
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegMovetoRel>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPatternElement>();
            let _ = (interface.vtable().putref_patternUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().patternUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_patternContentUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().patternContentUnits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_patternTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().patternTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPointList>();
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
            let interface = object.as_interface::<ISVGRect>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGZoomAndPan>();
            let _ = (interface.vtable().zoomAndPan)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISelectionServicesListener>();
            let _ = (interface.vtable().BeginSelectionUndo)(interface.as_raw());
            let _ = (interface.vtable().EndSelectionUndo)(interface.as_raw());
            let _ = (interface.vtable().OnSelectedElementExit)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnChangeType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTypeDetail)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewObjectPresentNotifySite>();
            let _ = (interface.vtable().RequestFrame)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IViewObjectPresentSite>();
            let _ = (interface.vtable().CreateSurfacePresenter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsHardwareComposition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCompositionMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWBScriptControl>();
            let _ = (interface.vtable().raiseEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().bubbleEvent)(interface.as_raw());
            let _ = (interface.vtable().setContextMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetselectableContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectableContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frozen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setscrollbar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().visibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonvisibilitychange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onvisibilitychange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWPCBlockedUrls>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUrl)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebGeolocation>();
            let _ = (interface.vtable().getCurrentPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().watchPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().clearWatch)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1014,
        "every cataloged Windows.Win32.Web.MsHtml COM method and required base vtable slot was dispatched"
    );
}
