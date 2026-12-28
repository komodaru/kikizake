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
    ICSSFilter,
    ICanvasRenderingContext2D,
    IDispatch,
    IDOMCustomEvent,
    IDOMDocumentType,
    IDOMEvent,
    IDOMMSManipulationEvent,
    IDOMProgressEvent,
    IDOMXmlSerializerFactory,
    IDebugCallbackNotificationHandler,
    IDiagnosticsScriptEngineSite,
    IElementBehaviorFactory,
    IElementBehaviorLayout,
    IElementBehaviorRender,
    IElementNamespace,
    IElementSelector,
    IFontNames,
    IHTCAttachBehavior2,
    IHTMLAnchorElement,
    IHTMLAppBehavior,
    IHTMLApplicationCache,
    IHTMLAreaElement,
    IHTMLAreaElement2,
    IHTMLBlockElement,
    IHTMLBodyElement2,
    IHTMLCSSStyleDeclaration4,
    IHTMLChangePlayback,
    IHTMLCurrentStyle4,
    IHTMLCurrentStyle5,
    IHTMLDListElement,
    IHTMLDOMChildrenCollection,
    IHTMLDOMConstructorCollection,
    IHTMLDataTransfer,
    IHTMLDocument,
    IHTMLDocument2,
    IHTMLEditDesigner,
    IHTMLEditServices,
    IHTMLElement7,
    IHTMLElementRender,
    IHTMLEventObj3,
    IHTMLFieldSetElement2,
    IHTMLFrameBase2,
    IHTMLFramesCollection2,
    IHTMLIPrintCollection,
    IHTMLImgElement2,
    IHTMLInputButtonElement,
    IHTMLInputElement2,
    IHTMLInputRangeElement,
    IHTMLInputTextElement,
    IHTMLInputTextElement2,
    IHTMLLinkElement5,
    IHTMLLocation,
    IHTMLMSMediaElement,
    IHTMLMetaElement2,
    IHTMLOpsProfile,
    IHTMLParaElement,
    IHTMLPerformanceNavigation,
    IHTMLProgressElement,
    IHTMLRuleStyle3,
    IHTMLRuleStyle5,
    IHTMLScriptElement3,
    IHTMLScriptElement4,
    IHTMLSelectionObject,
    IHTMLStyleFontFace2,
    IHTMLStyleSheet2,
    IHTMLStyleSheetPage2,
    IHTMLStyleSheetRulesCollection2,
    IHTMLTableCell3,
    IHTMLTextContainer,
    IHTMLUListElement,
    IHTMLUniqueName,
    IHTMLWindow3,
    IHTMLXDomainRequest,
    IHostDialogHelper,
    IMarkupPointer2,
    IMarkupPointer,
    IMarkupServices2,
    IMarkupServices,
    IMarkupTextFrags,
    ISVGAnimatedEnumeration,
    ISVGAnimatedPoints,
    ISVGElement,
    ISVGElementInstanceList,
    ISVGExternalResourcesRequired,
    ISVGPathSeg,
    ISVGPathSegCurvetoCubicRel,
    ISVGPathSegCurvetoCubicSmoothAbs,
    ISVGPathSegCurvetoQuadraticSmoothRel,
    ISVGRadialGradientElement,
    ISVGScriptElement,
    ISVGStyleElement,
    ISVGTextPathElement,
    ISVGTransformList,
    ISecureUrlHost,
    ITemplatePrinter2,
    ITemplatePrinter,
    IWebGeopositionError,
    IXMLGenericParse
)]
#[derive(Default)]
struct MsHtmlContractMock06 {
    invocations: AtomicUsize,
}

impl MsHtmlContractMock06_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl ICSSFilter_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetSite(&self, psink: windows_core::Ref<'_, ICSSFilterSite>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnAmbientPropertyChange(&self, dispid: i32) -> windows_core::Result<()>;);
}

impl ICanvasRenderingContext2D_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn canvas(&self) -> windows_core::Result<IHTMLCanvasElement>;);
    impl_com_contract_result_method!(fn restore(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn save(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rotate(&self, angle: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scale(&self, x: f32, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setTransform(&self, m11: f32, m12: f32, m21: f32, m22: f32, dx: f32, dy: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn transform(&self, m11: f32, m12: f32, m21: f32, m22: f32, dx: f32, dy: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn translate(&self, x: f32, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetglobalAlpha(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn globalAlpha(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetglobalCompositeOperation(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn globalCompositeOperation(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetfillStyle(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fillStyle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetstrokeStyle(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn strokeStyle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn createLinearGradient(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ICanvasGradient>;);
    impl_com_contract_result_method!(fn createRadialGradient(&self, x0: f32, y0: f32, r0: f32, x1: f32, y1: f32, r1: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ICanvasGradient>;);
    impl_com_contract_result_method!(fn createPattern(&self, image: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, repetition: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ICanvasPattern>;);
    impl_com_contract_result_method!(fn SetlineCap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lineCap(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlineJoin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lineJoin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlineWidth(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lineWidth(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetmiterLimit(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn miterLimit(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetshadowBlur(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn shadowBlur(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetshadowColor(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn shadowColor(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetshadowOffsetX(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn shadowOffsetX(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetshadowOffsetY(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn shadowOffsetY(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn clearRect(&self, x: f32, y: f32, w: f32, h: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fillRect(&self, x: f32, y: f32, w: f32, h: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn strokeRect(&self, x: f32, y: f32, w: f32, h: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn arc(&self, x: f32, y: f32, radius: f32, startangle: f32, endangle: f32, anticlockwise: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn arcTo(&self, x1: f32, y1: f32, x2: f32, y2: f32, radius: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn beginPath(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bezierCurveTo(&self, cp1x: f32, cp1y: f32, cp2x: f32, cp2y: f32, x: f32, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clip(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn closePath(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fill(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lineTo(&self, x: f32, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn moveTo(&self, x: f32, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn quadraticCurveTo(&self, cpx: f32, cpy: f32, x: f32, y: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn stroke(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn isPointInPath(&self, x: f32, y: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setfont(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn font(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextBaseline(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textBaseline(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fillText(&self, text: &windows_core::BSTR, x: f32, y: f32, maxwidth: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn measureText(&self, text: &windows_core::BSTR) -> windows_core::Result<ICanvasTextMetrics>;);
    impl_com_contract_result_method!(fn strokeText(&self, text: &windows_core::BSTR, x: f32, y: f32, maxwidth: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn drawImage(&self, psrc: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, a1: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, a2: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, a3: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, a4: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, a5: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, a6: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, a7: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, a8: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn createImageData(&self, a1: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, a2: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ICanvasImageData>;);
    impl_com_contract_result_method!(fn getImageData(&self, sx: f32, sy: f32, sw: f32, sh: f32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ICanvasImageData>;);
    impl_com_contract_result_method!(fn putImageData(&self, imagedata: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ICanvasImageData>, dx: f32, dy: f32, dirtyx: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, dirtyy: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, dirtywidth: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, dirtyheight: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IDispatch_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn GetTypeInfoCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetTypeInfo(&self, itinfo: u32, lcid: u32) -> windows_core::Result<ITypeInfo>;);
    impl_com_contract_result_method!(fn GetIDsOfNames(&self, riid: *const windows_core::GUID, rgsznames: *const windows_core::PCWSTR, cnames: u32, lcid: u32, rgdispid: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invoke(&self, dispidmember: i32, riid: *const windows_core::GUID, lcid: u32, wflags: win32_contract_bindings::Windows::Win32::System::Com::DISPATCH_FLAGS, pdispparams: *const win32_contract_bindings::Windows::Win32::System::Com::DISPPARAMS, pvarresult: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pexcepinfo: *mut win32_contract_bindings::Windows::Win32::System::Com::EXCEPINFO, puargerr: *mut u32) -> windows_core::Result<()>;);
}

impl IDOMCustomEvent_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn detail(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn initCustomEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, detail: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IDOMDocumentType_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn entities(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn notations(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn publicId(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn systemId(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn internalSubset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IDOMEvent_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn bubbles(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn cancelable(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn currentTarget(&self) -> windows_core::Result<IEventTarget>;);
    impl_com_contract_result_method!(fn defaultPrevented(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn eventPhase(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn target(&self) -> windows_core::Result<IEventTarget>;);
    impl_com_contract_result_method!(fn timeStamp(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn initEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn preventDefault(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn stopPropagation(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn stopImmediatePropagation(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn isTrusted(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetcancelBubble(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cancelBubble(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn srcElement(&self) -> windows_core::Result<IHTMLElement>;);
}

impl IDOMMSManipulationEvent_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn lastState(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn currentState(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn initMSManipulationEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, viewarg: windows_core::Ref<'_, IHTMLWindow2>, detailarg: i32, laststate: i32, currentstate: i32) -> windows_core::Result<()>;);
}

impl IDOMProgressEvent_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn lengthComputable(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn loaded(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn total(&self) -> windows_core::Result<u64>;);
    impl_com_contract_result_method!(fn initProgressEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, lengthcomputablearg: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, loadedarg: u64, totalarg: u64) -> windows_core::Result<()>;);
}

impl IDOMXmlSerializerFactory_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn create(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMXmlSerializer>;);
}

impl IDebugCallbackNotificationHandler_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn RequestedCallbackTypes(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn BeforeDispatchEvent(&self, pevent: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DispatchEventComplete(&self, pevent: windows_core::Ref<'_, windows_core::IUnknown>, propagationstatus: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeforeInvokeDomCallback(&self, pevent: windows_core::Ref<'_, windows_core::IUnknown>, pcallback: windows_core::Ref<'_, IScriptEventHandler>, estage: win32_contract_bindings::Windows::Win32::Web::MsHtml::DOM_EVENT_PHASE, propagationstatus: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvokeDomCallbackComplete(&self, pevent: windows_core::Ref<'_, windows_core::IUnknown>, pcallback: windows_core::Ref<'_, IScriptEventHandler>, estage: win32_contract_bindings::Windows::Win32::Web::MsHtml::DOM_EVENT_PHASE, propagationstatus: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn BeforeInvokeCallback(&self, ecallbacktype: win32_contract_bindings::Windows::Win32::Web::MsHtml::SCRIPT_TIMER_TYPE, callbackcookie: u32, pdisphandler: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, ullhandlercookie: u64, functionname: &windows_core::BSTR, line: u32, column: u32, cchlength: u32, pdebugdocumentcontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvokeCallbackComplete(&self, ecallbacktype: win32_contract_bindings::Windows::Win32::Web::MsHtml::SCRIPT_TIMER_TYPE, callbackcookie: u32, pdisphandler: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, ullhandlercookie: u64, functionname: &windows_core::BSTR, line: u32, column: u32, cchlength: u32, pdebugdocumentcontext: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IDiagnosticsScriptEngineSite_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn OnMessage(&self, pszdata: *const windows_core::PCWSTR, uldatacount: u32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnScriptError(&self, pscripterror: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Diagnostics::Debug::ActiveScript::IActiveScriptError>) -> windows_core::Result<()>;);
}

impl IElementBehaviorFactory_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn FindBehavior(&self, bstrbehavior: &windows_core::BSTR, bstrbehaviorurl: &windows_core::BSTR, psite: windows_core::Ref<'_, IElementBehaviorSite>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IElementBehavior>;);
}

impl IElementBehaviorLayout_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn GetSize(&self, dwflags: i32, sizecontent: &win32_contract_bindings::Windows::Win32::Foundation::SIZE, ppttranslateby: *mut win32_contract_bindings::Windows::Win32::Foundation::POINT, ppttopleft: *mut win32_contract_bindings::Windows::Win32::Foundation::POINT, psizeproposed: *mut win32_contract_bindings::Windows::Win32::Foundation::SIZE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLayoutInfo(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn GetPosition(&self, lflags: i32, ppttopleft: *mut win32_contract_bindings::Windows::Win32::Foundation::POINT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MapSize(&self, psizein: *const win32_contract_bindings::Windows::Win32::Foundation::SIZE) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::RECT>;);
}

impl IElementBehaviorRender_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Draw(&self, hdc: win32_contract_bindings::Windows::Win32::Graphics::Gdi::HDC, llayer: i32, prect: *const win32_contract_bindings::Windows::Win32::Foundation::RECT, preserved: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetRenderInfo(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn HitTestPoint(&self, ppoint: *const win32_contract_bindings::Windows::Win32::Foundation::POINT, preserved: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows_core::BOOL>;);
}

impl IElementNamespace_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn AddTag(&self, bstrtagname: &windows_core::BSTR, lflags: i32) -> windows_core::Result<()>;);
}

impl IElementSelector_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn querySelector(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn querySelectorAll(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLDOMChildrenCollection>;);
}

impl IFontNames_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Item(&self, pvarindex: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTCAttachBehavior2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn fireEvent(&self, evt: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IHTMLAnchorElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settarget(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn target(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setrel(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rel(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setrev(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rev(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Seturn(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn urn(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetMethods(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Methods(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethost(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn host(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethostname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hostname(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setpathname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pathname(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setport(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn port(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setprotocol(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn protocol(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setsearch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn search(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethash(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hash(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonblur(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onblur(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonfocus(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetaccessKey(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn accessKey(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn protocolLong(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn mimeType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn nameProp(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettabIndex(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tabIndex(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn focus(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn blur(&self) -> windows_core::Result<()>;);
}

impl IHTMLAppBehavior_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetapplicationName(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn applicationName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setversion(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn version(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Seticon(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn icon(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetsingleInstance(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn singleInstance(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetminimizeButton(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn minimizeButton(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmaximizeButton(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maximizeButton(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setborder(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn border(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetsysMenu(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn sysMenu(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcaption(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn caption(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwindowState(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn windowState(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetshowInTaskBar(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn showInTaskBar(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn commandLine(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLApplicationCache_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn status(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setonchecking(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onchecking(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonerror(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerror(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonnoupdate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onnoupdate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondownloading(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondownloading(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonprogress(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onprogress(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonupdateready(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onupdateready(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncached(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncached(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonobsolete(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onobsolete(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn update(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn swapCache(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn abort(&self) -> windows_core::Result<()>;);
}

impl IHTMLAreaElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setshape(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn shape(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcoords(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn coords(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settarget(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn target(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setalt(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn alt(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetnoHref(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn noHref(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Sethost(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn host(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethostname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hostname(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setpathname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pathname(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setport(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn port(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setprotocol(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn protocol(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setsearch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn search(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethash(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hash(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonblur(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onblur(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonfocus(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettabIndex(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tabIndex(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn focus(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn blur(&self) -> windows_core::Result<()>;);
}

impl IHTMLAreaElement2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setshape(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn shape(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcoords(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn coords(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLBlockElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setclear(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLBodyElement2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setonbeforeprint(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeprint(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonafterprint(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onafterprint(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLCSSStyleDeclaration4_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetwebkitAppearance(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitAppearance(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitUserSelect(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitUserSelect(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBoxAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBoxAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBoxOrdinalGroup(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBoxOrdinalGroup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwebkitBoxPack(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBoxPack(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBoxFlex(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBoxFlex(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwebkitBoxOrient(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBoxOrient(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBoxDirection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBoxDirection(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitTransform(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitTransform(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBackgroundSize(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackgroundSize(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBackfaceVisibility(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackfaceVisibility(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitAnimation(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitAnimation(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitTransition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitTransition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitAnimationName(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitAnimationName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitAnimationDuration(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitAnimationDuration(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitAnimationTimingFunction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitAnimationTimingFunction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitAnimationDelay(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitAnimationDelay(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitAnimationIterationCount(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitAnimationIterationCount(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitAnimationDirection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitAnimationDirection(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitAnimationPlayState(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitAnimationPlayState(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitTransitionProperty(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitTransitionProperty(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitTransitionDuration(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitTransitionDuration(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitTransitionTimingFunction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitTransitionTimingFunction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitTransitionDelay(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitTransitionDelay(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBackgroundAttachment(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackgroundAttachment(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBackgroundColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackgroundColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwebkitBackgroundClip(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackgroundClip(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBackgroundImage(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackgroundImage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBackgroundRepeat(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackgroundRepeat(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBackgroundOrigin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackgroundOrigin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBackgroundPosition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackgroundPosition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBackgroundPositionX(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackgroundPositionX(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwebkitBackgroundPositionY(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackgroundPositionY(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwebkitBackground(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBackground(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitTransformOrigin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitTransformOrigin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTextSizeAdjust(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTextSizeAdjust(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwebkitTextSizeAdjust(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitTextSizeAdjust(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetwebkitBorderImage(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBorderImage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBorderImageSource(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBorderImageSource(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBorderImageSlice(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBorderImageSlice(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBorderImageWidth(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBorderImageWidth(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBorderImageOutset(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBorderImageOutset(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBorderImageRepeat(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBorderImageRepeat(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitBoxSizing(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitBoxSizing(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetwebkitAnimationFillMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn webkitAnimationFillMode(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLChangePlayback_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn ExecChange(&self, pbrecord: *const u8, fforward: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IHTMLCurrentStyle4_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn msInterpolationMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn maxHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn minWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn maxWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLCurrentStyle5_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn captionSide(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn outline(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn outlineWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn outlineStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn outlineColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn boxSizing(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn borderSpacing(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn orphans(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn widows(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn pageBreakInside(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn emptyCells(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn msBlockProgression(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn quotes(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLDListElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setcompact(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn compact(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDOMChildrenCollection_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLDOMConstructorCollection_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Attr(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn BehaviorUrnsCollection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn BookmarkCollection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn CompatibleInfo(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn CompatibleInfoCollection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn ControlRangeCollection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn CSSCurrentStyleDeclaration(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn CSSRuleList(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn CSSRuleStyleDeclaration(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn CSSStyleDeclaration(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn CSSStyleRule(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn CSSStyleSheet(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn DataTransfer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn DOMImplementation(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Element(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Event(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn History(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTCElementBehaviorDefaults(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLAnchorElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLAreaElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLAreasCollection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLBaseElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLBaseFontElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLBGSoundElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLBlockElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLBodyElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLBRElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLButtonElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLCollection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLCommentElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLDDElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLDivElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLDListElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLDTElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLEmbedElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLFieldSetElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLFontElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLFormElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLFrameElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLFrameSetElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLGenericElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLHeadElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLHeadingElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLHRElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLHtmlElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLIFrameElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLImageElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLInputElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLIsIndexElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLLabelElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLLegendElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLLIElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLLinkElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLMapElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLMarqueeElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLMetaElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLModelessDialog(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLNamespaceInfo(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLNamespaceInfoCollection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLNextIdElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLNoShowElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLObjectElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLOListElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLOptionElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLParagraphElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLParamElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLPhraseElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLPluginsCollection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLPopup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLScriptElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLSelectElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLSpanElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLStyleElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLTableCaptionElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLTableCellElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLTableColElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLTableElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLTableRowElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLTableSectionElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLTextAreaElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLTextElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLTitleElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLUListElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn HTMLUnknownElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Image(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Location(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn NamedNodeMap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Navigator(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn NodeList(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Option(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Screen(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Selection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn StaticNodeList(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Storage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn StyleSheetList(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn StyleSheetPage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn StyleSheetPageList(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Text(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn TextRange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn TextRangeCollection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn TextRectangle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn TextRectangleList(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Window(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn XDomainRequest(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn XMLHttpRequest(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLDataTransfer_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn setData(&self, format: &windows_core::BSTR, data: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn getData(&self, format: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn clearData(&self, format: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetdropEffect(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dropEffect(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SeteffectAllowed(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn effectAllowed(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLDocument_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Script(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLDocument2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn all(&self) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn body(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn activeElement(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn images(&self) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn applets(&self) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn links(&self) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn forms(&self) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn anchors(&self) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn Settitle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn title(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn scripts(&self) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn SetdesignMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn designMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn selection(&self) -> windows_core::Result<IHTMLSelectionObject>;);
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn frames(&self) -> windows_core::Result<IHTMLFramesCollection2>;);
    impl_com_contract_result_method!(fn embeds(&self) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn plugins(&self) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn SetalinkColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn alinkColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetbgColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bgColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetfgColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fgColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetlinkColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn linkColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetvlinkColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vlinkColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn referrer(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn location(&self) -> windows_core::Result<IHTMLLocation>;);
    impl_com_contract_result_method!(fn lastModified(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetURL(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn URL(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdomain(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn domain(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcookie(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cookie(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setexpando(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn expando(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setcharset(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn charset(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetdefaultCharset(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defaultCharset(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn mimeType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fileSize(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fileCreatedDate(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fileModifiedDate(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fileUpdatedDate(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn security(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn protocol(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn nameProp(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn write(&self, psarray: *const win32_contract_bindings::Windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn writeln(&self, psarray: *const win32_contract_bindings::Windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn open(&self, url: &windows_core::BSTR, name: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, features: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, replace: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn queryCommandSupported(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandEnabled(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandState(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandIndeterm(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandText(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn queryCommandValue(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn execCommand(&self, cmdid: &windows_core::BSTR, showui: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, value: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn execCommandShowHelp(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn createElement(&self, etag: &windows_core::BSTR) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn Setonhelp(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onhelp(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonclick(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onclick(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondblclick(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondblclick(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonkeyup(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onkeyup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonkeydown(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onkeydown(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonkeypress(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onkeypress(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseup(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseup(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmousedown(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmousedown(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmousemove(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmousemove(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseout(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseover(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseover(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonreadystatechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreadystatechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonafterupdate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onafterupdate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonrowexit(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onrowexit(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonrowenter(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onrowenter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondragstart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondragstart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonselectstart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onselectstart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn elementFromPoint(&self, x: i32, y: i32) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn parentWindow(&self) -> windows_core::Result<IHTMLWindow2>;);
    impl_com_contract_result_method!(fn styleSheets(&self) -> windows_core::Result<IHTMLStyleSheetsCollection>;);
    impl_com_contract_result_method!(fn Setonbeforeupdate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeupdate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonerrorupdate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerrorupdate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn createStyleSheet(&self, bstrhref: &windows_core::BSTR, lindex: i32) -> windows_core::Result<IHTMLStyleSheet>;);
}

impl IHTMLEditDesigner_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn PreHandleEvent(&self, inevtdispid: i32, pieventobj: windows_core::Ref<'_, IHTMLEventObj>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PostHandleEvent(&self, inevtdispid: i32, pieventobj: windows_core::Ref<'_, IHTMLEventObj>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TranslateAccelerator(&self, inevtdispid: i32, pieventobj: windows_core::Ref<'_, IHTMLEventObj>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn PostEditorEventNotify(&self, inevtdispid: i32, pieventobj: windows_core::Ref<'_, IHTMLEventObj>) -> windows_core::Result<()>;);
}

impl IHTMLEditServices_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn AddDesigner(&self, pidesigner: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLEditDesigner>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveDesigner(&self, pidesigner: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLEditDesigner>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetSelectionServices(&self, picontainer: windows_core::Ref<'_, IMarkupContainer>) -> windows_core::Result<ISelectionServices>;);
    impl_com_contract_result_method!(fn MoveToSelectionAnchor(&self, pistartanchor: windows_core::Ref<'_, IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveToSelectionEnd(&self, piendanchor: windows_core::Ref<'_, IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SelectRange(&self, pstart: windows_core::Ref<'_, IMarkupPointer>, pend: windows_core::Ref<'_, IMarkupPointer>, etype: win32_contract_bindings::Windows::Win32::Web::MsHtml::SELECTION_TYPE) -> windows_core::Result<()>;);
}

impl IHTMLElement7_Impl for MsHtmlContractMock06_Impl {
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
    impl_com_contract_result_method!(fn Setonmslostpointercapture(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmslostpointercapture(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsgotpointercapture(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsgotpointercapture(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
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
    impl_com_contract_result_method!(fn msSetPointerCapture(&self, pointerid: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msReleasePointerCapture(&self, pointerid: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setonmstransitionstart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmstransitionstart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmstransitionend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmstransitionend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsanimationstart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsanimationstart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsanimationend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsanimationend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsanimationiteration(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsanimationiteration(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoninvalid(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oninvalid(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetxmsAcceleratorKey(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn xmsAcceleratorKey(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setspellcheck(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn spellcheck(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmsmanipulationstatechanged(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmsmanipulationstatechanged(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncuechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncuechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLElementRender_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn DrawToDC(&self, hdc: win32_contract_bindings::Windows::Win32::Graphics::Gdi::HDC) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetDocumentPrinter(&self, bstrprintername: &windows_core::BSTR, hdc: win32_contract_bindings::Windows::Win32::Graphics::Gdi::HDC) -> windows_core::Result<()>;);
}

impl IHTMLEventObj3_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn contentOverflow(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetshiftLeft(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn shiftLeft(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetaltLeft(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn altLeft(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetctrlLeft(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ctrlLeft(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn imeCompositionChange(&self) -> windows_core::Result<isize>;);
    impl_com_contract_result_method!(fn imeNotifyCommand(&self) -> windows_core::Result<isize>;);
    impl_com_contract_result_method!(fn imeNotifyData(&self) -> windows_core::Result<isize>;);
    impl_com_contract_result_method!(fn imeRequest(&self) -> windows_core::Result<isize>;);
    impl_com_contract_result_method!(fn imeRequestData(&self) -> windows_core::Result<isize>;);
    impl_com_contract_result_method!(fn keyboardLayout(&self) -> windows_core::Result<isize>;);
    impl_com_contract_result_method!(fn behaviorCookie(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn behaviorPart(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn nextPage(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLFieldSetElement2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<IHTMLFormElement>;);
}

impl IHTMLFrameBase2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn contentWindow(&self) -> windows_core::Result<IHTMLWindow2>;);
    impl_com_contract_result_method!(fn Setonload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonreadystatechange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreadystatechange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetallowTransparency(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn allowTransparency(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLFramesCollection2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn item(&self, pvarindex: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
}

impl IHTMLIPrintCollection_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<windows_core::IUnknown>;);
}

impl IHTMLImgElement2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetlongDesc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn longDesc(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLInputButtonElement_Impl for MsHtmlContractMock06_Impl {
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

impl IHTMLInputElement2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setaccept(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn accept(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetuseMap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn useMap(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLInputRangeElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setdisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn disabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setalt(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn alt(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setmin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn min(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setmax(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn max(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setstep(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn step(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetvalueAsNumber(&self, v: f64) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn valueAsNumber(&self) -> windows_core::Result<f64>;);
    impl_com_contract_result_method!(fn stepUp(&self, n: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn stepDown(&self, n: i32) -> windows_core::Result<()>;);
}

impl IHTMLInputTextElement_Impl for MsHtmlContractMock06_Impl {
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
    impl_com_contract_result_method!(fn Setsize(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn size(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetmaxLength(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maxLength(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn select(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setonchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonselect(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onselect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetreadOnly(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn readOnly(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn createTextRange(&self) -> windows_core::Result<IHTMLTxtRange>;);
}

impl IHTMLInputTextElement2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetselectionStart(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectionStart(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetselectionEnd(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectionEnd(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn setSelectionRange(&self, start: i32, end: i32) -> windows_core::Result<()>;);
}

impl IHTMLLinkElement5_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn sheet(&self) -> windows_core::Result<IHTMLStyleSheet>;);
}

impl IHTMLLocation_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setprotocol(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn protocol(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethost(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn host(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethostname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hostname(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setport(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn port(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setpathname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pathname(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setsearch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn search(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Sethash(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hash(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn reload(&self, flag: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn replace(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn assign(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLMSMediaElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetmsPlayToDisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msPlayToDisabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetmsPlayToPrimary(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msPlayToPrimary(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLMetaElement2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setscheme(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scheme(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLOpsProfile_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn addRequest(&self, name: &windows_core::BSTR, reserved: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn clearRequest(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn doRequest(&self, usage: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, fname: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, domain: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, path: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, expire: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, reserved: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getAttribute(&self, name: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn setAttribute(&self, name: &windows_core::BSTR, value: &windows_core::BSTR, prefs: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn commitChanges(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn addReadRequest(&self, name: &windows_core::BSTR, reserved: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn doReadRequest(&self, usage: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, fname: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, domain: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, path: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, expire: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, reserved: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn doWriteRequest(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLParaElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLPerformanceNavigation_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn redirectCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn toJSON(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLProgressElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setvalue(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setmax(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn max(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn position(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFormElement>;);
}

impl IHTMLRuleStyle3_Impl for MsHtmlContractMock06_Impl {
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

impl IHTMLRuleStyle5_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetmsInterpolationMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msInterpolationMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmaxHeight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maxHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetminWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn minWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmaxWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn maxWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLScriptElement3_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLScriptElement4_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn usedCharset(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLSelectionObject_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn createRange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn empty(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLStyleFontFace2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn style(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLRuleStyle>;);
}

impl IHTMLStyleSheet2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn pages(&self) -> windows_core::Result<IHTMLStyleSheetPagesCollection>;);
    impl_com_contract_result_method!(fn addPageRule(&self, bstrselector: &windows_core::BSTR, bstrstyle: &windows_core::BSTR, lindex: i32) -> windows_core::Result<i32>;);
}

impl IHTMLStyleSheetPage2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetselectorText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectorText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn style(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLRuleStyle>;);
}

impl IHTMLStyleSheetRulesCollection2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLCSSRule>;);
}

impl IHTMLTableCell3_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ch(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetchOff(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn chOff(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLTextContainer_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn createControlRange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn scrollHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn scrollWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetscrollTop(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetscrollLeft(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollLeft(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setonscroll(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onscroll(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLUListElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setcompact(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn compact(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLUniqueName_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn uniqueNumber(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn uniqueID(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLWindow3_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn screenLeft(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn screenTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn attachEvent(&self, event: &windows_core::BSTR, pdisp: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn detachEvent(&self, event: &windows_core::BSTR, pdisp: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setTimeout(&self, expression: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, msec: i32, language: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn setInterval(&self, expression: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, msec: i32, language: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn print(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setonbeforeprint(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeprint(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonafterprint(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onafterprint(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn clipboardData(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDataTransfer>;);
    impl_com_contract_result_method!(fn showModelessDialog(&self, url: &windows_core::BSTR, varargin: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, options: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLWindow2>;);
}

impl IHTMLXDomainRequest_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn responseText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settimeout(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn timeout(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn contentType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonprogress(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onprogress(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonerror(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerror(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setontimeout(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ontimeout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn abort(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn open(&self, bstrmethod: &windows_core::BSTR, bstrurl: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn send(&self, varbody: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IHostDialogHelper_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn ShowHTMLDialog(&self, hwndparent: win32_contract_bindings::Windows::Win32::Foundation::HWND, pmk: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IMoniker>, pvarargin: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pchoptions: &windows_core::PCWSTR, pvarargout: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, punkhost: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()>;);
}

impl IMarkupPointer2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn IsAtWordBreak(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetMarkupPosition(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn MoveToMarkupPosition(&self, pcontainer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupContainer>, lmp: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveUnitBounded(&self, muaction: win32_contract_bindings::Windows::Win32::Web::MsHtml::MOVEUNIT_ACTION, piboundary: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsInsideURL(&self, pright: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn MoveToContent(&self, pielement: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>, fatstart: windows_core::BOOL) -> windows_core::Result<()>;);
}

impl IMarkupPointer_Impl for MsHtmlContractMock06_Impl {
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

impl IMarkupServices2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn ParseGlobalEx(&self, hglobalhtml: win32_contract_bindings::Windows::Win32::Foundation::HGLOBAL, dwflags: u32, pcontext: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupContainer>, ppcontainerresult: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupContainer>, ppointerstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointerfinish: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ValidateElements(&self, ppointerstart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointerfinish: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointertarget: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppointerstatus: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, ppelemfailbottom: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>, ppelemfailtop: windows_core::OutRef<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SaveSegmentsToClipboard(&self, psegmentlist: windows_core::Ref<'_, ISegmentList>, dwflags: u32) -> windows_core::Result<()>;);
}

impl IMarkupServices_Impl for MsHtmlContractMock06_Impl {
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

impl IMarkupTextFrags_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn GetTextFragCount(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn GetTextFrag(&self, ifrag: i32, pbstrfrag: *mut windows_core::BSTR, ppointerfrag: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RemoveTextFrag(&self, ifrag: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InsertTextFrag(&self, ifrag: i32, bstrinsert: &windows_core::BSTR, ppointerinsert: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn FindTextFragFromMarkupPointer(&self, ppointerfind: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, pifrag: *mut i32, pffragfound: *mut windows_core::BOOL) -> windows_core::Result<()>;);
}

impl ISVGAnimatedEnumeration_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetbaseVal(&self, v: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn SetanimVal(&self, v: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<u16>;);
}

impl ISVGAnimatedPoints_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn putref_points(&self, v: windows_core::Ref<'_, ISVGPointList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn points(&self) -> windows_core::Result<ISVGPointList>;);
    impl_com_contract_result_method!(fn putref_animatedPoints(&self, v: windows_core::Ref<'_, ISVGPointList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animatedPoints(&self) -> windows_core::Result<ISVGPointList>;);
}

impl ISVGElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setxmlbase(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn xmlbase(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn putref_ownerSVGElement(&self, v: windows_core::Ref<'_, ISVGSVGElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ownerSVGElement(&self) -> windows_core::Result<ISVGSVGElement>;);
    impl_com_contract_result_method!(fn putref_viewportElement(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn viewportElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElement>;);
    impl_com_contract_result_method!(fn putref_focusable(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn focusable(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
}

impl ISVGElementInstanceList_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElementInstance>;);
}

impl ISVGExternalResourcesRequired_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn externalResourcesRequired(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedBoolean>;);
}

impl ISVGPathSeg_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetpathSegType(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pathSegType(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn pathSegTypeAsLetter(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl ISVGPathSegCurvetoCubicRel_Impl for MsHtmlContractMock06_Impl {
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

impl ISVGPathSegCurvetoCubicSmoothAbs_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setx2(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x2(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety2(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y2(&self) -> windows_core::Result<f32>;);
}

impl ISVGPathSegCurvetoQuadraticSmoothRel_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
}

impl ISVGRadialGradientElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn putref_cx(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cx(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_cy(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cy(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_r(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_fx(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fx(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_fy(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fy(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
}

impl ISVGScriptElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl ISVGStyleElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setmedia(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn media(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl ISVGTextPathElement_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn putref_startOffset(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn startOffset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_method(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn method(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
    impl_com_contract_result_method!(fn putref_spacing(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn spacing(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedEnumeration>;);
}

impl ISVGTransformList_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetnumberOfItems(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn numberOfItems(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn initialize(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>;);
    impl_com_contract_result_method!(fn getItem(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>;);
    impl_com_contract_result_method!(fn insertItemBefore(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>;);
    impl_com_contract_result_method!(fn replaceItem(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>;);
    impl_com_contract_result_method!(fn removeItem(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>;);
    impl_com_contract_result_method!(fn appendItem(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>;);
    impl_com_contract_result_method!(fn createSVGTransformFromMatrix(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>;);
    impl_com_contract_result_method!(fn consolidate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGTransform>;);
}

impl ISecureUrlHost_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn ValidateSecureUrl(&self, pfallow: *mut windows_core::BOOL, pchurlinquestion: &windows_core::PCWSTR, dwflags: u32) -> windows_core::Result<()>;);
}

impl ITemplatePrinter2_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetselectionEnabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectionEnabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetframeActiveEnabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frameActiveEnabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setorientation(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn orientation(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetusePrinterCopyCollate(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn usePrinterCopyCollate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn deviceSupports(&self, bstrproperty: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl ITemplatePrinter_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn startDoc(&self, bstrtitle: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn stopDoc(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn printBlankPage(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn printPage(&self, pelemdisp: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ensurePrintDialogDefaults(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn showPrintDialog(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn showPageSetupDialog(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn printNonNative(&self, pmarkup: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn printNonNativeFrames(&self, pmarkup: windows_core::Ref<'_, windows_core::IUnknown>, factiveframe: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetframesetDocument(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn framesetDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetframeActive(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frameActive(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetframeAsShown(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frameAsShown(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setselection(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetselectedPages(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectedPages(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetcurrentPage(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn currentPage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetcurrentPageAvail(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn currentPageAvail(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setcollate(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn collate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn duplex(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setcopies(&self, v: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn copies(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn SetpageFrom(&self, v: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pageFrom(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn SetpageTo(&self, v: u16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pageTo(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn SettableOfLinks(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tableOfLinks(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetallLinkedDocuments(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn allLinkedDocuments(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setheader(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn header(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setfooter(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn footer(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmarginLeft(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marginLeft(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetmarginRight(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marginRight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetmarginTop(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marginTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetmarginBottom(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn marginBottom(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn pageWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn pageHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn unprintableLeft(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn unprintableTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn unprintableRight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn unprintableBottom(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn updatePageStatus(&self, p: *const i32) -> windows_core::Result<()>;);
}

impl IWebGeopositionError_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn code(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn message(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IXMLGenericParse_Impl for MsHtmlContractMock06_Impl {
    impl_com_contract_result_method!(fn SetGenericParse(&self, fdogeneric: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
}

#[test]
fn mshtml_com_contract_vtables_dispatch_all_methods_06() {
    let object = ComObject::new(MsHtmlContractMock06::default());
    unsafe {
        {
            let interface = object.as_interface::<ICSSFilter>();
            let _ = (interface.vtable().SetSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnAmbientPropertyChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICanvasRenderingContext2D>();
            let _ = (interface.vtable().canvas)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().restore)(interface.as_raw());
            let _ = (interface.vtable().save)(interface.as_raw());
            let _ = (interface.vtable().rotate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scale)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setTransform)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().transform)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().translate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetglobalAlpha)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().globalAlpha)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetglobalCompositeOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().globalCompositeOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfillStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fillStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetstrokeStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().strokeStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createLinearGradient)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createRadialGradient)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createPattern)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetlineCap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lineCap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlineJoin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lineJoin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlineWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lineWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmiterLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().miterLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetshadowBlur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shadowBlur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetshadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetshadowOffsetX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shadowOffsetX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetshadowOffsetY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shadowOffsetY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clearRect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().fillRect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().strokeRect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().arc)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().arcTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().beginPath)(interface.as_raw());
            let _ = (interface.vtable().bezierCurveTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().clip)(interface.as_raw());
            let _ = (interface.vtable().closePath)(interface.as_raw());
            let _ = (interface.vtable().fill)(interface.as_raw());
            let _ = (interface.vtable().lineTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().moveTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().quadraticCurveTo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().rect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().stroke)(interface.as_raw());
            let _ = (interface.vtable().isPointInPath)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Setfont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().font)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fillText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().measureText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().strokeText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().drawImage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createImageData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getImageData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().putImageData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMCustomEvent>();
            let _ = (interface.vtable().detail)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initCustomEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMDocumentType>();
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().entities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().notations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().publicId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().systemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().internalSubset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMEvent>();
            let _ = (interface.vtable().bubbles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cancelable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultPrevented)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().eventPhase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().target)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().timeStamp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().preventDefault)(interface.as_raw());
            let _ = (interface.vtable().stopPropagation)(interface.as_raw());
            let _ = (interface.vtable().stopImmediatePropagation)(interface.as_raw());
            let _ = (interface.vtable().isTrusted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcancelBubble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cancelBubble)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().srcElement)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMMSManipulationEvent>();
            let _ = (interface.vtable().lastState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initMSManipulationEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMProgressEvent>();
            let _ = (interface.vtable().lengthComputable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().loaded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().total)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initProgressEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMXmlSerializerFactory>();
            let _ = (interface.vtable().create)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDebugCallbackNotificationHandler>();
            let _ = (interface.vtable().RequestedCallbackTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeforeDispatchEvent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DispatchEventComplete)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BeforeInvokeDomCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeDomCallbackComplete)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeforeInvokeCallback)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeCallbackComplete)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDiagnosticsScriptEngineSite>();
            let _ = (interface.vtable().OnMessage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnScriptError)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorFactory>();
            let _ = (interface.vtable().FindBehavior)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorLayout>();
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLayoutInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MapSize)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorRender>();
            let _ = (interface.vtable().Draw)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRenderInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HitTestPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementNamespace>();
            let _ = (interface.vtable().AddTag)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementSelector>();
            let _ = (interface.vtable().querySelector)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().querySelectorAll)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IFontNames>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTCAttachBehavior2>();
            let _ = (interface.vtable().fireEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAnchorElement>();
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().target)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setrel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setrev)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rev)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Seturn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().urn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMethods)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Methods)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().host)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethostname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hostname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setpathname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pathname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().port)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setprotocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsearch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().search)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethash)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hash)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonblur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onblur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetaccessKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accessKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().protocolLong)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nameProp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettabIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tabIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().focus)(interface.as_raw());
            let _ = (interface.vtable().blur)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTMLAppBehavior>();
            let _ = (interface.vtable().SetapplicationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().applicationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setversion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Seticon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().icon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetsingleInstance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().singleInstance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetminimizeButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().minimizeButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmaximizeButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maximizeButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setborder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().border)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetsysMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().sysMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcaption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().caption)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwindowState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().windowState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetshowInTaskBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().showInTaskBar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().commandLine)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLApplicationCache>();
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonchecking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onchecking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonnoupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onnoupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondownloading)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondownloading)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonprogress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onprogress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonupdateready)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onupdateready)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncached)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncached)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonobsolete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onobsolete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().update)(interface.as_raw());
            let _ = (interface.vtable().swapCache)(interface.as_raw());
            let _ = (interface.vtable().abort)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTMLAreaElement>();
            let _ = (interface.vtable().Setshape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcoords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().coords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().target)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setalt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().alt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnoHref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().noHref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().host)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethostname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hostname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setpathname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pathname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().port)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setprotocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsearch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().search)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethash)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hash)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonblur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onblur)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettabIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tabIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().focus)(interface.as_raw());
            let _ = (interface.vtable().blur)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTMLAreaElement2>();
            let _ = (interface.vtable().Setshape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcoords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().coords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBlockElement>();
            let _ = (interface.vtable().Setclear)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clear)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBodyElement2>();
            let _ = (interface.vtable().Setonbeforeprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonafterprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onafterprint)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCSSStyleDeclaration4>();
            let _ = (interface.vtable().SetwebkitAppearance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitAppearance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitUserSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitUserSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBoxAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBoxAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBoxOrdinalGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBoxOrdinalGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBoxPack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBoxPack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBoxFlex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBoxFlex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBoxOrient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBoxOrient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBoxDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBoxDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackgroundSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackgroundSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackfaceVisibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackfaceVisibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitAnimation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitAnimation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitTransition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitTransition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitAnimationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitAnimationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitAnimationDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitAnimationDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitAnimationTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitAnimationTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitAnimationDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitAnimationDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitAnimationIterationCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitAnimationIterationCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitAnimationDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitAnimationDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitAnimationPlayState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitAnimationPlayState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitTransitionProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitTransitionProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitTransitionDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitTransitionDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitTransitionTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitTransitionTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitTransitionDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitTransitionDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackgroundAttachment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackgroundAttachment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackgroundClip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackgroundClip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackgroundImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackgroundImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackgroundRepeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackgroundRepeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackgroundOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackgroundOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackgroundPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackgroundPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackgroundPositionX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackgroundPositionX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackgroundPositionY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackgroundPositionY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBackground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBackground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitTransformOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitTransformOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTextSizeAdjust)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTextSizeAdjust)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitTextSizeAdjust)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitTextSizeAdjust)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBorderImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBorderImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBorderImageSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBorderImageSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBorderImageSlice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBorderImageSlice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBorderImageWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBorderImageWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBorderImageOutset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBorderImageOutset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBorderImageRepeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBorderImageRepeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitBoxSizing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitBoxSizing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetwebkitAnimationFillMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().webkitAnimationFillMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLChangePlayback>();
            let _ = (interface.vtable().ExecChange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCurrentStyle4>();
            let _ = (interface.vtable().msInterpolationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().minWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxWidth)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCurrentStyle5>();
            let _ = (interface.vtable().captionSide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outlineWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outlineStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().outlineColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().boxSizing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().orphans)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().widows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageBreakInside)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().emptyCells)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msBlockProgression)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().quotes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDListElement>();
            let _ = (interface.vtable().Setcompact)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().compact)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMChildrenCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMConstructorCollection>();
            let _ = (interface.vtable().Attr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BehaviorUrnsCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BookmarkCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompatibleInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompatibleInfoCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ControlRangeCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSSCurrentStyleDeclaration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSSRuleList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSSRuleStyleDeclaration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSSStyleDeclaration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSSStyleRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSSStyleSheet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataTransfer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DOMImplementation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Element)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().History)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTCElementBehaviorDefaults)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLAnchorElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLAreaElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLAreasCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLBaseElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLBaseFontElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLBGSoundElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLBlockElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLBodyElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLBRElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLButtonElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLCommentElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLDDElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLDivElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLDListElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLDTElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLEmbedElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLFieldSetElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLFontElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLFormElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLFrameElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLFrameSetElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLGenericElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLHeadElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLHeadingElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLHRElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLHtmlElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLIFrameElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLImageElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLInputElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLIsIndexElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLLabelElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLLegendElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLLIElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLLinkElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLMapElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLMarqueeElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLMetaElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLModelessDialog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLNamespaceInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLNamespaceInfoCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLNextIdElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLNoShowElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLObjectElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLOListElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLOptionElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLParagraphElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLParamElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLPhraseElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLPluginsCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLPopup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLScriptElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLSelectElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLSpanElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLStyleElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLTableCaptionElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLTableCellElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLTableColElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLTableElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLTableRowElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLTableSectionElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLTextAreaElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLTextElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLTitleElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLUListElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HTMLUnknownElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Image)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Location)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NamedNodeMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Navigator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NodeList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Option)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Screen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Selection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StaticNodeList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Storage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StyleSheetList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StyleSheetPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StyleSheetPageList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TextRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TextRangeCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TextRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TextRectangleList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Window)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().XDomainRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().XMLHttpRequest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDataTransfer>();
            let _ = (interface.vtable().setData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().clearData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetdropEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dropEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeteffectAllowed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().effectAllowed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDocument>();
            let _ = (interface.vtable().Script)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDocument2>();
            let _ = (interface.vtable().all)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().body)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().activeElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().images)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().applets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().links)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().forms)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().anchors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scripts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdesignMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().designMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().embeds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().plugins)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetalinkColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().alinkColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlinkColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().linkColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvlinkColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vlinkColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().referrer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().location)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lastModified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().URL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().domain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setexpando)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().expando)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().charset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultCharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultCharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileCreatedDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileModifiedDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileUpdatedDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().security)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nameProp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().write)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().writeln)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().open)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().close)(interface.as_raw());
            let _ = (interface.vtable().clear)(interface.as_raw());
            let _ = (interface.vtable().queryCommandSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandEnabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandIndeterm)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().execCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().execCommandShowHelp)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setonhelp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onhelp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondblclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondblclick)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonkeyup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onkeyup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonkeydown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onkeydown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonkeypress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onkeypress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmousedown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmousedown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmousemove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmousemove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseover)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonafterupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onafterupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonrowexit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onrowexit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonrowenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onrowenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondragstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondragstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonselectstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onselectstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().elementFromPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().parentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().styleSheets)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforeupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerrorupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerrorupdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createStyleSheet)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEditDesigner>();
            let _ = (interface.vtable().PreHandleEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PostHandleEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PostEditorEventNotify)(interface.as_raw(), Default::default(), Default::default());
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
            let interface = object.as_interface::<IHTMLElement7>();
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
            let _ = (interface.vtable().Setonmslostpointercapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmslostpointercapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsgotpointercapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsgotpointercapture)(interface.as_raw(), Default::default());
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
            let _ = (interface.vtable().msSetPointerCapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msReleasePointerCapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmstransitionstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmstransitionstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmstransitionend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmstransitionend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsanimationstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsanimationstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsanimationend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsanimationend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsanimationiteration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsanimationiteration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoninvalid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oninvalid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetxmsAcceleratorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().xmsAcceleratorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setspellcheck)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().spellcheck)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmsmanipulationstatechanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmsmanipulationstatechanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncuechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncuechange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElementRender>();
            let _ = (interface.vtable().DrawToDC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDocumentPrinter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEventObj3>();
            let _ = (interface.vtable().contentOverflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetshiftLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shiftLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetaltLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().altLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetctrlLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ctrlLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().imeCompositionChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().imeNotifyCommand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().imeNotifyData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().imeRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().imeRequestData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().keyboardLayout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().behaviorCookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().behaviorPart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextPage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFieldSetElement2>();
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFrameBase2>();
            let _ = (interface.vtable().contentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetallowTransparency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().allowTransparency)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFramesCollection2>();
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLIPrintCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLImgElement2>();
            let _ = (interface.vtable().SetlongDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().longDesc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLInputButtonElement>();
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
            let interface = object.as_interface::<IHTMLInputElement2>();
            let _ = (interface.vtable().Setaccept)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accept)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetuseMap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().useMap)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLInputRangeElement>();
            let _ = (interface.vtable().Setdisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setalt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().alt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().min)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().max)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstep)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().step)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvalueAsNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().valueAsNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().stepUp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().stepDown)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLInputTextElement>();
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
            let _ = (interface.vtable().Setsize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().select)(interface.as_raw());
            let _ = (interface.vtable().Setonchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetreadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createTextRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLInputTextElement2>();
            let _ = (interface.vtable().SetselectionStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectionStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetselectionEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectionEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setSelectionRange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLLinkElement5>();
            let _ = (interface.vtable().sheet)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLLocation>();
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setprotocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().protocol)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().host)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethostname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hostname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().port)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setpathname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pathname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsearch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().search)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethash)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hash)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().reload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().replace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().assign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMSMediaElement>();
            let _ = (interface.vtable().SetmsPlayToDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msPlayToDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsPlayToPrimary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msPlayToPrimary)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMetaElement2>();
            let _ = (interface.vtable().Setscheme)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scheme)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLOpsProfile>();
            let _ = (interface.vtable().addRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().clearRequest)(interface.as_raw());
            let _ = (interface.vtable().doRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().commitChanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addReadRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().doReadRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().doWriteRequest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLParaElement>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPerformanceNavigation>();
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().redirectCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toJSON)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLProgressElement>();
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().max)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().position)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLRuleStyle3>();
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
            let interface = object.as_interface::<IHTMLRuleStyle5>();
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
            let interface = object.as_interface::<IHTMLScriptElement3>();
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLScriptElement4>();
            let _ = (interface.vtable().usedCharset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSelectionObject>();
            let _ = (interface.vtable().createRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().empty)(interface.as_raw());
            let _ = (interface.vtable().clear)(interface.as_raw());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleFontFace2>();
            let _ = (interface.vtable().style)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheet2>();
            let _ = (interface.vtable().pages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addPageRule)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetPage2>();
            let _ = (interface.vtable().SetselectorText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectorText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().style)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetRulesCollection2>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableCell3>();
            let _ = (interface.vtable().Setch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetchOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().chOff)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTextContainer>();
            let _ = (interface.vtable().createControlRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonscroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onscroll)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLUListElement>();
            let _ = (interface.vtable().Setcompact)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().compact)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLUniqueName>();
            let _ = (interface.vtable().uniqueNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().uniqueID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLWindow3>();
            let _ = (interface.vtable().screenLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().screenTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attachEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().detachEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setTimeout)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().setInterval)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().print)(interface.as_raw());
            let _ = (interface.vtable().Setonbeforeprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonafterprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onafterprint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipboardData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().showModelessDialog)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLXDomainRequest>();
            let _ = (interface.vtable().responseText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().timeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonprogress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onprogress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setontimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ontimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().abort)(interface.as_raw());
            let _ = (interface.vtable().open)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().send)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHostDialogHelper>();
            let _ = (interface.vtable().ShowHTMLDialog)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMarkupPointer2>();
            let _ = (interface.vtable().IsAtWordBreak)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMarkupPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveToMarkupPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveUnitBounded)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsInsideURL)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveToContent)(interface.as_raw(), Default::default(), Default::default());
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
            let interface = object.as_interface::<IMarkupServices2>();
            let _ = (interface.vtable().ParseGlobalEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ValidateElements)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SaveSegmentsToClipboard)(interface.as_raw(), Default::default(), Default::default());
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
            let interface = object.as_interface::<IMarkupTextFrags>();
            let _ = (interface.vtable().GetTextFragCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTextFrag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTextFrag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InsertTextFrag)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindTextFragFromMarkupPointer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedEnumeration>();
            let _ = (interface.vtable().SetbaseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedPoints>();
            let _ = (interface.vtable().putref_points)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().points)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animatedPoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animatedPoints)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGElement>();
            let _ = (interface.vtable().Setxmlbase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().xmlbase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ownerSVGElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ownerSVGElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_viewportElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().viewportElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_focusable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().focusable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGElementInstanceList>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGExternalResourcesRequired>();
            let _ = (interface.vtable().externalResourcesRequired)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSeg>();
            let _ = (interface.vtable().SetpathSegType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pathSegType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pathSegTypeAsLetter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegCurvetoCubicRel>();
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
            let interface = object.as_interface::<ISVGPathSegCurvetoCubicSmoothAbs>();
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
            let interface = object.as_interface::<ISVGPathSegCurvetoQuadraticSmoothRel>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGRadialGradientElement>();
            let _ = (interface.vtable().putref_cx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_cy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_r)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_fx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_fy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGScriptElement>();
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGStyleElement>();
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().media)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGTextPathElement>();
            let _ = (interface.vtable().putref_startOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().startOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_method)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().method)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_spacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().spacing)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGTransformList>();
            let _ = (interface.vtable().SetnumberOfItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().numberOfItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clear)(interface.as_raw());
            let _ = (interface.vtable().initialize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().insertItemBefore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().appendItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGTransformFromMatrix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().consolidate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISecureUrlHost>();
            let _ = (interface.vtable().ValidateSecureUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITemplatePrinter2>();
            let _ = (interface.vtable().SetselectionEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectionEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetframeActiveEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frameActiveEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setorientation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().orientation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetusePrinterCopyCollate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().usePrinterCopyCollate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deviceSupports)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITemplatePrinter>();
            let _ = (interface.vtable().startDoc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().stopDoc)(interface.as_raw());
            let _ = (interface.vtable().printBlankPage)(interface.as_raw());
            let _ = (interface.vtable().printPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ensurePrintDialogDefaults)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().showPrintDialog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().showPageSetupDialog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().printNonNative)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().printNonNativeFrames)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetframesetDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().framesetDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetframeActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frameActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetframeAsShown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frameAsShown)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setselection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetselectedPages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectedPages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcurrentPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcurrentPageAvail)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentPageAvail)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcollate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().collate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().duplex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcopies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().copies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpageFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpageTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettableOfLinks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tableOfLinks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetallLinkedDocuments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().allLinkedDocuments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheader)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().header)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setfooter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().footer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarginLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarginRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarginTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmarginBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unprintableLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unprintableTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unprintableRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unprintableBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().updatePageStatus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IWebGeopositionError>();
            let _ = (interface.vtable().code)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().message)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLGenericParse>();
            let _ = (interface.vtable().SetGenericParse)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1105,
        "every cataloged Windows.Win32.Web.MsHtml COM method and required base vtable slot was dispatched"
    );
}
