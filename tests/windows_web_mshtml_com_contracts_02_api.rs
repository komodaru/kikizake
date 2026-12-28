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
    ICanvasPixelArray,
    IDispatch,
    ICustomDoc,
    IDOMBeforeUnloadEvent,
    IDOMEventRegistrationCallback,
    IDOMProcessingInstruction,
    IDOMStorageEvent,
    IDOMWheelEvent,
    IDocHostUIHandler2,
    IDocHostUIHandler,
    IDocumentSelector,
    IElementBehaviorLayout2,
    IElementBehaviorSiteRender,
    IElementNamespaceFactory2,
    IElementNamespaceFactory,
    IEventTarget2,
    IHTCDescBehavior,
    IHTMLAppBehavior2,
    IHTMLAreasCollection2,
    IHTMLAreasCollection4,
    IHTMLAttributeCollection4,
    IHTMLBGsound,
    IHTMLBodyElement,
    IHTMLBodyElement5,
    IHTMLCSSImportRule,
    IHTMLCSSMediaList,
    IHTMLCSSRule,
    IHTMLCSSStyleDeclaration2,
    IHTMLCSSStyleDeclaration3,
    IHTMLCaret,
    IHTMLControlRange,
    IHTMLControlRange2,
    IHTMLCurrentStyle2,
    IHTMLDOMImplementation2,
    IHTMLDialog,
    IHTMLDivPosition,
    IHTMLEditHost2,
    IHTMLEditHost,
    IHTMLElement6,
    IHTMLEmbedElement2,
    IHTMLFieldSetElement,
    IHTMLFontElement,
    IHTMLFontSizesCollection,
    IHTMLFrameSetElement,
    IHTMLHeadElement,
    IHTMLIFrameElement3,
    IHTMLImageElementFactory,
    IHTMLInputElement,
    IHTMLInputElement3,
    IHTMLLIElement,
    IHTMLLegendElement,
    IHTMLMapElement,
    IHTMLMetaElement,
    IHTMLMimeTypesCollection,
    IHTMLNextIdElement,
    IHTMLOMWindowServices,
    IHTMLObjectElement4,
    IHTMLOptionButtonElement,
    IHTMLPluginsCollection,
    IHTMLPopup,
    IHTMLSelectElement4,
    IHTMLSpanFlow,
    IHTMLStyleSheet3,
    IHTMLStyleSheetPagesCollection,
    IHTMLSubmitData,
    IHTMLTableCell,
    IHTMLTableCell2,
    IHTMLTableCol,
    IHTMLTableCol3,
    IHTMLTableRow2,
    IHTMLTableRow4,
    IHTMLTableSection2,
    IHTMLTxtRange,
    IHTMLWindow4,
    IHtmlDlgSafeHelper,
    IMarkupContainer,
    IOmNavigator,
    IRangeException,
    IRulesApplied,
    ISVGAnimatedLength,
    ISVGAnimatedRect,
    ISVGEllipseElement,
    ISVGNumberList,
    ISVGPathElement,
    ISVGPathSegArcAbs,
    ISVGPathSegCurvetoQuadraticAbs,
    ISVGPathSegLinetoHorizontalAbs,
    ISVGPathSegLinetoRel,
    ISVGTransform,
    ISVGTransformable,
    ISVGViewElement,
    ISVGZoomEvent,
    ISegmentListIterator,
    ISequenceNumber,
    ISurfacePresenter,
    ITemplatePrinter,
    ITemplatePrinter3,
    ITemplatePrinter2
)]
#[derive(Default)]
struct MsHtmlContractMock02 {
    invocations: AtomicUsize,
}

impl MsHtmlContractMock02_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl ICanvasPixelArray_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<u32>;);
}

impl IDispatch_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn GetTypeInfoCount(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn GetTypeInfo(&self, itinfo: u32, lcid: u32) -> windows_core::Result<ITypeInfo>;);
    impl_com_contract_result_method!(fn GetIDsOfNames(&self, riid: *const windows_core::GUID, rgsznames: *const windows_core::PCWSTR, cnames: u32, lcid: u32, rgdispid: *mut i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Invoke(&self, dispidmember: i32, riid: *const windows_core::GUID, lcid: u32, wflags: win32_contract_bindings::Windows::Win32::System::Com::DISPATCH_FLAGS, pdispparams: *const win32_contract_bindings::Windows::Win32::System::Com::DISPPARAMS, pvarresult: *mut win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pexcepinfo: *mut win32_contract_bindings::Windows::Win32::System::Com::EXCEPINFO, puargerr: *mut u32) -> windows_core::Result<()>;);
}

impl ICustomDoc_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SetUIHandler(&self, puihandler: windows_core::Ref<'_, IDocHostUIHandler>) -> windows_core::Result<()>;);
}

impl IDOMBeforeUnloadEvent_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SetreturnValue(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn returnValue(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IDOMEventRegistrationCallback_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn OnDOMEventListenerAdded(&self, pszeventtype: &windows_core::PCWSTR, phandler: windows_core::Ref<'_, IScriptEventHandler>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn OnDOMEventListenerRemoved(&self, ullcookie: u64) -> windows_core::Result<()>;);
}

impl IDOMProcessingInstruction_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn target(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdata(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IDOMStorageEvent_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn key(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn oldValue(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn newValue(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn url(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn storageArea(&self) -> windows_core::Result<IHTMLStorage>;);
    impl_com_contract_result_method!(fn initStorageEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, keyarg: &windows_core::BSTR, oldvaluearg: &windows_core::BSTR, newvaluearg: &windows_core::BSTR, urlarg: &windows_core::BSTR, storageareaarg: windows_core::Ref<'_, IHTMLStorage>) -> windows_core::Result<()>;);
}

impl IDOMWheelEvent_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn deltaX(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn deltaY(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn deltaZ(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn deltaMode(&self) -> windows_core::Result<u32>;);
    impl_com_contract_result_method!(fn initWheelEvent(&self, eventtype: &windows_core::BSTR, canbubble: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, cancelable: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, viewarg: windows_core::Ref<'_, IHTMLWindow2>, detailarg: i32, screenxarg: i32, screenyarg: i32, clientxarg: i32, clientyarg: i32, buttonarg: u16, relatedtargetarg: windows_core::Ref<'_, IEventTarget>, modifierslistarg: &windows_core::BSTR, deltax: i32, deltay: i32, deltaz: i32, deltamode: u32) -> windows_core::Result<()>;);
}

impl IDocHostUIHandler2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn GetOverrideKeyPath(&self, pchkey: *mut windows_core::PWSTR, dw: u32) -> windows_core::Result<()>;);
}

impl IDocHostUIHandler_Impl for MsHtmlContractMock02_Impl {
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

impl IDocumentSelector_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn querySelector(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn querySelectorAll(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLDOMChildrenCollection>;);
}

impl IElementBehaviorLayout2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn GetTextDescent(&self) -> windows_core::Result<i32>;);
}

impl IElementBehaviorSiteRender_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Invalidate(&self, prect: *const win32_contract_bindings::Windows::Win32::Foundation::RECT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvalidateRenderInfo(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InvalidateStyle(&self) -> windows_core::Result<()>;);
}

impl IElementNamespaceFactory2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn CreateWithImplementation(&self, pnamespace: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IElementNamespace>, bstrimplementation: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IElementNamespaceFactory_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Create(&self, pnamespace: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IElementNamespace>) -> windows_core::Result<()>;);
}

impl IEventTarget2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn GetRegisteredEventTypes(&self) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::System::Com::SAFEARRAY>;);
    impl_com_contract_result_method!(fn GetListenersForType(&self, pszeventtype: &windows_core::PCWSTR) -> windows_core::Result<*mut win32_contract_bindings::Windows::Win32::System::Com::SAFEARRAY>;);
    impl_com_contract_result_method!(fn RegisterForDOMEventListeners(&self, pcallback: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMEventRegistrationCallback>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn UnregisterForDOMEventListeners(&self, pcallback: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMEventRegistrationCallback>) -> windows_core::Result<()>;);
}

impl IHTCDescBehavior_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn urn(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLAppBehavior2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SetcontextMenu(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn contextMenu(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetinnerBorder(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn innerBorder(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setscroll(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scroll(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetscrollFlat(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scrollFlat(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setselection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn selection(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLAreasCollection2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn urns(&self, urn: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLAreasCollection4_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<IHTMLElement2>;);
    impl_com_contract_result_method!(fn namedItem(&self, name: &windows_core::BSTR) -> windows_core::Result<IHTMLElement2>;);
}

impl IHTMLAttributeCollection4_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn getNamedItemNS(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, bstrname: &windows_core::BSTR) -> windows_core::Result<IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn setNamedItemNS(&self, pnodein: windows_core::Ref<'_, IHTMLDOMAttribute2>) -> windows_core::Result<IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn removeNamedItemNS(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, bstrname: &windows_core::BSTR) -> windows_core::Result<IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn getNamedItem(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn setNamedItem(&self, pnodein: windows_core::Ref<'_, IHTMLDOMAttribute2>) -> windows_core::Result<IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn removeNamedItem(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
}

impl IHTMLBGsound_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setloop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#loop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setvolume(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn volume(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setbalance(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn balance(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLBodyElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setbackground(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn background(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbgProperties(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bgProperties(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetleftMargin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn leftMargin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SettopMargin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn topMargin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetrightMargin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rightMargin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetbottomMargin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bottomMargin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetnoWrap(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn noWrap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetbgColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bgColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Settext(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn text(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setlink(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn link(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetvLink(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vLink(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetaLink(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn aLink(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonunload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onunload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setscroll(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scroll(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonselect(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onselect(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonbeforeunload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeunload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn createTextRange(&self) -> windows_core::Result<IHTMLTxtRange>;);
}

impl IHTMLBodyElement5_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setonpopstate(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onpopstate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLCSSImportRule_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setmedia(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn media(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn styleSheet(&self) -> windows_core::Result<IHTMLStyleSheet>;);
}

impl IHTMLCSSMediaList_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SetmediaText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn mediaText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn appendMedium(&self, bstrmedium: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn deleteMedium(&self, bstrmedium: &windows_core::BSTR) -> windows_core::Result<()>;);
}

impl IHTMLCSSRule_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<u16>;);
    impl_com_contract_result_method!(fn SetcssText(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cssText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn parentRule(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLCSSRule>;);
    impl_com_contract_result_method!(fn parentStyleSheet(&self) -> windows_core::Result<IHTMLStyleSheet>;);
}

impl IHTMLCSSStyleDeclaration2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SetmsScrollChaining(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollChaining(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsContentZooming(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msContentZooming(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsContentZoomSnapType(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msContentZoomSnapType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsScrollRails(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollRails(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsContentZoomChaining(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msContentZoomChaining(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsScrollSnapType(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollSnapType(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsContentZoomLimit(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msContentZoomLimit(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsContentZoomSnap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msContentZoomSnap(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsContentZoomSnapPoints(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msContentZoomSnapPoints(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsContentZoomLimitMin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msContentZoomLimitMin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsContentZoomLimitMax(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msContentZoomLimitMax(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsScrollSnapX(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollSnapX(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsScrollSnapY(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollSnapY(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsScrollSnapPointsX(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollSnapPointsX(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsScrollSnapPointsY(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollSnapPointsY(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsGridColumn(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msGridColumn(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsGridColumnAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msGridColumnAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsGridColumns(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msGridColumns(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsGridColumnSpan(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msGridColumnSpan(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsGridRow(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msGridRow(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsGridRowAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msGridRowAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsGridRows(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msGridRows(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsGridRowSpan(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msGridRowSpan(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsWrapThrough(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msWrapThrough(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsWrapMargin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msWrapMargin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsWrapFlow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msWrapFlow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsAnimationName(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msAnimationName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsAnimationDuration(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msAnimationDuration(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsAnimationTimingFunction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msAnimationTimingFunction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsAnimationDelay(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msAnimationDelay(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsAnimationDirection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msAnimationDirection(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsAnimationPlayState(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msAnimationPlayState(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsAnimationIterationCount(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msAnimationIterationCount(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsAnimation(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msAnimation(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsAnimationFillMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msAnimationFillMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcolorInterpolationFilters(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn colorInterpolationFilters(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcolumnCount(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn columnCount(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetcolumnWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn columnWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetcolumnGap(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn columnGap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetcolumnFill(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn columnFill(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcolumnSpan(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn columnSpan(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcolumns(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn columns(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcolumnRule(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn columnRule(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcolumnRuleColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn columnRuleColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetcolumnRuleStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn columnRuleStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetcolumnRuleWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn columnRuleWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetbreakBefore(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn breakBefore(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbreakAfter(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn breakAfter(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbreakInside(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn breakInside(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetfloodColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn floodColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetfloodOpacity(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn floodOpacity(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetlightingColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lightingColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsScrollLimitXMin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollLimitXMin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsScrollLimitYMin(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollLimitYMin(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsScrollLimitXMax(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollLimitXMax(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsScrollLimitYMax(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollLimitYMax(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsScrollLimit(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollLimit(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettextShadow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn textShadow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlowFrom(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlowFrom(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlowInto(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlowInto(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsHyphens(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msHyphens(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsHyphenateLimitZone(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msHyphenateLimitZone(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsHyphenateLimitChars(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msHyphenateLimitChars(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsHyphenateLimitLines(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msHyphenateLimitLines(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsHighContrastAdjust(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msHighContrastAdjust(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetenableBackground(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn enableBackground(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFontFeatureSettings(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFontFeatureSettings(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsUserSelect(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msUserSelect(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsOverflowStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msOverflowStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTransformStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTransformStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsBackfaceVisibility(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msBackfaceVisibility(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsPerspective(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msPerspective(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsPerspectiveOrigin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msPerspectiveOrigin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTransitionProperty(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTransitionProperty(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTransitionDuration(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTransitionDuration(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTransitionTimingFunction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTransitionTimingFunction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTransitionDelay(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTransitionDelay(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTransition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTransition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTouchAction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTouchAction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsScrollTranslation(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msScrollTranslation(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlex(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlex(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlexPositive(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexPositive(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsFlexNegative(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexNegative(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsFlexPreferredSize(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexPreferredSize(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsFlexFlow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexFlow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlexDirection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexDirection(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlexWrap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexWrap(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlexAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlexItemAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexItemAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlexPack(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexPack(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlexLinePack(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexLinePack(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsFlexOrder(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msFlexOrder(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetmsTouchSelect(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTouchSelect(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settransform(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn transform(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettransformOrigin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn transformOrigin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettransformStyle(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn transformStyle(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbackfaceVisibility(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn backfaceVisibility(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setperspective(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn perspective(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetperspectiveOrigin(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn perspectiveOrigin(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettransitionProperty(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn transitionProperty(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettransitionDuration(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn transitionDuration(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettransitionTimingFunction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn transitionTimingFunction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettransitionDelay(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn transitionDelay(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settransition(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn transition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetfontFeatureSettings(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn fontFeatureSettings(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetanimationName(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animationName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetanimationDuration(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animationDuration(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetanimationTimingFunction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animationTimingFunction(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetanimationDelay(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animationDelay(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetanimationDirection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animationDirection(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetanimationPlayState(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animationPlayState(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetanimationIterationCount(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animationIterationCount(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setanimation(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animation(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetanimationFillMode(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animationFillMode(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLCSSStyleDeclaration3_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setflex(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn flex(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetflexDirection(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn flexDirection(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetflexWrap(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn flexWrap(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetflexFlow(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn flexFlow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetflexGrow(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn flexGrow(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetflexShrink(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn flexShrink(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetflexBasis(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn flexBasis(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetjustifyContent(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn justifyContent(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetalignItems(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn alignItems(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetalignSelf(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn alignSelf(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetalignContent(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn alignContent(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderImage(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderImage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderImageSource(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderImageSource(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderImageSlice(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderImageSlice(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderImageWidth(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderImageWidth(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderImageOutset(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderImageOutset(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderImageRepeat(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderImageRepeat(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsImeAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msImeAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetmsTextCombineHorizontal(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn msTextCombineHorizontal(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SettouchAction(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn touchAction(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLCaret_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn MoveCaretToPointer(&self, pdisppointer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>, fscrollintoview: windows_core::BOOL, edir: win32_contract_bindings::Windows::Win32::Web::MsHtml::CARET_DIRECTION) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveCaretToPointerEx(&self, pdisppointer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>, fvisible: windows_core::BOOL, fscrollintoview: windows_core::BOOL, edir: win32_contract_bindings::Windows::Win32::Web::MsHtml::CARET_DIRECTION) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveMarkupPointerToCaret(&self, pimarkuppointer: windows_core::Ref<'_, IMarkupPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn MoveDisplayPointerToCaret(&self, pdisppointer: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDisplayPointer>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsVisible(&self) -> windows_core::Result<windows_core::BOOL>;);
    impl_com_contract_result_method!(fn Show(&self, fscrollintoview: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Hide(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn InsertText(&self, ptext: &windows_core::PCWSTR, llen: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ScrollIntoView(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetLocation(&self, ppoint: *mut win32_contract_bindings::Windows::Win32::Foundation::POINT, ftranslate: windows_core::BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetCaretDirection(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::CARET_DIRECTION>;);
    impl_com_contract_result_method!(fn SetCaretDirection(&self, edir: win32_contract_bindings::Windows::Win32::Web::MsHtml::CARET_DIRECTION) -> windows_core::Result<()>;);
}

impl IHTMLControlRange_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn select(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn add(&self, item: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLControlElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn remove(&self, index: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn scrollIntoView(&self, varargstart: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn queryCommandSupported(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandEnabled(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandState(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandIndeterm(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandText(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn queryCommandValue(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn execCommand(&self, cmdid: &windows_core::BSTR, showui: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, value: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn execCommandShowHelp(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn commonParentElement(&self) -> windows_core::Result<IHTMLElement>;);
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
}

impl IHTMLControlRange2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn addElement(&self, item: windows_core::Ref<'_, IHTMLElement>) -> windows_core::Result<()>;);
}

impl IHTMLCurrentStyle2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn layoutFlow(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn wordWrap(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn textUnderlinePosition(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn hasLayout(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn scrollbarBaseColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn scrollbarFaceColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn scrollbar3dLightColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn scrollbarShadowColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn scrollbarHighlightColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn scrollbarDarkShadowColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn scrollbarArrowColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn scrollbarTrackColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn writingMode(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn zoom(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn filter(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn textAlignLast(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn textKashidaSpace(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn isBlock(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDOMImplementation2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn createDocumentType(&self, bstrqualifiedname: &windows_core::BSTR, pvarpublicid: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pvarsystemid: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMDocumentType>;);
    impl_com_contract_result_method!(fn createDocument(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pvartagname: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, pdocumenttype: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IDOMDocumentType>) -> windows_core::Result<IHTMLDocument7>;);
    impl_com_contract_result_method!(fn createHTMLDocument(&self, bstrtitle: &windows_core::BSTR) -> windows_core::Result<IHTMLDocument7>;);
    impl_com_contract_result_method!(fn hasFeature(&self, bstrfeature: &windows_core::BSTR, version: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLDialog_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SetdialogTop(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dialogTop(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetdialogLeft(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dialogLeft(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetdialogWidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dialogWidth(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetdialogHeight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dialogHeight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn dialogArguments(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn menuArguments(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetreturnValue(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn returnValue(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn close(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLDivPosition_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLEditHost2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn PreDrag(&self) -> windows_core::Result<()>;);
}

impl IHTMLEditHost_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SnapRect(&self, pielement: windows_core::Ref<'_, IHTMLElement>, prcnew: *mut win32_contract_bindings::Windows::Win32::Foundation::RECT, ehandle: win32_contract_bindings::Windows::Win32::Web::MsHtml::ELEMENT_CORNER) -> windows_core::Result<()>;);
}

impl IHTMLElement6_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn getAttributeNS(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, strattributename: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn setAttributeNS(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, strattributename: &windows_core::BSTR, pvarattributevalue: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn removeAttributeNS(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, strattributename: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getAttributeNodeNS(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, bstrname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn setAttributeNodeNS(&self, pattr: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn hasAttributeNS(&self, pvarns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn getAttribute(&self, strattributename: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn setAttribute(&self, strattributename: &windows_core::BSTR, pvarattributevalue: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn removeAttribute(&self, strattributename: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getAttributeNode(&self, strattributename: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn setAttributeNode(&self, pattr: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn removeAttributeNode(&self, pattr: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDOMAttribute2>;);
    impl_com_contract_result_method!(fn hasAttribute(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn getElementsByTagNameNS(&self, varns: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, bstrlocalname: &windows_core::BSTR) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn tagName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn nodeName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn getElementsByClassName(&self, v: &windows_core::BSTR) -> windows_core::Result<IHTMLElementCollection>;);
    impl_com_contract_result_method!(fn msMatchesSelector(&self, v: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setonabort(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onabort(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncanplay(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncanplay(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setoncanplaythrough(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn oncanplaythrough(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setondurationchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ondurationchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonemptied(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onemptied(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonended(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onended(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonerror(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onerror(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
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
    impl_com_contract_result_method!(fn hasAttributes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLEmbedElement2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn pluginspage(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLFieldSetElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLFontElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setcolor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn color(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setface(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn face(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setsize(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn size(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLFontSizesCollection_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown>;);
    impl_com_contract_result_method!(fn forFont(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<i32>;);
}

impl IHTMLFrameSetElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setrows(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rows(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcols(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cols(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setborder(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn border(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetframeBorder(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frameBorder(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetframeSpacing(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frameSpacing(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setonload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonunload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onunload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setonbeforeunload(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onbeforeunload(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLHeadElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setprofile(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn profile(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLIFrameElement3_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn contentDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetlongDesc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn longDesc(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetframeBorder(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn frameBorder(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLImageElementFactory_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn create(&self, width: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT, height: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IHTMLImgElement>;);
}

impl IHTMLInputElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setstatus(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn status(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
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
    impl_com_contract_result_method!(fn SetdefaultValue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defaultValue(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetreadOnly(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn readOnly(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn createTextRange(&self) -> windows_core::Result<IHTMLTxtRange>;);
    impl_com_contract_result_method!(fn Setindeterminate(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn indeterminate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetdefaultChecked(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defaultChecked(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setchecked(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn checked(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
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
    impl_com_contract_result_method!(fn Setwidth(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setstart(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn start(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLInputElement3_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn src(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setlowsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn lowsrc(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvrml(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vrml(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdynsrc(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn dynsrc(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLLIElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Settype(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setvalue(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<i32>;);
}

impl IHTMLLegendElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLMapElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn areas(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLAreasCollection>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLMetaElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SethttpEquiv(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn httpEquiv(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcontent(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn content(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Seturl(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn url(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setcharset(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn charset(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLMimeTypesCollection_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
}

impl IHTMLNextIdElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setn(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn n(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLOMWindowServices_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn moveTo(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn moveBy(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn resizeTo(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn resizeBy(&self, x: i32, y: i32) -> windows_core::Result<()>;);
}

impl IHTMLObjectElement4_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn contentDocument(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn SetcodeBase(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn codeBase(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setdata(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn data(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLOptionButtonElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setvalue(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn value(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setname(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn name(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setchecked(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn checked(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn SetdefaultChecked(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn defaultChecked(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setonchange(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn onchange(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setdisabled(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn disabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setstatus(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn status(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setindeterminate(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn indeterminate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn form(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFormElement>;);
}

impl IHTMLPluginsCollection_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn refresh(&self, reload: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
}

impl IHTMLPopup_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn show(&self, x: i32, y: i32, w: i32, h: i32, pelement: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn hide(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn document(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument>;);
    impl_com_contract_result_method!(fn isOpen(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLSelectElement4_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn namedItem(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLSpanFlow_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLStyleSheet3_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Sethref(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn href(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn isAlternate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn isPrefAlternate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLStyleSheetPagesCollection_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn length(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn item(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStyleSheetPage>;);
}

impl IHTMLSubmitData_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn appendNameValuePair(&self, name: &windows_core::BSTR, value: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn appendNameFilePair(&self, name: &windows_core::BSTR, filename: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn appendItemSeparator(&self) -> windows_core::Result<()>;);
}

impl IHTMLTableCell_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SetrowSpan(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rowSpan(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn SetcolSpan(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn colSpan(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetvAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetbgColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn bgColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetnoWrap(&self, v: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn noWrap(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn Setbackground(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn background(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetborderColor(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColor(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderColorLight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColorLight(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn SetborderColorDark(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn borderColorDark(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setheight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn cellIndex(&self) -> windows_core::Result<i32>;);
}

impl IHTMLTableCell2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setabbr(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn abbr(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setaxis(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn axis(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ch(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetchOff(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn chOff(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setheaders(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn headers(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Setscope(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn scope(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLTableCol_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setspan(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn span(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn Setwidth(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn width(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Setalign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn align(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetvAlign(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn vAlign(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLTableCol3_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ch(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetchOff(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn chOff(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IHTMLTableRow2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setheight(&self, v: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn height(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
}

impl IHTMLTableRow4_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setch(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ch(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn SetchOff(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn chOff(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn insertCell(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn deleteCell(&self, index: i32) -> windows_core::Result<()>;);
}

impl IHTMLTableSection2_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn moveRow(&self, indexfrom: i32, indexto: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IHTMLTxtRange_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn htmlText(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn Settext(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn text(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn parentElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn duplicate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLTxtRange>;);
    impl_com_contract_result_method!(fn inRange(&self, range: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLTxtRange>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn isEqual(&self, range: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLTxtRange>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn scrollIntoView(&self, fstart: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn collapse(&self, start: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn expand(&self, unit: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn r#move(&self, unit: &windows_core::BSTR, count: i32) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn moveStart(&self, unit: &windows_core::BSTR, count: i32) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn moveEnd(&self, unit: &windows_core::BSTR, count: i32) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn select(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pasteHTML(&self, html: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn moveToElementText(&self, element: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setEndPoint(&self, how: &windows_core::BSTR, sourcerange: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLTxtRange>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn compareEndPoints(&self, how: &windows_core::BSTR, sourcerange: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLTxtRange>) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn findText(&self, string: &windows_core::BSTR, count: i32, flags: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn moveToPoint(&self, x: i32, y: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn getBookmark(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn moveToBookmark(&self, bookmark: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandSupported(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandEnabled(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandState(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandIndeterm(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn queryCommandText(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn queryCommandValue(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn execCommand(&self, cmdid: &windows_core::BSTR, showui: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, value: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn execCommandShowHelp(&self, cmdid: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl IHTMLWindow4_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn createPopup(&self, varargin: *const win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn frameElement(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLFrameBase>;);
}

impl IHtmlDlgSafeHelper_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn choosecolordlg(&self, initcolor: &win32_contract_bindings::Windows::Win32::System::Variant::VARIANT) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn getCharset(&self, fontname: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn Fonts(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
    impl_com_contract_result_method!(fn BlockFormats(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Com::IDispatch>;);
}

impl IMarkupContainer_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn OwningDoc(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLDocument2>;);
}

impl IOmNavigator_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn appCodeName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn appName(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn appVersion(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn userAgent(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn javaEnabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn taintEnabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn mimeTypes(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLMimeTypesCollection>;);
    impl_com_contract_result_method!(fn plugins(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLPluginsCollection>;);
    impl_com_contract_result_method!(fn cookieEnabled(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn opsProfile(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLOpsProfile>;);
    impl_com_contract_result_method!(fn toString(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn cpuClass(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn systemLanguage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn browserLanguage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn userLanguage(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn platform(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn appMinorVersion(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn connectionSpeed(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn onLine(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn userProfile(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLOpsProfile>;);
}

impl IRangeException_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setcode(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn code(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn message(&self) -> windows_core::Result<windows_core::BSTR>;);
}

impl IRulesApplied_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn element(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLElement>;);
    impl_com_contract_result_method!(fn inlineStyles(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStyle>;);
    impl_com_contract_result_method!(fn appliedRules(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::IHTMLStyleSheetRulesAppliedCollection>;);
    impl_com_contract_result_method!(fn propertyIsInline(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn propertyIsInheritable(&self, name: &windows_core::BSTR) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn hasInheritableProperty(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl ISVGAnimatedLength_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn putref_baseVal(&self, v: windows_core::Ref<'_, ISVGLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<ISVGLength>;);
    impl_com_contract_result_method!(fn putref_animVal(&self, v: windows_core::Ref<'_, ISVGLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<ISVGLength>;);
}

impl ISVGAnimatedRect_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn putref_baseVal(&self, v: windows_core::Ref<'_, ISVGRect>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn baseVal(&self) -> windows_core::Result<ISVGRect>;);
    impl_com_contract_result_method!(fn putref_animVal(&self, v: windows_core::Ref<'_, ISVGRect>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn animVal(&self) -> windows_core::Result<ISVGRect>;);
}

impl ISVGEllipseElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn putref_cx(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cx(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_cy(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn cy(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_rx(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn rx(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
    impl_com_contract_result_method!(fn putref_ry(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn ry(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedLength>;);
}

impl ISVGNumberList_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SetnumberOfItems(&self, v: i32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn numberOfItems(&self) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn clear(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn initialize(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>;);
    impl_com_contract_result_method!(fn getItem(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>;);
    impl_com_contract_result_method!(fn insertItemBefore(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>;);
    impl_com_contract_result_method!(fn replaceItem(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>;);
    impl_com_contract_result_method!(fn removeItem(&self, index: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>;);
    impl_com_contract_result_method!(fn appendItem(&self, newitem: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGNumber>;);
}

impl ISVGPathElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn putref_pathLength(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedNumber>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn pathLength(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedNumber>;);
    impl_com_contract_result_method!(fn getTotalLength(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn getPointAtLength(&self, fltdistance: f32) -> windows_core::Result<ISVGPoint>;);
    impl_com_contract_result_method!(fn getPathSegAtLength(&self, fltdistance: f32) -> windows_core::Result<i32>;);
    impl_com_contract_result_method!(fn createSVGPathSegClosePath(&self) -> windows_core::Result<ISVGPathSegClosePath>;);
    impl_com_contract_result_method!(fn createSVGPathSegMovetoAbs(&self, x: f32, y: f32) -> windows_core::Result<ISVGPathSegMovetoAbs>;);
    impl_com_contract_result_method!(fn createSVGPathSegMovetoRel(&self, x: f32, y: f32) -> windows_core::Result<ISVGPathSegMovetoRel>;);
    impl_com_contract_result_method!(fn createSVGPathSegLinetoAbs(&self, x: f32, y: f32) -> windows_core::Result<ISVGPathSegLinetoAbs>;);
    impl_com_contract_result_method!(fn createSVGPathSegLinetoRel(&self, x: f32, y: f32) -> windows_core::Result<ISVGPathSegLinetoRel>;);
    impl_com_contract_result_method!(fn createSVGPathSegCurvetoCubicAbs(&self, x: f32, y: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> windows_core::Result<ISVGPathSegCurvetoCubicAbs>;);
    impl_com_contract_result_method!(fn createSVGPathSegCurvetoCubicRel(&self, x: f32, y: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> windows_core::Result<ISVGPathSegCurvetoCubicRel>;);
    impl_com_contract_result_method!(fn createSVGPathSegCurvetoQuadraticAbs(&self, x: f32, y: f32, x1: f32, y1: f32) -> windows_core::Result<ISVGPathSegCurvetoQuadraticAbs>;);
    impl_com_contract_result_method!(fn createSVGPathSegCurvetoQuadraticRel(&self, x: f32, y: f32, x1: f32, y1: f32) -> windows_core::Result<ISVGPathSegCurvetoQuadraticRel>;);
    impl_com_contract_result_method!(fn createSVGPathSegArcAbs(&self, x: f32, y: f32, r1: f32, r2: f32, angle: f32, largearcflag: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, sweepflag: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<ISVGPathSegArcAbs>;);
    impl_com_contract_result_method!(fn createSVGPathSegArcRel(&self, x: f32, y: f32, r1: f32, r2: f32, angle: f32, largearcflag: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL, sweepflag: win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<ISVGPathSegArcRel>;);
    impl_com_contract_result_method!(fn createSVGPathSegLinetoHorizontalAbs(&self, x: f32) -> windows_core::Result<ISVGPathSegLinetoHorizontalAbs>;);
    impl_com_contract_result_method!(fn createSVGPathSegLinetoHorizontalRel(&self, x: f32) -> windows_core::Result<ISVGPathSegLinetoHorizontalRel>;);
    impl_com_contract_result_method!(fn createSVGPathSegLinetoVerticalAbs(&self, y: f32) -> windows_core::Result<ISVGPathSegLinetoVerticalAbs>;);
    impl_com_contract_result_method!(fn createSVGPathSegLinetoVerticalRel(&self, y: f32) -> windows_core::Result<ISVGPathSegLinetoVerticalRel>;);
    impl_com_contract_result_method!(fn createSVGPathSegCurvetoCubicSmoothAbs(&self, x: f32, y: f32, x2: f32, y2: f32) -> windows_core::Result<ISVGPathSegCurvetoCubicSmoothAbs>;);
    impl_com_contract_result_method!(fn createSVGPathSegCurvetoCubicSmoothRel(&self, x: f32, y: f32, x2: f32, y2: f32) -> windows_core::Result<ISVGPathSegCurvetoCubicSmoothRel>;);
    impl_com_contract_result_method!(fn createSVGPathSegCurvetoQuadraticSmoothAbs(&self, x: f32, y: f32) -> windows_core::Result<ISVGPathSegCurvetoQuadraticSmoothAbs>;);
    impl_com_contract_result_method!(fn createSVGPathSegCurvetoQuadraticSmoothRel(&self, x: f32, y: f32) -> windows_core::Result<ISVGPathSegCurvetoQuadraticSmoothRel>;);
}

impl ISVGPathSegArcAbs_Impl for MsHtmlContractMock02_Impl {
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

impl ISVGPathSegCurvetoQuadraticAbs_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Setx1(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x1(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety1(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y1(&self) -> windows_core::Result<f32>;);
}

impl ISVGPathSegLinetoHorizontalAbs_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
}

impl ISVGPathSegLinetoRel_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Setx(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn x(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn Sety(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn y(&self) -> windows_core::Result<f32>;);
}

impl ISVGTransform_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Settype(&self, v: i16) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn r#type(&self) -> windows_core::Result<i16>;);
    impl_com_contract_result_method!(fn putref_matrix(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn matrix(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>;);
    impl_com_contract_result_method!(fn Setangle(&self, v: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn angle(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn setMatrix(&self, matrix: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGMatrix>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setTranslate(&self, tx: f32, ty: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setScale(&self, sx: f32, sy: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setRotate(&self, angle: f32, cx: f32, cy: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setSkewX(&self, angle: f32) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn setSkewY(&self, angle: f32) -> windows_core::Result<()>;);
}

impl ISVGTransformable_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn transform(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGAnimatedTransformList>;);
}

impl ISVGViewElement_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn putref_viewTarget(&self, v: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGStringList>) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn viewTarget(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGStringList>;);
}

impl ISVGZoomEvent_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn zoomRectScreen(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGRect>;);
    impl_com_contract_result_method!(fn previousScale(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn previousTranslate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
    impl_com_contract_result_method!(fn newScale(&self) -> windows_core::Result<f32>;);
    impl_com_contract_result_method!(fn newTranslate(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISVGPoint>;);
}

impl ISegmentListIterator_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Current(&self) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Web::MsHtml::ISegment>;);
    impl_com_contract_result_method!(fn First(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsDone(&self) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn Advance(&self) -> windows_core::Result<()>;);
}

impl ISequenceNumber_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn GetSequenceNumber(&self, ncurrent: i32) -> windows_core::Result<i32>;);
}

impl ISurfacePresenter_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn Present(&self, ubuffer: u32, pdirty: *const win32_contract_bindings::Windows::Win32::Foundation::RECT) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn GetBuffer(&self, backbufferindex: u32, riid: *const windows_core::GUID, ppbuffer: *mut *mut core::ffi::c_void) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn IsCurrent(&self) -> windows_core::Result<windows_core::BOOL>;);
}

impl ITemplatePrinter_Impl for MsHtmlContractMock02_Impl {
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

impl ITemplatePrinter3_Impl for MsHtmlContractMock02_Impl {
    impl_com_contract_result_method!(fn SetheaderFooterFont(&self, v: &windows_core::BSTR) -> windows_core::Result<()>;);
    impl_com_contract_result_method!(fn headerFooterFont(&self) -> windows_core::Result<windows_core::BSTR>;);
    impl_com_contract_result_method!(fn getPageMarginTop(&self, pagerule: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, pagewidth: i32, pageheight: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn getPageMarginRight(&self, pagerule: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, pagewidth: i32, pageheight: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn getPageMarginBottom(&self, pagerule: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, pagewidth: i32, pageheight: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn getPageMarginLeft(&self, pagerule: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>, pagewidth: i32, pageheight: i32) -> windows_core::Result<win32_contract_bindings::Windows::Win32::System::Variant::VARIANT>;);
    impl_com_contract_result_method!(fn getPageMarginTopImportant(&self, pagerule: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn getPageMarginRightImportant(&self, pagerule: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn getPageMarginBottomImportant(&self, pagerule: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
    impl_com_contract_result_method!(fn getPageMarginLeftImportant(&self, pagerule: windows_core::Ref<'_, win32_contract_bindings::Windows::Win32::System::Com::IDispatch>) -> windows_core::Result<win32_contract_bindings::Windows::Win32::Foundation::VARIANT_BOOL>;);
}

impl ITemplatePrinter2_Impl for MsHtmlContractMock02_Impl {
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

#[test]
fn mshtml_com_contract_vtables_dispatch_all_methods_02() {
    let object = ComObject::new(MsHtmlContractMock02::default());
    unsafe {
        {
            let interface = object.as_interface::<ICanvasPixelArray>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICustomDoc>();
            let _ = (interface.vtable().SetUIHandler)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMBeforeUnloadEvent>();
            let _ = (interface.vtable().SetreturnValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().returnValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMEventRegistrationCallback>();
            let _ = (interface.vtable().OnDOMEventListenerAdded)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDOMEventListenerRemoved)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMProcessingInstruction>();
            let _ = (interface.vtable().target)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMStorageEvent>();
            let _ = (interface.vtable().key)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oldValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().newValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().storageArea)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initStorageEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDOMWheelEvent>();
            let _ = (interface.vtable().deltaX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deltaY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deltaZ)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deltaMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().initWheelEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDocHostUIHandler2>();
            let _ = (interface.vtable().GetOverrideKeyPath)(interface.as_raw(), Default::default(), Default::default());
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
            let interface = object.as_interface::<IDocumentSelector>();
            let _ = (interface.vtable().querySelector)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().querySelectorAll)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorLayout2>();
            let _ = (interface.vtable().GetTextDescent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementBehaviorSiteRender>();
            let _ = (interface.vtable().Invalidate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvalidateRenderInfo)(interface.as_raw());
            let _ = (interface.vtable().InvalidateStyle)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IElementNamespaceFactory2>();
            let _ = (interface.vtable().CreateWithImplementation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IElementNamespaceFactory>();
            let _ = (interface.vtable().Create)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEventTarget2>();
            let _ = (interface.vtable().GetRegisteredEventTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetListenersForType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterForDOMEventListeners)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnregisterForDOMEventListeners)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTCDescBehavior>();
            let _ = (interface.vtable().urn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAppBehavior2>();
            let _ = (interface.vtable().SetcontextMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contextMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetinnerBorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().innerBorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setscroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetscrollFlat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollFlat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setselection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().selection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAreasCollection2>();
            let _ = (interface.vtable().urns)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAreasCollection4>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().namedItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLAttributeCollection4>();
            let _ = (interface.vtable().getNamedItemNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().setNamedItemNS)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeNamedItemNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBGsound>();
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setloop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#loop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvolume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().volume)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbalance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().balance)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBodyElement>();
            let _ = (interface.vtable().Setbackground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().background)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbgProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bgProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetleftMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().leftMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettopMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().topMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetrightMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rightMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbottomMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bottomMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnoWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().noWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setlink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().link)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetaLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().aLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setscroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforeunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createTextRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLBodyElement5>();
            let _ = (interface.vtable().Setonpopstate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onpopstate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCSSImportRule>();
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setmedia)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().media)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().styleSheet)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCSSMediaList>();
            let _ = (interface.vtable().SetmediaText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mediaText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().appendMedium)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().deleteMedium)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCSSRule>();
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcssText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cssText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentStyleSheet)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCSSStyleDeclaration2>();
            let _ = (interface.vtable().SetmsScrollChaining)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollChaining)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsContentZooming)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msContentZooming)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsContentZoomSnapType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msContentZoomSnapType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollRails)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollRails)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsContentZoomChaining)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msContentZoomChaining)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollSnapType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollSnapType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsContentZoomLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msContentZoomLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsContentZoomSnap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msContentZoomSnap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsContentZoomSnapPoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msContentZoomSnapPoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsContentZoomLimitMin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msContentZoomLimitMin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsContentZoomLimitMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msContentZoomLimitMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollSnapX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollSnapX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollSnapY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollSnapY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollSnapPointsX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollSnapPointsX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollSnapPointsY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollSnapPointsY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsGridColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msGridColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsGridColumnAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msGridColumnAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsGridColumns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msGridColumns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsGridColumnSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msGridColumnSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsGridRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msGridRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsGridRowAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msGridRowAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsGridRows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msGridRows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsGridRowSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msGridRowSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsWrapThrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msWrapThrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsWrapMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msWrapMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsWrapFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msWrapFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsAnimationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msAnimationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsAnimationDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msAnimationDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsAnimationTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msAnimationTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsAnimationDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msAnimationDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsAnimationDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msAnimationDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsAnimationPlayState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msAnimationPlayState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsAnimationIterationCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msAnimationIterationCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsAnimation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msAnimation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsAnimationFillMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msAnimationFillMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolorInterpolationFilters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().colorInterpolationFilters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolumnCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().columnCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolumnWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().columnWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolumnGap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().columnGap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolumnFill)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().columnFill)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolumnSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().columnSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcolumns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().columns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolumnRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().columnRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolumnRuleColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().columnRuleColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolumnRuleStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().columnRuleStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolumnRuleWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().columnRuleWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbreakBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().breakBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbreakAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().breakAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbreakInside)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().breakInside)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfloodColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().floodColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfloodOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().floodOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlightingColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lightingColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollLimitXMin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollLimitXMin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollLimitYMin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollLimitYMin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollLimitXMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollLimitXMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollLimitYMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollLimitYMax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettextShadow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textShadow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlowFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlowFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlowInto)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlowInto)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsHyphens)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msHyphens)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsHyphenateLimitZone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msHyphenateLimitZone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsHyphenateLimitChars)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msHyphenateLimitChars)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsHyphenateLimitLines)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msHyphenateLimitLines)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsHighContrastAdjust)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msHighContrastAdjust)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetenableBackground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().enableBackground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFontFeatureSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFontFeatureSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsUserSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msUserSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsOverflowStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msOverflowStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTransformStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTransformStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsBackfaceVisibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msBackfaceVisibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsPerspective)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msPerspective)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsPerspectiveOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msPerspectiveOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTransitionProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTransitionProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTransitionDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTransitionDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTransitionTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTransitionTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTransitionDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTransitionDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTransition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTransition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTouchAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTouchAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsScrollTranslation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msScrollTranslation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexPositive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexPositive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexNegative)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexNegative)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexPreferredSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexPreferredSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexItemAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexItemAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexPack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexPack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexLinePack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexLinePack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsFlexOrder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msFlexOrder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTouchSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTouchSelect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettransformOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transformOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettransformStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transformStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbackfaceVisibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().backfaceVisibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setperspective)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().perspective)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetperspectiveOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().perspectiveOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettransitionProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transitionProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettransitionDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transitionDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettransitionTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transitionTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettransitionDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transitionDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settransition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetfontFeatureSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fontFeatureSettings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animationName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimationDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animationDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimationTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animationTimingFunction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimationDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animationDelay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimationDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animationDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimationPlayState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animationPlayState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimationIterationCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animationIterationCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setanimation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetanimationFillMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animationFillMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCSSStyleDeclaration3>();
            let _ = (interface.vtable().Setflex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().flex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetflexDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().flexDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetflexWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().flexWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetflexFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().flexFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetflexGrow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().flexGrow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetflexShrink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().flexShrink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetflexBasis)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().flexBasis)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetjustifyContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().justifyContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetalignItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().alignItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetalignSelf)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().alignSelf)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetalignContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().alignContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderImageSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderImageSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderImageSlice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderImageSlice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderImageWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderImageWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderImageOutset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderImageOutset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderImageRepeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderImageRepeat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsImeAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msImeAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmsTextCombineHorizontal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().msTextCombineHorizontal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettouchAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().touchAction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCaret>();
            let _ = (interface.vtable().MoveCaretToPointer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveCaretToPointerEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveMarkupPointerToCaret)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveDisplayPointerToCaret)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Hide)(interface.as_raw());
            let _ = (interface.vtable().InsertText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ScrollIntoView)(interface.as_raw());
            let _ = (interface.vtable().GetLocation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCaretDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCaretDirection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLControlRange>();
            let _ = (interface.vtable().select)(interface.as_raw());
            let _ = (interface.vtable().add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().scrollIntoView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().queryCommandSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandEnabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandIndeterm)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().execCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().execCommandShowHelp)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().commonParentElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLControlRange2>();
            let _ = (interface.vtable().addElement)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLCurrentStyle2>();
            let _ = (interface.vtable().layoutFlow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().wordWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textUnderlinePosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hasLayout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarBaseColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarFaceColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbar3dLightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarShadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarHighlightColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarDarkShadowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarArrowColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scrollbarTrackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().writingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().zoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().filter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textAlignLast)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().textKashidaSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isBlock)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDOMImplementation2>();
            let _ = (interface.vtable().createDocumentType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createDocument)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createHTMLDocument)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().hasFeature)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDialog>();
            let _ = (interface.vtable().SetdialogTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dialogTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdialogLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dialogLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdialogWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dialogWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdialogHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dialogHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dialogArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().menuArguments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetreturnValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().returnValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().close)(interface.as_raw());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLDivPosition>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEditHost2>();
            let _ = (interface.vtable().PreDrag)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTMLEditHost>();
            let _ = (interface.vtable().SnapRect)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLElement6>();
            let _ = (interface.vtable().getAttributeNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttributeNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttributeNS)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getAttributeNodeNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttributeNodeNS)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().hasAttributeNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().hasAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getElementsByTagNameNS)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().tagName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nodeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getElementsByClassName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().msMatchesSelector)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Setonabort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onabort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncanplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncanplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoncanplaythrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().oncanplaythrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondurationchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ondurationchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonemptied)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onemptied)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonended)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onended)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonerror)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onerror)(interface.as_raw(), Default::default());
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
            let _ = (interface.vtable().hasAttributes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLEmbedElement2>();
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pluginspage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFieldSetElement>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFontElement>();
            let _ = (interface.vtable().Setcolor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().color)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().face)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().size)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFontSizesCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().forFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLFrameSetElement>();
            let _ = (interface.vtable().Setrows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cols)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setborder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().border)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetframeBorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frameBorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetframeSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frameSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonbeforeunload)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onbeforeunload)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLHeadElement>();
            let _ = (interface.vtable().Setprofile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().profile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLIFrameElement3>();
            let _ = (interface.vtable().contentDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetlongDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().longDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetframeBorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().frameBorder)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLImageElementFactory>();
            let _ = (interface.vtable().create)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLInputElement>();
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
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
            let _ = (interface.vtable().Setsize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetmaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().select)(interface.as_raw());
            let _ = (interface.vtable().Setonchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetreadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createTextRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setindeterminate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().indeterminate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultChecked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultChecked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setchecked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().checked)(interface.as_raw(), Default::default());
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
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().start)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLInputElement3>();
            let _ = (interface.vtable().Setsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().src)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setlowsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lowsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvrml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vrml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdynsrc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dynsrc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLLIElement>();
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLLegendElement>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMapElement>();
            let _ = (interface.vtable().areas)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMetaElement>();
            let _ = (interface.vtable().SethttpEquiv)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().httpEquiv)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcontent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().content)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Seturl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().charset)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLMimeTypesCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLNextIdElement>();
            let _ = (interface.vtable().Setn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().n)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLOMWindowServices>();
            let _ = (interface.vtable().moveTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().moveBy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().resizeTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().resizeBy)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLObjectElement4>();
            let _ = (interface.vtable().contentDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcodeBase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().codeBase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLOptionButtonElement>();
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setname)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setchecked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().checked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdefaultChecked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultChecked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onchange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setindeterminate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().indeterminate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().form)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPluginsCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().refresh)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLPopup>();
            let _ = (interface.vtable().show)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().hide)(interface.as_raw());
            let _ = (interface.vtable().document)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isOpen)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSelectElement4>();
            let _ = (interface.vtable().namedItem)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSpanFlow>();
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheet3>();
            let _ = (interface.vtable().Sethref)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().href)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isAlternate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isPrefAlternate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLStyleSheetPagesCollection>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLSubmitData>();
            let _ = (interface.vtable().appendNameValuePair)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().appendNameFilePair)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().appendItemSeparator)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHTMLTableCell>();
            let _ = (interface.vtable().SetrowSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rowSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetcolSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().colSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().bgColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnoWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().noWrap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setbackground)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().background)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColorLight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColorLight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetborderColorDark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().borderColorDark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cellIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableCell2>();
            let _ = (interface.vtable().Setabbr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().abbr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setaxis)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().axis)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetchOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().chOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setheaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().headers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setscope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scope)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableCol>();
            let _ = (interface.vtable().Setspan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().span)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setwidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setalign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().align)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvAlign)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().vAlign)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableCol3>();
            let _ = (interface.vtable().Setch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetchOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().chOff)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableRow2>();
            let _ = (interface.vtable().Setheight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().height)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableRow4>();
            let _ = (interface.vtable().Setch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetchOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().chOff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertCell)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteCell)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTableSection2>();
            let _ = (interface.vtable().moveRow)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLTxtRange>();
            let _ = (interface.vtable().htmlText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().duplicate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().inRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().isEqual)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().scrollIntoView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().collapse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().expand)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().r#move)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().moveStart)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().moveEnd)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().select)(interface.as_raw());
            let _ = (interface.vtable().pasteHTML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().moveToElementText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setEndPoint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().compareEndPoints)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().findText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().moveToPoint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getBookmark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().moveToBookmark)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandEnabled)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandIndeterm)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().queryCommandValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().execCommand)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().execCommandShowHelp)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IHTMLWindow4>();
            let _ = (interface.vtable().createPopup)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().frameElement)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IHtmlDlgSafeHelper>();
            let _ = (interface.vtable().choosecolordlg)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getCharset)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Fonts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BlockFormats)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMarkupContainer>();
            let _ = (interface.vtable().OwningDoc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOmNavigator>();
            let _ = (interface.vtable().appCodeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().appName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().appVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().userAgent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().javaEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().taintEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mimeTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().plugins)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cookieEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().opsProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().toString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cpuClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().systemLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().browserLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().userLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().platform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().appMinorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().connectionSpeed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().onLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().userProfile)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRangeException>();
            let _ = (interface.vtable().Setcode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().code)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().message)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRulesApplied>();
            let _ = (interface.vtable().element)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().inlineStyles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().appliedRules)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().propertyIsInline)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().propertyIsInheritable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().hasInheritableProperty)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedLength>();
            let _ = (interface.vtable().putref_baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGAnimatedRect>();
            let _ = (interface.vtable().putref_baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_animVal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().animVal)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGEllipseElement>();
            let _ = (interface.vtable().putref_cx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_cy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_rx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().rx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ry)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGNumberList>();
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
            let interface = object.as_interface::<ISVGPathElement>();
            let _ = (interface.vtable().putref_pathLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().pathLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getTotalLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getPointAtLength)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getPathSegAtLength)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegClosePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createSVGPathSegMovetoAbs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegMovetoRel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegLinetoAbs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegLinetoRel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegCurvetoCubicAbs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegCurvetoCubicRel)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegCurvetoQuadraticAbs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegCurvetoQuadraticRel)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegArcAbs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegArcRel)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegLinetoHorizontalAbs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegLinetoHorizontalRel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegLinetoVerticalAbs)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegLinetoVerticalRel)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegCurvetoCubicSmoothAbs)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegCurvetoCubicSmoothRel)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegCurvetoQuadraticSmoothAbs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createSVGPathSegCurvetoQuadraticSmoothRel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegArcAbs>();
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
            let interface = object.as_interface::<ISVGPathSegCurvetoQuadraticAbs>();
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
            let interface = object.as_interface::<ISVGPathSegLinetoHorizontalAbs>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGPathSegLinetoRel>();
            let _ = (interface.vtable().Setx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().x)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().y)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGTransform>();
            let _ = (interface.vtable().Settype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_matrix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().matrix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().angle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setMatrix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setTranslate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setScale)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setRotate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().setSkewX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setSkewY)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGTransformable>();
            let _ = (interface.vtable().transform)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGViewElement>();
            let _ = (interface.vtable().putref_viewTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().viewTarget)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISVGZoomEvent>();
            let _ = (interface.vtable().zoomRectScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().previousScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().previousTranslate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().newScale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().newTranslate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISegmentListIterator>();
            let _ = (interface.vtable().Current)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().First)(interface.as_raw());
            let _ = (interface.vtable().IsDone)(interface.as_raw());
            let _ = (interface.vtable().Advance)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISequenceNumber>();
            let _ = (interface.vtable().GetSequenceNumber)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISurfacePresenter>();
            let _ = (interface.vtable().Present)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBuffer)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsCurrent)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<ITemplatePrinter3>();
            let _ = (interface.vtable().SetheaderFooterFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().headerFooterFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getPageMarginTop)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getPageMarginRight)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getPageMarginBottom)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getPageMarginLeft)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getPageMarginTopImportant)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getPageMarginRightImportant)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getPageMarginBottomImportant)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getPageMarginLeftImportant)(interface.as_raw(), Default::default(), Default::default());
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
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1035,
        "every cataloged Windows.Win32.Web.MsHtml COM method and required base vtable slot was dispatched"
    );
}
