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
    IBlockFormats,
    IDispatch,
    ICanvasPixelArrayData,
    IClientCaps,
    IDOMCompositionEvent,
    IDOMFocusEvent,
    IDOMParser,
    IDOMUIEvent,
    IDocumentEvent,
    IDocumentTraversal,
    IElementBehaviorSiteCategory,
    IElementBehaviorSiteOM,
    IElementNamespaceFactoryCallback,
    IElementSegment,
    ISegment,
    IElementTraversal,
    IHTCDefaultDispatch,
    IHTMLAppBehavior3,
    IHTMLAreasCollection3,
    IHTMLAttributeCollection,
    IHTMLBodyElement3,
    IHTMLButtonElement2,
    IHTMLCanvasElement,
    IHTMLCommentElement,
    IHTMLCurrentStyle,
    IHTMLDOMAttribute2,
    IHTMLDOMChildrenCollection2,
    IHTMLDOMConstructor,
    IHTMLDOMTextNode3,
    IHTMLDialog2,
    IHTMLDocument4,
    IHTMLDocumentCompatibleInfo,
    IHTMLElement3,
    IHTMLElement4,
    IHTMLElement5,
    IHTMLElementCollection2,
    IHTMLElementDefaults,
    IHTMLEventObj2,
    IHTMLFiltersCollection,
    IHTMLFormElement,
    IHTMLFormElement4,
    IHTMLFrameElement2,
    IHTMLFrameSetElement3,
    IHTMLHeadElement2,
    IHTMLIFrameElement,
    IHTMLIsIndexElement2,
    IHTMLLabelElement,
    IHTMLLinkElement,
    IHTMLLinkElement2,
    IHTMLMediaElement,
    IHTMLNamespaceCollection,
    IHTMLObjectElement5,
    IHTMLOptionElementFactory,
    IHTMLOptionsHolder,
    IHTMLPaintSite,
    IHTMLPainter,
    IHTMLParamElement,
    IHTMLRect2,
    IHTMLRenderStyle,
    IHTMLRuleStyle4,
    IHTMLScreen,
    IHTMLScriptElement,
    IHTMLSelectElement5,
    IHTMLStyle,
    IHTMLStyle6,
    IHTMLStyleEnabled,
    IHTMLStyleSheet4,
    IHTMLStyleSheetRule,
    IHTMLStyleSheetRule2,
    IHTMLStyleSheetRulesAppliedCollection,
    IHTMLTableRow3,
    IHTMLTableSection4,
    IHTMLTextRangeMetrics2,
    IHTMLTimeRanges,
    IHTMLVideoElement,
    IHTMLWindow5,
    IHTMLWindow6,
    IHTMLXDomainRequestFactory,
    INavigatorDoNotTrack,
    IOmHistory,
    ISVGAnimatedLengthList,
    ISVGAnimatedString,
    ISVGAnimatedTransformList,
    ISVGCircleElement,
    ISVGImageElement,
    ISVGPathSegArcRel,
    ISVGPathSegCurvetoQuadraticRel,
    ISVGPathSegLinetoHorizontalRel,
    ISVGPathSegList,
    ISVGPathSegMovetoAbs,
    ISVGURIReference,
    ISVGUseElement,
    IScriptEventHandler,
    ITrackingProtection,
    IViewObjectPresentNotify,
    IViewObjectPresentSite
)]
#[derive(Default)]
struct MsHtmlContractMock03 {
    invocations: AtomicUsize,
}

impl MsHtmlContractMock03_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IBlockFormats_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn Count(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Item(&self, pvarindex: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDispatch_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn GetTypeInfoCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetTypeInfo(&self, itinfo: u32, lcid: u32) -> windows_core::Result<ITypeInfo>;);
    impl_com_contract_result_method!(fn GetIDsOfNames(&self, riid: *const windows_core::GUID, rgsznames: *const windows_core::PCWSTR, cnames: u32, lcid: u32, rgdispid: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invoke(&self, dispidmember: i32, riid: *const windows_core::GUID, lcid: u32, wflags: win32_contract_bindings::Windows::Win32::System::Com::DISPATCH_FLAGS, pdispparams: *const win32_contract_bindings::Windows::Win32::System::Com::DISPPARAMS, pvarresult: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pexcepinfo: *mut win32_contract_bindings::Windows::Win32::System::Com::EXCEPINFO, puargerr: *mut u32) -> windows_core::Result<()>;);
}

impl ICanvasPixelArrayData_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn GetBufferPointer(&self, ppbuffer: *mut *mut u8, pbufferlength: *mut u32) -> windows_core::Result<()>;);
}

impl IClientCaps_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn javaEnabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn cookieEnabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn cpuClass(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn systemLanguage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn userLanguage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn platform(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn connectionSpeed(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn onLine(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn colorDepth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn bufferDepth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn availHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn availWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn connectionType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn isComponentInstalled(&self, bstrname: &windows_core::BSTR, bstrurl: &windows_core::BSTR, bstrver: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn getComponentVersion(&self, bstrname: &windows_core::BSTR, bstrurl: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn compareVersions(&self, bstrver1: &windows_core::BSTR, bstrver2: &windows_core::BSTR) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn addComponentRequest(&self, bstrname: &windows_core::BSTR, bstrurl: &windows_core::BSTR, bstrver: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn doComponentRequest(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn clearComponentRequest(&self) -> windows_core::Result<()>;);
}

impl IDOMCompositionEvent_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn initCompositionEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, viewarg: windows_core::Ref<'_, IHTMLWindow2>, data: &windows_core::BSTR, locale: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn locale(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDOMFocusEvent_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn relatedTarget(&self) -> windows_core::Result<IEventTarget>;);
    impl_com_contract_result_method!(fn initFocusEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, view: windows_core::Ref<'_, IHTMLWindow2>, detail: i32, relatedtargetarg: windows_core::Ref<'_, IEventTarget>) -> windows_core::Result<()>;);
}

impl IDOMParser_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn parseFromString(&self, xmlsource: &windows_core::BSTR, mimetype: &windows_core::BSTR) -> windows_core::Result<IHTMLDocument2>;);
}

impl IDOMUIEvent_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn view(&self) -> windows_core::Result<IHTMLWindow2>;);
    impl_com_contract_result_method!(fn detail(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn initUIEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, view: windows_core::Ref<'_, IHTMLWindow2>, detail: i32) -> windows_core::Result<()>;);
}

impl IDocumentEvent_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn createEvent(&self, eventtype: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMEvent>;);
}

impl IDocumentTraversal_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn createNodeIterator(&self, prootnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, ulwhattoshow: i32, pfilter: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, fentityreferenceexpansion: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMNodeIterator>;);
    impl_com_contract_result_method!(fn createTreeWalker(&self, prootnode: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, ulwhattoshow: i32, pfilter: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, fentityreferenceexpansion: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMTreeWalker>;);
}

impl IElementBehaviorSiteCategory_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn GetRelatedBehaviors(&self, ldirection: i32, pchcategory: &windows_core::PCWSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IEnumUnknown>;);
}

impl IElementBehaviorSiteOM_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn RegisterEvent(&self, pchevent: &windows_core::PCWSTR, lflags: i32) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn GetEventCookie(&self, pchevent: &windows_core::PCWSTR) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn FireEvent(&self, lcookie: i32, peventobject: windows_core::Ref<'_, IHTMLEventObj>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn CreateEventObject(&self) -> windows_core::Result<IHTMLEventObj>;);
    impl_com_contract_result_method!(fn RegisterName(&self, pchname: &windows_core::PCWSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn RegisterUrn(&self, pchurn: &windows_core::PCWSTR) -> windows_core::Result<()>;);
}

impl IElementNamespaceFactoryCallback_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Resolve(&self, bstrnamespace: &windows_core::BSTR, bstrtagname: &windows_core::BSTR, bstrattrs: &windows_core::BSTR, pnamespace: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IElementNamespace>) -> windows_core::Result<()>;);
}

impl IElementSegment_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn GetElement(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn SetPrimary(&self, fprimary: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsPrimary(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl ISegment_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn GetPointers(&self, pistart: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>, piend: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IMarkupPointer>) -> windows_core::Result<()>;);
}

impl IElementTraversal_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn firstElementChild(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn lastElementChild(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn previousElementSibling(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn nextElementSibling(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn childElementCount(&self) -> windows_core::Result<i32>;);
}

impl IHTCDefaultDispatch_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn element(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn createEventObject(&self) -> windows_core::Result<IHTMLEventObj>;);
    impl_com_contract_result_method!(fn defaults(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn document(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLAppBehavior3_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setnavigable(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn navigable(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLAreasCollection3_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn namedItem(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLAttributeCollection_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, name: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLBodyElement3_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setbackground(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn background(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setononline(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ononline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonoffline(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onoffline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonhashchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onhashchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLButtonElement2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLCanvasElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setwidth(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn getContext(&self, contextid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ICanvasRenderingContext2D>;);
    impl_com_contract_result_method!(fn toDataURL(&self, r#type: &windows_core::BSTR, jpegquality: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLCommentElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Settext(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn text(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setatomic(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn atomic(&self) -> windows_core::Result<i32>;);
}

impl IHTMLCurrentStyle_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn position(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn styleFloat(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn color(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn backgroundColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn fontFamily(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fontStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fontVariant(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn fontWeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn fontSize(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn backgroundImage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn backgroundPositionX(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn backgroundPositionY(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn backgroundRepeat(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn borderLeftColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn borderTopColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn borderRightColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn borderBottomColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn borderTopStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn borderRightStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn borderBottomStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn borderLeftStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn borderTopWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn borderRightWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn borderBottomWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn borderLeftWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn left(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn top(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn paddingLeft(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn paddingTop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn paddingRight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn paddingBottom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn textAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn textDecoration(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn display(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn visibility(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn zIndex(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn letterSpacing(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn lineHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn textIndent(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn verticalAlign(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn backgroundAttachment(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn marginTop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn marginRight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn marginBottom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn marginLeft(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn listStyleType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn listStylePosition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn listStyleImage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn clipTop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn clipRight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn clipBottom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn clipLeft(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn overflow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn pageBreakBefore(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn pageBreakAfter(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn cursor(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn tableLayout(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn borderCollapse(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn direction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn behavior(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn getAttribute(&self, strattributename: &windows_core::BSTR, lflags: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn unicodeBidi(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn right(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn bottom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn imeMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn rubyAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn rubyPosition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn rubyOverhang(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn textAutospace(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn lineBreak(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn wordBreak(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn textJustify(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn textJustifyTrim(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn textKashida(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn blockDirection(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn layoutGridChar(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn layoutGridLine(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn layoutGridMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn layoutGridType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn borderStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn borderColor(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn borderWidth(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn padding(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn margin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn accelerator(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn overflowX(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn overflowY(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn textTransform(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLDOMAttribute2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn expando(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn nodeType(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn parentNode(&self) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn childNodes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn firstChild(&self) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn lastChild(&self) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn previousSibling(&self) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn nextSibling(&self) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn attributes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn ownerDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn insertBefore(&self, newchild: windows_core::Ref<'_, IHTMLDOMNode>, refchild: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn replaceChild(&self, newchild: windows_core::Ref<'_, IHTMLDOMNode>, oldchild: windows_core::Ref<'_, IHTMLDOMNode>) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn removeChild(&self, oldchild: windows_core::Ref<'_, IHTMLDOMNode>) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn appendChild(&self, newchild: windows_core::Ref<'_, IHTMLDOMNode>) -> windows_core::Result<IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn hasChildNodes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn cloneNode(&self, fdeep: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute>;);
}

impl IHTMLDOMChildrenCollection2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLDOMConstructor_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn constructor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn LookupGetter(&self, propname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn LookupSetter(&self, propname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn DefineGetter(&self, propname: &windows_core::BSTR, pdisphandler: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn DefineSetter(&self, propname: &windows_core::BSTR, pdisphandler: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IHTMLDOMTextNode3_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn substringData(&self, offset: i32, count: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn insertData(&self, offset: i32, bstrstring: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn deleteData(&self, offset: i32, count: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn replaceData(&self, offset: i32, count: i32, bstrstring: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn splitText(&self, offset: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn wholeText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn replaceWholeText(&self, bstrtext: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMNode>;);
    impl_com_contract_result_method!(fn hasAttributes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn normalize(&self) -> windows_core::Result<()>;);
}

impl IHTMLDialog2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setstatus(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn status(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setresizable(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn resizable(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLDocument4_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn focus(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hasFocus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setonselectionchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onselectionchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn namespaces(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn createDocumentFromUrl(&self, bstrurl: &windows_core::BSTR, bstroptions: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>;);
    impl_com_contract_result_method!(fn Setmedia(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn media(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn createEventObject(&self, pvareventobject: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IHTMLEventObj>;);
    impl_com_contract_result_method!(fn fireEvent(&self, bstreventname: &windows_core::BSTR, pvareventobject: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn createRenderStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLRenderStyle>;);
    impl_com_contract_result_method!(fn Setoncontrolselect(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncontrolselect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn URLUnencoded(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLDocumentCompatibleInfo_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn userAgent(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn version(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLElement3_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn mergeAttributes(&self, mergethis: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>, pvarflags: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn isMultiLine(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn canHaveHTML(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setonlayoutcomplete(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onlayoutcomplete(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonpage(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onpage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetinflateBlock(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn inflateBlock(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setonbeforedeactivate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforedeactivate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn setActive(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn SetcontentEditable(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn contentEditable(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn isContentEditable(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SethideFocus(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hideFocus(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setdisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn disabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn isDisabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setonmove(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmove(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncontrolselect(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncontrolselect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn fireEvent(&self, bstreventname: &windows_core::BSTR, pvareventobject: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setonresizestart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onresizestart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonresizeend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onresizeend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmovestart(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmovestart(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmoveend(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmoveend(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseenter(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseenter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmouseleave(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmouseleave(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonactivate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onactivate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondeactivate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondeactivate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn dragDrop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn glyphMode(&self) -> windows_core::Result<i32>;);
}

impl IHTMLElement4_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setonmousewheel(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmousewheel(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn normalize(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getAttributeNode(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn setAttributeNode(&self, pattr: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn removeAttributeNode(&self, pattr: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute>;);
    impl_com_contract_result_method!(fn Setonbeforeactivate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeactivate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonfocusin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocusin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonfocusout(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onfocusout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLElement5_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn getAttributeNode(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn setAttributeNode(&self, pattr: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn removeAttributeNode(&self, pattr: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn hasAttribute(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setrole(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn role(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaBusy(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaBusy(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaChecked(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaChecked(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaDisabled(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaDisabled(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaExpanded(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaExpanded(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaHaspopup(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaHaspopup(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaHidden(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaHidden(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaInvalid(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaInvalid(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaMultiselectable(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaMultiselectable(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaPressed(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaPressed(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaReadonly(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaReadonly(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaRequired(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaRequired(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaSecret(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaSecret(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaSelected(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaSelected(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn getAttribute(&self, strattributename: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn setAttribute(&self, strattributename: &windows_core::BSTR, attributevalue: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn removeAttribute(&self, strattributename: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn attributes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLAttributeCollection3>;);
    impl_com_contract_result_method!(fn SetariaValuenow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaValuenow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaPosinset(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaPosinset(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn SetariaSetsize(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaSetsize(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn SetariaLevel(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaLevel(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn SetariaValuemin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaValuemin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaValuemax(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaValuemax(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaControls(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaControls(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaDescribedby(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaDescribedby(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaFlowto(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaFlowto(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaLabelledby(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaLabelledby(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaActivedescendant(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaActivedescendant(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaOwns(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaOwns(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn hasAttributes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetariaLive(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaLive(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetariaRelevant(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ariaRelevant(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLElementCollection2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn urns(&self, urn: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLElementDefaults_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn style(&self) -> windows_core::Result<IHTMLStyle>;);
    impl_com_contract_result_method!(fn SettabStop(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn tabStop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetviewInheritStyle(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn viewInheritStyle(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetviewMasterTab(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn viewMasterTab(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetscrollSegmentX(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollSegmentX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetscrollSegmentY(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollSegmentY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetisMultiLine(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn isMultiLine(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetcontentEditable(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn contentEditable(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcanHaveHTML(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn canHaveHTML(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn putref_viewLink(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn viewLink(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument>;);
    impl_com_contract_result_method!(fn Setfrozen(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frozen(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLEventObj2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn setAttribute(&self, strattributename: &windows_core::BSTR, attributevalue: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, lflags: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getAttribute(&self, strattributename: &windows_core::BSTR, lflags: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn removeAttribute(&self, strattributename: &windows_core::BSTR, lflags: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetpropertyName(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn propertyName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn putref_bookmarks(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLBookmarkCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bookmarks(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLBookmarkCollection>;);
    impl_com_contract_result_method!(fn putref_recordset(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn recordset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn SetdataFld(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dataFld(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn putref_boundElements(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElementCollection>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn boundElements(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn Setrepeat(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn repeat(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetsrcUrn(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn srcUrn(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn putref_srcElement(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn srcElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn SetaltKey(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn altKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetctrlKey(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ctrlKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetshiftKey(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn shiftKey(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn putref_fromElement(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fromElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn putref_toElement(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn toElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn Setbutton(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn button(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setqualifier(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn qualifier(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setreason(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn reason(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setx(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetclientX(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clientX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetclientY(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clientY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetoffsetX(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn offsetX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetoffsetY(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn offsetY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetscreenX(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn screenX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetscreenY(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn screenY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn putref_srcFilter(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn srcFilter(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn dataTransfer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDataTransfer>;);
}

impl IHTMLFiltersCollection_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, pvarindex: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLFormElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setaction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn action(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdir(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dir(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setencoding(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn encoding(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setmethod(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn method(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn elements(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Settarget(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn target(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonsubmit(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onsubmit(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonreset(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onreset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn submit(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn reset(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setlength(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn item(&self, name: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, index: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn tags(&self, tagname: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLFormElement4_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setaction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn action(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLFrameElement2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setheight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLFrameSetElement3_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setonhashchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onhashchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonmessage(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmessage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonoffline(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onoffline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setononline(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ononline(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonstorage(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onstorage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLHeadElement2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setprofile(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn profile(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLIFrameElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setvspace(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vspace(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Sethspace(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hspace(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLIsIndexElement2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFormElement>;);
}

impl IHTMLLabelElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn SethtmlFor(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn htmlFor(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetaccessKey(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn accessKey(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLLinkElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setrel(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rel(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setrev(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rev(&self) -> windows_core::Result<windows_core::BSTR>;);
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

impl IHTMLLinkElement2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Settarget(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn target(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLMediaElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn error(&self) -> windows_core::Result<IHTMLMediaError>;);
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn currentSrc(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn networkState(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn Setpreload(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn preload(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn buffered(&self) -> windows_core::Result<IHTMLTimeRanges>;);
    impl_com_contract_result_method!(fn load(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn canPlayType(&self, r#type: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn seeking(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetcurrentTime(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn currentTime(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn initialTime(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn duration(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn paused(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetdefaultPlaybackRate(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defaultPlaybackRate(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetplaybackRate(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn playbackRate(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn played(&self) -> windows_core::Result<IHTMLTimeRanges>;);
    impl_com_contract_result_method!(fn seekable(&self) -> windows_core::Result<IHTMLTimeRanges>;);
    impl_com_contract_result_method!(fn ended(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setautoplay(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn autoplay(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setloop(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#loop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn play(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pause(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Setcontrols(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn controls(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setvolume(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn volume(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setmuted(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn muted(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setautobuffer(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn autobuffer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLNamespaceCollection_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn item(&self, index: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn add(&self, bstrnamespace: &windows_core::BSTR, bstrurn: &windows_core::BSTR, implementationurl: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLObjectElement5_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setobject(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn object(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLOptionElementFactory_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn create(&self, text: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, value: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, defaultselected: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, selected: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLOptionElement>;);
}

impl IHTMLOptionsHolder_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn document(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>;);
    impl_com_contract_result_method!(fn fonts(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFontNamesCollection>;);
    impl_com_contract_result_method!(fn SetexecArg(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn execArg(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SeterrorLine(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn errorLine(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SeterrorCharacter(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn errorCharacter(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SeterrorCode(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn errorCode(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SeterrorMessage(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn errorMessage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SeterrorDebug(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn errorDebug(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn unsecuredWindowOfDocument(&self) -> windows_core::Result<IHTMLWindow2>;);
    impl_com_contract_result_method!(fn SetfindText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn findText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetanythingAfterFrameset(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn anythingAfterFrameset(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn sizes(&self, fontname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFontSizesCollection>;);
    impl_com_contract_result_method!(fn openfiledlg(&self, initfile: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, initdir: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, filter: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, title: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn savefiledlg(&self, initfile: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, initdir: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, filter: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, title: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn choosecolordlg(&self, initcolor: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn showSecurityInfo(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn isApartmentModel(&self, object: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLObjectElement>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn getCharset(&self, fontname: &windows_core::BSTR) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn secureConnectionInfo(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLPaintSite_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn InvalidatePainterInfo(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvalidateRect(&self, prcinvalid: *const win32_contract_bindings::Windows::Win32::Foundation::RECT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvalidateRegion(&self, rgninvalid: win32_contract_bindings::Windows::Win32::Graphics::Gdi::HRGN) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetDrawInfo(&self, lflags: i32, pdrawinfo: *mut win32_contract_bindings::Windows::Win32::Web::MsHtml::HTML_PAINT_DRAW_INFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn TransformGlobalToLocal(&self, ptglobal: &win32_contract_bindings::Windows::Win32::Foundation::POINT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::POINT>;);
    impl_com_contract_result_method!(fn TransformLocalToGlobal(&self, ptlocal: &win32_contract_bindings::Windows::Win32::Foundation::POINT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::POINT>;);
    impl_com_contract_result_method!(fn GetHitTestCookie(&self) -> windows_core::Result<i32>;);
}

impl IHTMLPainter_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Draw(&self, rcbounds: &win32_contract_bindings::Windows::Win32::Foundation::RECT, rcupdate: &win32_contract_bindings::Windows::Win32::Foundation::RECT, ldrawflags: i32, hdc: win32_contract_bindings::Windows::Win32::Graphics::Gdi::HDC, pvdrawobject: *const core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnResize(&self, size: &win32_contract_bindings::Windows::Win32::Foundation::SIZE) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetPainterInfo(&self, pinfo: *mut win32_contract_bindings::Windows::Win32::Web::MsHtml::HTML_PAINTER_INFO) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn HitTestPoint(&self, pt: &win32_contract_bindings::Windows::Win32::Foundation::POINT, pbhit: *mut windows_core::BOOL, plpartid: *mut i32) -> windows_core::Result<()>;);
}

impl IHTMLParamElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetvalueType(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn valueType(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLRect2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<f32>;);
}

impl IHTMLRenderStyle_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn SettextLineThroughStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textLineThroughStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextUnderlineStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textUnderlineStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextEffect(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textEffect(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettextBackgroundColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textBackgroundColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettextDecorationColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textDecorationColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetrenderingPriority(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn renderingPriority(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetdefaultTextSelection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defaultTextSelection(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextDecoration(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textDecoration(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLRuleStyle4_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn SettextOverflow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textOverflow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetminHeight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn minHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLScreen_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn colorDepth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetbufferDepth(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bufferDepth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetupdateInterval(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn updateInterval(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn availHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn availWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn fontSmoothingEnabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLScriptElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SethtmlFor(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn htmlFor(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setevent(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn event(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settext(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn text(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdefer(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defer(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn readyState(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonerror(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerror(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLSelectElement5_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn add(&self, pelem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLOptionElement>, pvarbefore: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl IHTMLStyle_Impl for MsHtmlContractMock03_Impl {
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
    impl_com_contract_result_method!(fn SetpixelTop(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pixelTop(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetpixelLeft(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pixelLeft(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetpixelWidth(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pixelWidth(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetpixelHeight(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pixelHeight(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetposTop(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn posTop(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetposLeft(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn posLeft(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetposWidth(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn posWidth(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetposHeight(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn posHeight(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setcursor(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cursor(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setclip(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn clip(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setfilter(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn filter(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn setAttribute(&self, strattributename: &windows_core::BSTR, attributevalue: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, lflags: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getAttribute(&self, strattributename: &windows_core::BSTR, lflags: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn removeAttribute(&self, strattributename: &windows_core::BSTR, lflags: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLStyle6_Impl for MsHtmlContractMock03_Impl {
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

impl IHTMLStyleEnabled_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn msGetPropertyEnabled(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn msPutPropertyEnabled(&self, name: &windows_core::BSTR, b: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
}

impl IHTMLStyleSheet4_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn title(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn ownerNode(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn ownerRule(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLCSSRule>;);
    impl_com_contract_result_method!(fn cssRules(&self) -> windows_core::Result<IHTMLStyleSheetRulesCollection>;);
    impl_com_contract_result_method!(fn media(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn insertRule(&self, bstrrule: &windows_core::BSTR, lindex: i32) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn deleteRule(&self, lindex: i32) -> windows_core::Result<()>;);
}

impl IHTMLStyleSheetRule_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn SetselectorText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectorText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn style(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLRuleStyle>;);
    impl_com_contract_result_method!(fn readOnly(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLStyleSheetRule2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn SetselectorText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selectorText(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLStyleSheetRulesAppliedCollection_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStyleSheetRule>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn propertyAppliedBy(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStyleSheetRule>;);
    impl_com_contract_result_method!(fn propertyAppliedTrace(&self, name: &windows_core::BSTR, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStyleSheetRule>;);
    impl_com_contract_result_method!(fn propertyAppliedTraceLength(&self, name: &windows_core::BSTR) -> windows_core::Result<i32>;);
}

impl IHTMLTableRow3_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ch(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetchOff(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn chOff(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLTableSection4_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ch(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetchOff(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn chOff(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn insertRow(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn deleteRow(&self, index: i32) -> windows_core::Result<()>;);
}

impl IHTMLTextRangeMetrics2_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn getClientRects(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLRectCollection>;);
    impl_com_contract_result_method!(fn getBoundingClientRect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLRect>;);
}

impl IHTMLTimeRanges_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn start(&self, index: i32) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn end(&self, index: i32) -> windows_core::Result<f32>;);
}

impl IHTMLVideoElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setwidth(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn videoWidth(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn videoHeight(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn Setposter(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn poster(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLWindow5_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn SetXMLHttpRequest(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn XMLHttpRequest(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLWindow6_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn SetXDomainRequest(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn XDomainRequest(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn sessionStorage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStorage>;);
    impl_com_contract_result_method!(fn localStorage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStorage>;);
    impl_com_contract_result_method!(fn Setonhashchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onhashchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn maxConnectionsPerServer(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn postMessage(&self, msg: &windows_core::BSTR, targetorigin: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn toStaticHTML(&self, bstrhtml: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonmessage(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onmessage(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn msWriteProfilerMark(&self, bstrprofilermarkname: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IHTMLXDomainRequestFactory_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn create(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLXDomainRequest>;);
}

impl INavigatorDoNotTrack_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn msDoNotTrack(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IOmHistory_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn back(&self, pvargdistance: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn forward(&self, pvargdistance: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn go(&self, pvargdistance: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
}

impl ISVGAnimatedLengthList_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn putref_baseVal(&self, v: windows_core::Ref<'_, ISVGLengthList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<ISVGLengthList>;);
    impl_com_contract_result_method!(fn putref_animVal(&self, v: windows_core::Ref<'_, ISVGLengthList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<ISVGLengthList>;);
}

impl ISVGAnimatedString_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn SetbaseVal(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl ISVGAnimatedTransformList_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn putref_baseVal(&self, v: windows_core::Ref<'_, ISVGTransformList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<ISVGTransformList>;);
    impl_com_contract_result_method!(fn putref_animVal(&self, v: windows_core::Ref<'_, ISVGTransformList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<ISVGTransformList>;);
}

impl ISVGCircleElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn putref_cx(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cx(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_cy(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cy(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_r(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
}

impl ISVGImageElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn putref_x(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_y(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_width(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_height(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
}

impl ISVGPathSegArcRel_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setr1(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r1(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setr2(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r2(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setangle(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn angle(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn SetlargeArcFlag(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn largeArcFlag(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetsweepFlag(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn sweepFlag(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl ISVGPathSegCurvetoQuadraticRel_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setx1(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x1(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety1(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y1(&self) -> windows_core::Result<f32>;);
}

impl ISVGPathSegLinetoHorizontalRel_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
}

impl ISVGPathSegList_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn SetnumberOfItems(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn numberOfItems(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn initialize(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPathSeg>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPathSeg>;);
    impl_com_contract_result_method!(fn getItem(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPathSeg>;);
    impl_com_contract_result_method!(fn insertItemBefore(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPathSeg>, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPathSeg>;);
    impl_com_contract_result_method!(fn replaceItem(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPathSeg>, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPathSeg>;);
    impl_com_contract_result_method!(fn removeItem(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPathSeg>;);
    impl_com_contract_result_method!(fn appendItem(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPathSeg>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPathSeg>;);
}

impl ISVGPathSegMovetoAbs_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
}

impl ISVGURIReference_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedString>;);
}

impl ISVGUseElement_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn putref_x(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_y(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_width(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_height(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_instanceRoot(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElementInstance>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn instanceRoot(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElementInstance>;);
    impl_com_contract_result_method!(fn putref_animatedInstanceRoot(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElementInstance>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animatedInstanceRoot(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGElementInstance>;);
}

impl IScriptEventHandler_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn FunctionName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn DebugDocumentContext(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn EventHandlerDispatch(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn UsesCapture(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn Cookie(&self) -> windows_core::Result<u64>;);
}

impl ITrackingProtection_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn EvaluateUrl(&self, bstrurl: &windows_core::BSTR) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn GetEnabled(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl IViewObjectPresentNotify_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn OnPreRender(&self) -> windows_core::Result<()>;);
}

impl IViewObjectPresentSite_Impl for MsHtmlContractMock03_Impl {
    impl_com_contract_result_method!(fn CreateSurfacePresenter(&self, pdevice: windows_core::Ref<'_, windows_core::IUnknown>, width: u32, height: u32, backbuffercount: u32, format: win32_contract_bindings::Windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT, mode: win32_contract_bindings::Windows::Win32::Web::MsHtml::VIEW_OBJECT_ALPHA_MODE) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISurfacePresenter>;);
    impl_com_contract_result_method!(fn IsHardwareComposition(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn SetCompositionMode(&self, mode: win32_contract_bindings::Windows::Win32::Web::MsHtml::VIEW_OBJECT_COMPOSITION_MODE) -> windows_core::Result<()>;);
}

#[test]
fn mshtml_com_contract_vtables_dispatch_all_methods_03() {
    let object = ComObject::new(MsHtmlContractMock03::default());
    unsafe {
        {
            let interface = object.as_interface::<IBlockFormats>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICanvasPixelArrayData>();
            let _ = (interface.vtable().GetBufferPointer)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IClientCaps>();
            let _ = (interface.vtable().javaEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cookieEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cpuClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().systemLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().userLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().platform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().connectionSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().colorDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bufferDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().availHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().availWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().connectionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isComponentInstalled)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getComponentVersion)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().compareVersions)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().addComponentRequest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().doComponentRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clearComponentRequest)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDOMCompositionEvent>();
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initCompositionEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().locale)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMFocusEvent>();
            let _ = (interface.vtable().relatedTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initFocusEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMParser>();
            let _ = (interface.vtable().parseFromString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMUIEvent>();
            let _ = (interface.vtable().view)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().detail)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initUIEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDocumentEvent>();
            let _ = (interface.vtable().createEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDocumentTraversal>();
            let _ = (interface.vtable().createNodeIterator)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createTreeWalker)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorSiteCategory>();
            let _ = (interface.vtable().GetRelatedBehaviors)(interface.as_raw(), Default::default(), Default::default(), Default::default());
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
            let interface = object.as_interface::<IElementNamespaceFactoryCallback>();
            let _ = (interface.vtable().Resolve)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementSegment>();
            let _ = (interface.vtable().GetElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrimary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPrimary)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISegment>();
            let _ = (interface.vtable().GetPointers)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementTraversal>();
            let _ = (interface.vtable().firstElementChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lastElementChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().previousElementSibling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextElementSibling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().childElementCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTCDefaultDispatch>();
            let _ = (interface.vtable().element)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createEventObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaults)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().document)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAppBehavior3>();
            let _ = (interface.vtable().Setnavigable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().navigable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAreasCollection3>();
            let _ = (interface.vtable().namedItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAttributeCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBodyElement3>();
            let _ = (interface.vtable().Setbackground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().background)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setononline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ononline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonoffline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onoffline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonhashchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onhashchange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLButtonElement2>();
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCanvasElement>();
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().toDataURL)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCommentElement>();
            let _ = (interface.vtable().Settext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setatomic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().atomic)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCurrentStyle>();
            let _ = (interface.vtable().position)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().styleFloat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().color)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontFamily)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontVariant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontWeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundPositionX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundPositionY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundRepeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderLeftColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderTopColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderRightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderBottomColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderTopStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderRightStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderBottomStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderLeftStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderTopWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderRightWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderBottomWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderLeftWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().left)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().top)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().paddingLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().paddingTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().paddingRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().paddingBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textDecoration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().display)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().visibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().zIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().letterSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lineHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textIndent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().verticalAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backgroundAttachment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().marginLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clear)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().listStyleType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().listStylePosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().listStyleImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clipLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().overflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageBreakBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pageBreakAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cursor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tableLayout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderCollapse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().direction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().behavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().unicodeBidi)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().right)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().imeMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rubyAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rubyPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rubyOverhang)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textAutospace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lineBreak)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().wordBreak)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textJustify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textJustifyTrim)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textKashida)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().blockDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutGridChar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutGridLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutGridMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().layoutGridType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().padding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().margin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accelerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().overflowX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().overflowY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textTransform)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMAttribute2>();
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().expando)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nodeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().childNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().firstChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lastChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().previousSibling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextSibling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ownerDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertBefore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceChild)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().appendChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().hasChildNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cloneNode)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMChildrenCollection2>();
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMConstructor>();
            let _ = (interface.vtable().constructor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LookupGetter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LookupSetter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DefineGetter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DefineSetter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMTextNode3>();
            let _ = (interface.vtable().substringData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().insertData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().splitText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().wholeText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().replaceWholeText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().hasAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().normalize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTMLDialog2>();
            let _ = (interface.vtable().Setstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setresizable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().resizable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDocument4>();
            let _ = (interface.vtable().focus)(interface.as_raw());
            let _ = (interface.vtable().hasFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonselectionchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onselectionchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().namespaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createDocumentFromUrl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Setmedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().media)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createEventObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().fireEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createRenderStyle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setoncontrolselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncontrolselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().URLUnencoded)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDocumentCompatibleInfo>();
            let _ = (interface.vtable().userAgent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().version)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElement3>();
            let _ = (interface.vtable().mergeAttributes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().isMultiLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().canHaveHTML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonlayoutcomplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onlayoutcomplete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonpage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onpage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetinflateBlock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().inflateBlock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforedeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforedeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setActive)(interface.as_raw());
            let _ = (interface.vtable().SetcontentEditable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentEditable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isContentEditable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SethideFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hideFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncontrolselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncontrolselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fireEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Setonresizestart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onresizestart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonresizeend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onresizeend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmovestart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmovestart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmoveend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmoveend)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmouseleave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmouseleave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dragDrop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().glyphMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElement4>();
            let _ = (interface.vtable().Setonmousewheel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmousewheel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().normalize)(interface.as_raw());
            let _ = (interface.vtable().getAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setonbeforeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfocusin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocusin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonfocusout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onfocusout)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElement5>();
            let _ = (interface.vtable().getAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().hasAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setrole)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().role)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaBusy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaBusy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaChecked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaChecked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaExpanded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaExpanded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaHaspopup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaHaspopup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaInvalid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaInvalid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaMultiselectable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaMultiselectable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaPressed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaPressed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaReadonly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaReadonly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaSecret)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaSecret)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().attributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaValuenow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaValuenow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaPosinset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaPosinset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaSetsize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaSetsize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaValuemin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaValuemin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaValuemax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaValuemax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaControls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaControls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaDescribedby)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaDescribedby)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaFlowto)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaFlowto)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaLabelledby)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaLabelledby)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaActivedescendant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaActivedescendant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaOwns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaOwns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hasAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaLive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaLive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetariaRelevant)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ariaRelevant)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElementCollection2>();
            let _ = (interface.vtable().urns)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElementDefaults>();
            let _ = (interface.vtable().style)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettabStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().tabStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetviewInheritStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().viewInheritStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetviewMasterTab)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().viewMasterTab)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollSegmentX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollSegmentX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollSegmentY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollSegmentY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetisMultiLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isMultiLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcontentEditable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentEditable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcanHaveHTML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().canHaveHTML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_viewLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().viewLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setfrozen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frozen)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEventObj2>();
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetpropertyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().propertyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_bookmarks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bookmarks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_recordset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().recordset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdataFld)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dataFld)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_boundElements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().boundElements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setrepeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().repeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetsrcUrn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().srcUrn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_srcElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().srcElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetaltKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().altKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetctrlKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ctrlKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetshiftKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().shiftKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_fromElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fromElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_toElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbutton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().button)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setqualifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().qualifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setreason)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().reason)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetclientX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetclientY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clientY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetoffsetX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetoffsetY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().offsetY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscreenX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().screenX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscreenY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().screenY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_srcFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().srcFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dataTransfer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFiltersCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFormElement>();
            let _ = (interface.vtable().Setaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().action)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdir)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dir)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setencoding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().encoding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().method)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().elements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().target)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonsubmit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onsubmit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onreset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().submit)(interface.as_raw());
            let _ = (interface.vtable().reset)(interface.as_raw());
            let _ = (interface.vtable().Setlength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().tags)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFormElement4>();
            let _ = (interface.vtable().Setaction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().action)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFrameElement2>();
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFrameSetElement3>();
            let _ = (interface.vtable().Setonhashchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onhashchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonmessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonoffline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onoffline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setononline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ononline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonstorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onstorage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLHeadElement2>();
            let _ = (interface.vtable().Setprofile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().profile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLIFrameElement>();
            let _ = (interface.vtable().Setvspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sethspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hspace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLIsIndexElement2>();
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLLabelElement>();
            let _ = (interface.vtable().SethtmlFor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().htmlFor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetaccessKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accessKey)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLLinkElement>();
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setrel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setrev)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rev)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<IHTMLLinkElement2>();
            let _ = (interface.vtable().Settarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().target)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMediaElement>();
            let _ = (interface.vtable().error)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentSrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().networkState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setpreload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().preload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().buffered)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().load)(interface.as_raw());
            let _ = (interface.vtable().canPlayType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().seeking)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcurrentTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().currentTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initialTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().duration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().paused)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultPlaybackRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultPlaybackRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetplaybackRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().playbackRate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().played)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().seekable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ended)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setautoplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().autoplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setloop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#loop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().play)(interface.as_raw());
            let _ = (interface.vtable().pause)(interface.as_raw());
            let _ = (interface.vtable().Setcontrols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().controls)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().volume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmuted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().muted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setautobuffer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().autobuffer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLNamespaceCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().add)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLObjectElement5>();
            let _ = (interface.vtable().Setobject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().object)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLOptionElementFactory>();
            let _ = (interface.vtable().create)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLOptionsHolder>();
            let _ = (interface.vtable().document)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fonts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetexecArg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().execArg)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeterrorLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().errorLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeterrorCharacter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().errorCharacter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeterrorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().errorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeterrorMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().errorMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeterrorDebug)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().errorDebug)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unsecuredWindowOfDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfindText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().findText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanythingAfterFrameset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().anythingAfterFrameset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().sizes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().openfiledlg)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().savefiledlg)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().choosecolordlg)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().showSecurityInfo)(interface.as_raw());
            let _ = (interface.vtable().isApartmentModel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getCharset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().secureConnectionInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPaintSite>();
            let _ = (interface.vtable().InvalidatePainterInfo)(interface.as_raw());
            let _ = (interface.vtable().InvalidateRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvalidateRegion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDrawInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TransformGlobalToLocal)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TransformLocalToGlobal)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetHitTestCookie)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPainter>();
            let _ = (interface.vtable().Draw)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnResize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPainterInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HitTestPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLParamElement>();
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvalueType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().valueType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLRect2>();
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLRenderStyle>();
            let _ = (interface.vtable().SettextLineThroughStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textLineThroughStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextUnderlineStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textUnderlineStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textBackgroundColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextDecorationColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textDecorationColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetrenderingPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().renderingPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultTextSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultTextSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextDecoration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textDecoration)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLRuleStyle4>();
            let _ = (interface.vtable().SettextOverflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textOverflow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetminHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().minHeight)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLScreen>();
            let _ = (interface.vtable().colorDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbufferDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bufferDepth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetupdateInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().updateInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().availHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().availWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontSmoothingEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLScriptElement>();
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SethtmlFor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().htmlFor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setevent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().event)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdefer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSelectElement5>();
            let _ = (interface.vtable().add)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyle>();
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
            let _ = (interface.vtable().SetpixelTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pixelTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpixelLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pixelLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpixelWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pixelWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpixelHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pixelHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetposTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().posTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetposLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().posLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetposWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().posWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetposHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().posHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcursor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cursor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setclip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().clip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setfilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().filter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyle6>();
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
            let interface = object.as_interface::<IHTMLStyleEnabled>();
            let _ = (interface.vtable().msGetPropertyEnabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().msPutPropertyEnabled)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheet4>();
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ownerNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ownerRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cssRules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().media)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertRule)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteRule)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetRule>();
            let _ = (interface.vtable().SetselectorText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectorText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().style)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readOnly)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetRule2>();
            let _ = (interface.vtable().SetselectorText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selectorText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetRulesAppliedCollection>();
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().propertyAppliedBy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().propertyAppliedTrace)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().propertyAppliedTraceLength)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableRow3>();
            let _ = (interface.vtable().Setch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetchOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().chOff)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableSection4>();
            let _ = (interface.vtable().Setch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetchOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().chOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertRow)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteRow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTextRangeMetrics2>();
            let _ = (interface.vtable().getClientRects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getBoundingClientRect)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTimeRanges>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().start)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().end)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLVideoElement>();
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().videoWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().videoHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setposter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().poster)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLWindow5>();
            let _ = (interface.vtable().SetXMLHttpRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().XMLHttpRequest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLWindow6>();
            let _ = (interface.vtable().SetXDomainRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().XDomainRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().sessionStorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().localStorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonhashchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onhashchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxConnectionsPerServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().postMessage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().toStaticHTML)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setonmessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onmessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msWriteProfilerMark)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLXDomainRequestFactory>();
            let _ = (interface.vtable().create)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INavigatorDoNotTrack>();
            let _ = (interface.vtable().msDoNotTrack)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOmHistory>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().back)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().forward)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().go)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedLengthList>();
            let _ = (interface.vtable().putref_baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedString>();
            let _ = (interface.vtable().SetbaseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedTransformList>();
            let _ = (interface.vtable().putref_baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGCircleElement>();
            let _ = (interface.vtable().putref_cx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_cy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_r)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGImageElement>();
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
            let interface = object.as_interface::<ISVGPathSegArcRel>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setr1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setr2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().angle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlargeArcFlag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().largeArcFlag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetsweepFlag)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().sweepFlag)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegCurvetoQuadraticRel>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setx1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y1)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegLinetoHorizontalRel>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegList>();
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
            let interface = object.as_interface::<ISVGPathSegMovetoAbs>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGURIReference>();
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGUseElement>();
            let _ = (interface.vtable().putref_x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_instanceRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().instanceRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animatedInstanceRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animatedInstanceRoot)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IScriptEventHandler>();
            let _ = (interface.vtable().FunctionName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DebugDocumentContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventHandlerDispatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UsesCapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cookie)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITrackingProtection>();
            let _ = (interface.vtable().EvaluateUrl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewObjectPresentNotify>();
            let _ = (interface.vtable().OnPreRender)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IViewObjectPresentSite>();
            let _ = (interface.vtable().CreateSurfacePresenter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsHardwareComposition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCompositionMode)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1010,
        "every cataloged Windows.Win32.Web.MsHtml COM method and required base vtable slot was dispatched"
    );
}
