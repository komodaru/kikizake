#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::Ole::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAdviseSinkEx,
    IAdviseSink,
    ICanHandleException,
    IClassFactory2,
    IClassFactory,
    IContinue,
    IContinueCallback,
    ICreateErrorInfo,
    ICreateTypeInfo,
    ICreateTypeInfo2,
    ICreateTypeLib,
    ICreateTypeLib2,
    IDispError,
    IDispatchEx,
    IDispatch,
    IDropSource,
    IDropSourceNotify,
    IDropTarget,
    IEnterpriseDropTarget,
    IEnumOLEVERB,
    IEnumOleDocumentViews,
    IEnumOleUndoUnits,
    IEnumVARIANT,
    IFont,
    IGetOleObject,
    IGetVBAObject,
    IObjectIdentity,
    IObjectWithSite,
    IOleAdviseHolder,
    IOleCache,
    IOleCache2,
    IOleCacheControl,
    IOleClientSite,
    IOleCommandTarget,
    IOleContainer,
    IParseDisplayName,
    IOleControl,
    IOleControlSite,
    IOleDocument,
    IOleDocumentSite,
    IOleDocumentView,
    IOleInPlaceActiveObject,
    IOleWindow,
    IOleInPlaceFrame,
    IOleInPlaceUIWindow,
    IOleInPlaceObject,
    IOleInPlaceObjectWindowless,
    IOleInPlaceSite,
    IOleInPlaceSiteEx,
    IOleInPlaceSiteWindowless,
    IOleItemContainer,
    IOleLink,
    IOleObject,
    IOleParentUndoUnit,
    IOleUndoUnit,
    IOleUILinkContainerA,
    IOleUILinkContainerW,
    IOleUILinkInfoA,
    IOleUILinkInfoW,
    IOleUIObjInfoA,
    IOleUIObjInfoW,
    IOleUndoManager,
    IPerPropertyBrowsing,
    IPersistPropertyBag,
    IPersist,
    IPersistPropertyBag2,
    IPicture,
    IPicture2,
    IPointerInactive,
    IPrint,
    IPropertyNotifySink,
    IPropertyPage,
    IPropertyPage2,
    IPropertyPageSite,
    IProtectFocus,
    IProtectedModeMenuServices,
    IProvideClassInfo,
    IProvideClassInfo2,
    IProvideMultipleClassInfo,
    IProvideRuntimeContext,
    IQuickActivate,
    IRecordInfo,
    ISimpleFrameSite,
    ISpecifyPropertyPages,
    ITypeChangeEvents,
    ITypeFactory,
    ITypeMarshal,
    IVBFormat,
    IVBGetControl,
    IVariantChangeType,
    IViewObject,
    IViewObject2,
    IViewObjectEx,
    IZoomEvents
)]
#[derive(Default)]
struct OleContractMock {
    invocations: AtomicUsize,
}

impl OleContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(OleContractMock_Impl);

impl IAdviseSinkEx_Impl for OleContractMock_Impl {
    fn OnViewStatusChange(&self, dwviewstatus: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl IAdviseSink_Impl for OleContractMock_Impl {
    fn OnDataChange(&self, pformatetc: *const FORMATETC, pstgmed: *const STGMEDIUM) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnViewChange(&self, dwaspect: u32, lindex: i32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnRename(&self, pmk: windows_core::Ref<'_, IMoniker>) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnSave(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn OnClose(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
}

impl ICanHandleException_Impl for OleContractMock_Impl {
    fn CanHandleException(&self, pexcepinfo: *const windows::Win32::System::Com::EXCEPINFO, pvar: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IClassFactory2_Impl for OleContractMock_Impl {
    fn GetLicInfo(&self, plicinfo: *mut LICINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestLicKey(&self, dwreserved: u32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateInstanceLic(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, punkreserved: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, bstrkey: &windows_core::BSTR, ppvobj: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IClassFactory_Impl for OleContractMock_Impl {
    fn CreateInstance(&self, punkouter: windows_core::Ref<'_, windows_core::IUnknown>, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockServer(&self, flock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContinue_Impl for OleContractMock_Impl {
    fn FContinue(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContinueCallback_Impl for OleContractMock_Impl {
    fn FContinue(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FContinuePrinting(&self, ncntprinted: i32, ncurpage: i32, pwszprintstatus: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreateErrorInfo_Impl for OleContractMock_Impl {
    fn SetGUID(&self, rguid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSource(&self, szsource: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescription(&self, szdescription: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHelpFile(&self, szhelpfile: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHelpContext(&self, dwhelpcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreateTypeInfo_Impl for OleContractMock_Impl {
    fn SetGuid(&self, guid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTypeFlags(&self, utypeflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDocString(&self, pstrdoc: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHelpContext(&self, dwhelpcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVersion(&self, wmajorvernum: u16, wminorvernum: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRefTypeInfo(&self, ptinfo: windows_core::Ref<'_, windows::Win32::System::Com::ITypeInfo>, phreftype: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFuncDesc(&self, index: u32, pfuncdesc: *const windows::Win32::System::Com::FUNCDESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddImplType(&self, index: u32, hreftype: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImplTypeFlags(&self, index: u32, impltypeflags: windows::Win32::System::Com::IMPLTYPEFLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAlignment(&self, cbalignment: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSchema(&self, pstrschema: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddVarDesc(&self, index: u32, pvardesc: *const windows::Win32::System::Com::VARDESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFuncAndParamNames(&self, index: u32, rgsznames: *const windows_core::PCWSTR, cnames: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVarName(&self, index: u32, szname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTypeDescAlias(&self, ptdescalias: *const windows::Win32::System::Com::TYPEDESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefineFuncAsDllEntry(&self, index: u32, szdllname: &windows_core::PCWSTR, szprocname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFuncDocString(&self, index: u32, szdocstring: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVarDocString(&self, index: u32, szdocstring: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFuncHelpContext(&self, index: u32, dwhelpcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVarHelpContext(&self, index: u32, dwhelpcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMops(&self, index: u32, bstrmops: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTypeIdldesc(&self, pidldesc: *const windows::Win32::System::Com::IDLDESC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LayOut(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreateTypeInfo2_Impl for OleContractMock_Impl {
    fn DeleteFuncDesc(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteFuncDescByMemId(&self, memid: i32, invkind: windows::Win32::System::Com::INVOKEKIND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteVarDesc(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteVarDescByMemId(&self, memid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteImplType(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCustData(&self, guid: *const windows_core::GUID, pvarval: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFuncCustData(&self, index: u32, guid: *const windows_core::GUID, pvarval: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetParamCustData(&self, indexfunc: u32, indexparam: u32, guid: *const windows_core::GUID, pvarval: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVarCustData(&self, index: u32, guid: *const windows_core::GUID, pvarval: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImplTypeCustData(&self, index: u32, guid: *const windows_core::GUID, pvarval: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHelpStringContext(&self, dwhelpstringcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFuncHelpStringContext(&self, index: u32, dwhelpstringcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVarHelpStringContext(&self, index: u32, dwhelpstringcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Invalidate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetName(&self, szname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreateTypeLib_Impl for OleContractMock_Impl {
    fn CreateTypeInfo(&self, szname: &windows_core::PCWSTR, tkind: windows::Win32::System::Com::TYPEKIND) -> windows_core::Result<ICreateTypeInfo> {
        self.not_implemented()
    }
    fn SetName(&self, szname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVersion(&self, wmajorvernum: u16, wminorvernum: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGuid(&self, guid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDocString(&self, szdoc: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHelpFileName(&self, szhelpfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHelpContext(&self, dwhelpcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLcid(&self, lcid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLibFlags(&self, ulibflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveAllChanges(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICreateTypeLib2_Impl for OleContractMock_Impl {
    fn DeleteTypeInfo(&self, szname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCustData(&self, guid: *const windows_core::GUID, pvarval: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHelpStringContext(&self, dwhelpstringcontext: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHelpStringDll(&self, szfilename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDispError_Impl for OleContractMock_Impl {
    fn QueryErrorInfo(&self, guiderrortype: &windows_core::GUID) -> windows_core::Result<IDispError> {
        self.not_implemented()
    }
    fn GetNext(&self) -> windows_core::Result<IDispError> {
        self.not_implemented()
    }
    fn GetHresult(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn GetSource(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetHelpInfo(&self, pbstrfilename: *mut windows_core::BSTR, pdwcontext: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IDispatchEx_Impl for OleContractMock_Impl {
    fn GetDispID(&self, bstrname: &windows_core::BSTR, grfdex: u32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InvokeEx(&self, id: i32, lcid: u32, wflags: u16, pdp: *const windows::Win32::System::Com::DISPPARAMS, pvarres: *mut windows::Win32::System::Variant::VARIANT, pei: *mut windows::Win32::System::Com::EXCEPINFO, pspcaller: windows_core::Ref<'_, windows::Win32::System::Com::IServiceProvider>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteMemberByName(&self, bstrname: &windows_core::BSTR, grfdex: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteMemberByDispID(&self, id: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMemberProperties(&self, id: i32, grfdexfetch: u32) -> windows_core::Result<FDEX_PROP_FLAGS> {
        self.not_implemented()
    }
    fn GetMemberName(&self, id: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetNextDispID(&self, grfdex: u32, id: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetNameSpaceParent(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IDropSource_Impl for OleContractMock_Impl {
    fn QueryContinueDrag(&self, fescapepressed: windows_core::BOOL, grfkeystate: windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GiveFeedback(&self, dweffect: DROPEFFECT) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IDropSourceNotify_Impl for OleContractMock_Impl {
    fn DragEnterTarget(&self, hwndtarget: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DragLeaveTarget(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDropTarget_Impl for OleContractMock_Impl {
    fn DragEnter(&self, pdataobj: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, grfkeystate: windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS, pt: &windows::Win32::Foundation::POINTL, pdweffect: *mut DROPEFFECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DragOver(&self, grfkeystate: windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS, pt: &windows::Win32::Foundation::POINTL, pdweffect: *mut DROPEFFECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DragLeave(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Drop(&self, pdataobj: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, grfkeystate: windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS, pt: &windows::Win32::Foundation::POINTL, pdweffect: *mut DROPEFFECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnterpriseDropTarget_Impl for OleContractMock_Impl {
    fn SetDropSourceEnterpriseId(&self, identity: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEvaluatingEdpPolicy(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IEnumOLEVERB_Impl for OleContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut OLEVERB, pceltfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumOLEVERB> {
        self.not_implemented()
    }
}

impl IEnumOleDocumentViews_Impl for OleContractMock_Impl {
    fn Next(&self, cviews: u32, rgpview: windows_core::OutRef<'_, IOleDocumentView>, pcfetched: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, cviews: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumOleDocumentViews> {
        self.not_implemented()
    }
}

impl IEnumOleUndoUnits_Impl for OleContractMock_Impl {
    fn Next(&self, celt: u32, rgelt: *mut Option<IOleUndoUnit>, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumOleUndoUnits> {
        self.not_implemented()
    }
}

impl IEnumVARIANT_Impl for OleContractMock_Impl {
    fn Next(&self, celt: u32, rgvar: *mut windows::Win32::System::Variant::VARIANT, pceltfetched: *mut u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celt: u32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumVARIANT> {
        self.not_implemented()
    }
}

impl IFont_Impl for OleContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Size(&self) -> windows_core::Result<windows::Win32::System::Com::CY> {
        self.not_implemented()
    }
    fn SetSize(&self, size: &windows::Win32::System::Com::CY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Bold(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetBold(&self, bold: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Italic(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetItalic(&self, italic: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Underline(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetUnderline(&self, underline: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Strikethrough(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetStrikethrough(&self, strikethrough: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Weight(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn SetWeight(&self, weight: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Charset(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn SetCharset(&self, charset: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn hFont(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HFONT> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IFont> {
        self.not_implemented()
    }
    fn IsEqual(&self, pfontother: windows_core::Ref<'_, IFont>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRatio(&self, cylogical: i32, cyhimetric: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryTextMetrics(&self, ptm: *mut windows::Win32::Graphics::Gdi::TEXTMETRICW) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRefHfont(&self, hfont: windows::Win32::Graphics::Gdi::HFONT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseHfont(&self, hfont: windows::Win32::Graphics::Gdi::HFONT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHdc(&self, hdc: windows::Win32::Graphics::Gdi::HDC) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGetOleObject_Impl for OleContractMock_Impl {
    fn GetOleObject(&self, riid: *const windows_core::GUID, ppvobj: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGetVBAObject_Impl for OleContractMock_Impl {
    fn GetObject(&self, riid: *const windows_core::GUID, ppvobj: *mut *mut core::ffi::c_void, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectIdentity_Impl for OleContractMock_Impl {
    fn IsEqualObject(&self, punk: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IObjectWithSite_Impl for OleContractMock_Impl {
    fn SetSite(&self, punksite: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSite(&self, riid: *const windows_core::GUID, ppvsite: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleAdviseHolder_Impl for OleContractMock_Impl {
    fn Advise(&self, padvise: windows_core::Ref<'_, windows::Win32::System::Com::IAdviseSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwconnection: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumAdvise(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumSTATDATA> {
        self.not_implemented()
    }
    fn SendOnRename(&self, pmk: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendOnSave(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SendOnClose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleCache_Impl for OleContractMock_Impl {
    fn Cache(&self, pformatetc: *const windows::Win32::System::Com::FORMATETC, advf: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Uncache(&self, dwconnection: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumCache(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumSTATDATA> {
        self.not_implemented()
    }
    fn InitCache(&self, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetData(&self, pformatetc: *const windows::Win32::System::Com::FORMATETC, pmedium: *const windows::Win32::System::Com::STGMEDIUM, frelease: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleCache2_Impl for OleContractMock_Impl {
    fn UpdateCache(&self, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, grfupdf: UPDFCACHE_FLAGS, preserved: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiscardCache(&self, dwdiscardoptions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleCacheControl_Impl for OleContractMock_Impl {
    fn OnRun(&self, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleClientSite_Impl for OleContractMock_Impl {
    fn SaveObject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMoniker(&self, dwassign: &OLEGETMONIKER, dwwhichmoniker: &OLEWHICHMK) -> windows_core::Result<windows::Win32::System::Com::IMoniker> {
        self.not_implemented()
    }
    fn GetContainer(&self) -> windows_core::Result<IOleContainer> {
        self.not_implemented()
    }
    fn ShowObject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnShowWindow(&self, fshow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestNewObjectLayout(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleCommandTarget_Impl for OleContractMock_Impl {
    fn QueryStatus(&self, pguidcmdgroup: *const windows_core::GUID, ccmds: u32, prgcmds: *mut OLECMD, pcmdtext: *mut OLECMDTEXT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Exec(&self, pguidcmdgroup: *const windows_core::GUID, ncmdid: u32, ncmdexecopt: u32, pvain: *const windows::Win32::System::Variant::VARIANT, pvaout: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleContainer_Impl for OleContractMock_Impl {
    fn EnumObjects(&self, grfflags: &OLECONTF) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown> {
        self.not_implemented()
    }
    fn LockContainer(&self, flock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IParseDisplayName_Impl for OleContractMock_Impl {
    fn ParseDisplayName(&self, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, pszdisplayname: &windows_core::PCWSTR, pcheaten: *mut u32, ppmkout: windows_core::OutRef<'_, windows::Win32::System::Com::IMoniker>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleControl_Impl for OleContractMock_Impl {
    fn GetControlInfo(&self, pci: *mut CONTROLINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnMnemonic(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnAmbientPropertyChange(&self, dispid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreezeEvents(&self, bfreeze: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleControlSite_Impl for OleContractMock_Impl {
    fn OnControlInfoChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockInPlaceActive(&self, flock: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtendedControl(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn TransformCoords(&self, pptlhimetric: *mut windows::Win32::Foundation::POINTL, pptfcontainer: *mut POINTF, dwflags: &XFORMCOORDS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TranslateAccelerator(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG, grfmodifiers: KEYMODIFIERS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFocus(&self, fgotfocus: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowPropertyFrame(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleDocument_Impl for OleContractMock_Impl {
    fn CreateView(&self, pipsite: windows_core::Ref<'_, IOleInPlaceSite>, pstm: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, dwreserved: u32) -> windows_core::Result<IOleDocumentView> {
        self.not_implemented()
    }
    fn GetDocMiscStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn EnumViews(&self, ppenum: windows_core::OutRef<'_, IEnumOleDocumentViews>, ppview: windows_core::OutRef<'_, IOleDocumentView>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleDocumentSite_Impl for OleContractMock_Impl {
    fn ActivateMe(&self, pviewtoactivate: windows_core::Ref<'_, IOleDocumentView>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleDocumentView_Impl for OleContractMock_Impl {
    fn SetInPlaceSite(&self, pipsite: windows_core::Ref<'_, IOleInPlaceSite>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInPlaceSite(&self) -> windows_core::Result<IOleInPlaceSite> {
        self.not_implemented()
    }
    fn GetDocument(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn SetRect(&self, prcview: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRect(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn SetRectComplex(&self, prcview: *const windows::Win32::Foundation::RECT, prchscroll: *const windows::Win32::Foundation::RECT, prcvscroll: *const windows::Win32::Foundation::RECT, prcsizebox: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Show(&self, fshow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UIActivate(&self, fuiactivate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Open(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseView(&self, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveViewState(&self, pstm: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplyViewState(&self, pstm: windows_core::Ref<'_, windows::Win32::System::Com::IStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self, pipsitenew: windows_core::Ref<'_, IOleInPlaceSite>) -> windows_core::Result<IOleDocumentView> {
        self.not_implemented()
    }
}

impl IOleInPlaceActiveObject_Impl for OleContractMock_Impl {
    fn TranslateAccelerator(&self, lpmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnFrameWindowActivate(&self, factivate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDocWindowActivate(&self, factivate: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResizeBorder(&self, prcborder: *const windows::Win32::Foundation::RECT, puiwindow: windows_core::Ref<'_, IOleInPlaceUIWindow>, fframewindow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableModeless(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleWindow_Impl for OleContractMock_Impl {
    fn GetWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn ContextSensitiveHelp(&self, fentermode: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleInPlaceFrame_Impl for OleContractMock_Impl {
    fn InsertMenus(&self, hmenushared: windows::Win32::UI::WindowsAndMessaging::HMENU, lpmenuwidths: *mut OLEMENUGROUPWIDTHS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMenu(&self, hmenushared: windows::Win32::UI::WindowsAndMessaging::HMENU, holemenu: isize, hwndactiveobject: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveMenus(&self, hmenushared: windows::Win32::UI::WindowsAndMessaging::HMENU) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatusText(&self, pszstatustext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableModeless(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TranslateAccelerator(&self, lpmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG, wid: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleInPlaceUIWindow_Impl for OleContractMock_Impl {
    fn GetBorder(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn RequestBorderSpace(&self, pborderwidths: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBorderSpace(&self, pborderwidths: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetActiveObject(&self, pactiveobject: windows_core::Ref<'_, IOleInPlaceActiveObject>, pszobjname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleInPlaceObject_Impl for OleContractMock_Impl {
    fn InPlaceDeactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UIDeactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetObjectRects(&self, lprcposrect: *const windows::Win32::Foundation::RECT, lprccliprect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReactivateAndUndo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleInPlaceObjectWindowless_Impl for OleContractMock_Impl {
    fn OnWindowMessage(&self, msg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows::Win32::Foundation::LRESULT> {
        self.not_implemented()
    }
    fn GetDropTarget(&self) -> windows_core::Result<IDropTarget> {
        self.not_implemented()
    }
}

impl IOleInPlaceSite_Impl for OleContractMock_Impl {
    fn CanInPlaceActivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnInPlaceActivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUIActivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWindowContext(&self, ppframe: windows_core::OutRef<'_, IOleInPlaceFrame>, ppdoc: windows_core::OutRef<'_, IOleInPlaceUIWindow>, lprcposrect: *mut windows::Win32::Foundation::RECT, lprccliprect: *mut windows::Win32::Foundation::RECT, lpframeinfo: *mut OLEINPLACEFRAMEINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Scroll(&self, scrollextant: &windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnUIDeactivate(&self, fundoable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnInPlaceDeactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiscardUndoState(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeactivateAndUndo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPosRectChange(&self, lprcposrect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleInPlaceSiteEx_Impl for OleContractMock_Impl {
    fn OnInPlaceActivateEx(&self, pfnoredraw: *mut windows_core::BOOL, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnInPlaceDeactivateEx(&self, fnoredraw: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestUIActivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleInPlaceSiteWindowless_Impl for OleContractMock_Impl {
    fn CanWindowlessActivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCapture(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCapture(&self, fcapture: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFocus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFocus(&self, ffocus: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDC(&self, prect: *const windows::Win32::Foundation::RECT, grfflags: u32) -> windows_core::Result<windows::Win32::Graphics::Gdi::HDC> {
        self.not_implemented()
    }
    fn ReleaseDC(&self, hdc: windows::Win32::Graphics::Gdi::HDC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvalidateRect(&self, prect: *const windows::Win32::Foundation::RECT, ferase: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvalidateRgn(&self, hrgn: windows::Win32::Graphics::Gdi::HRGN, ferase: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScrollRect(&self, dx: i32, dy: i32, prectscroll: *const windows::Win32::Foundation::RECT, prectclip: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdjustRect(&self, prc: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDefWindowMessage(&self, msg: u32, wparam: windows::Win32::Foundation::WPARAM, lparam: windows::Win32::Foundation::LPARAM) -> windows_core::Result<windows::Win32::Foundation::LRESULT> {
        self.not_implemented()
    }
}

impl IOleItemContainer_Impl for OleContractMock_Impl {
    fn GetObject(&self, pszitem: &windows_core::PCWSTR, dwspeedneeded: u32, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, riid: *const windows_core::GUID, ppvobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectStorage(&self, pszitem: &windows_core::PCWSTR, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>, riid: *const windows_core::GUID, ppvstorage: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRunning(&self, pszitem: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleLink_Impl for OleContractMock_Impl {
    fn SetUpdateOptions(&self, dwupdateopt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUpdateOptions(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSourceMoniker(&self, pmk: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>, rclsid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceMoniker(&self) -> windows_core::Result<windows::Win32::System::Com::IMoniker> {
        self.not_implemented()
    }
    fn SetSourceDisplayName(&self, pszstatustext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSourceDisplayName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn BindToSource(&self, bindflags: u32, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BindIfRunning(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBoundSource(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn UnbindSource(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self, pbc: windows_core::Ref<'_, windows::Win32::System::Com::IBindCtx>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleObject_Impl for OleContractMock_Impl {
    fn SetClientSite(&self, pclientsite: windows_core::Ref<'_, IOleClientSite>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClientSite(&self) -> windows_core::Result<IOleClientSite> {
        self.not_implemented()
    }
    fn SetHostNames(&self, szcontainerapp: &windows_core::PCWSTR, szcontainerobj: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self, dwsaveoption: &OLECLOSE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMoniker(&self, dwwhichmoniker: &OLEWHICHMK, pmk: windows_core::Ref<'_, windows::Win32::System::Com::IMoniker>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMoniker(&self, dwassign: &OLEGETMONIKER, dwwhichmoniker: &OLEWHICHMK) -> windows_core::Result<windows::Win32::System::Com::IMoniker> {
        self.not_implemented()
    }
    fn InitFromData(&self, pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>, fcreation: windows_core::BOOL, dwreserved: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClipboardData(&self, dwreserved: u32) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
    fn DoVerb(&self, iverb: i32, lpmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG, pactivesite: windows_core::Ref<'_, IOleClientSite>, lindex: i32, hwndparent: windows::Win32::Foundation::HWND, lprcposrect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumVerbs(&self) -> windows_core::Result<IEnumOLEVERB> {
        self.not_implemented()
    }
    fn Update(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsUpToDate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUserClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetUserType(&self, dwformoftype: &USERCLASSTYPE) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetExtent(&self, dwdrawaspect: windows::Win32::System::Com::DVASPECT, psizel: *const windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetExtent(&self, dwdrawaspect: windows::Win32::System::Com::DVASPECT) -> windows_core::Result<windows::Win32::Foundation::SIZE> {
        self.not_implemented()
    }
    fn Advise(&self, padvsink: windows_core::Ref<'_, windows::Win32::System::Com::IAdviseSink>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Unadvise(&self, dwconnection: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumAdvise(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumSTATDATA> {
        self.not_implemented()
    }
    fn GetMiscStatus(&self, dwaspect: windows::Win32::System::Com::DVASPECT) -> windows_core::Result<OLEMISC> {
        self.not_implemented()
    }
    fn SetColorScheme(&self, plogpal: *const windows::Win32::Graphics::Gdi::LOGPALETTE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleParentUndoUnit_Impl for OleContractMock_Impl {
    fn Open(&self, ppuu: windows_core::Ref<'_, IOleParentUndoUnit>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self, ppuu: windows_core::Ref<'_, IOleParentUndoUnit>, fcommit: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Add(&self, puu: windows_core::Ref<'_, IOleUndoUnit>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindUnit(&self, puu: windows_core::Ref<'_, IOleUndoUnit>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParentState(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IOleUndoUnit_Impl for OleContractMock_Impl {
    fn Do(&self, pundomanager: windows_core::Ref<'_, IOleUndoManager>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetUnitType(&self, pclsid: *mut windows_core::GUID, plid: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnNextAdd(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleUILinkContainerA_Impl for OleContractMock_Impl {
    fn GetNextLink(&self, dwlink: u32) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetLinkUpdateOptions(&self, dwlink: u32, dwupdateopt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLinkUpdateOptions(&self, dwlink: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetLinkSource(&self, dwlink: u32, lpszdisplayname: &windows_core::PCSTR, lenfilename: u32, pcheaten: *mut u32, fvalidatesource: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLinkSource(&self, dwlink: u32, lplpszdisplayname: *mut windows_core::PSTR, lplenfilename: *mut u32, lplpszfulllinktype: *mut windows_core::PSTR, lplpszshortlinktype: *mut windows_core::PSTR, lpfsourceavailable: *mut windows_core::BOOL, lpfisselected: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLinkSource(&self, dwlink: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateLink(&self, dwlink: u32, ferrormessage: windows_core::BOOL, freserved: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelLink(&self, dwlink: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleUILinkContainerW_Impl for OleContractMock_Impl {
    fn GetNextLink(&self, dwlink: u32) -> u32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn SetLinkUpdateOptions(&self, dwlink: u32, dwupdateopt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLinkUpdateOptions(&self, dwlink: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetLinkSource(&self, dwlink: u32, lpszdisplayname: &windows_core::PCWSTR, lenfilename: u32, pcheaten: *mut u32, fvalidatesource: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLinkSource(&self, dwlink: u32, lplpszdisplayname: *mut windows_core::PWSTR, lplenfilename: *mut u32, lplpszfulllinktype: *mut windows_core::PWSTR, lplpszshortlinktype: *mut windows_core::PWSTR, lpfsourceavailable: *mut windows_core::BOOL, lpfisselected: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenLinkSource(&self, dwlink: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateLink(&self, dwlink: u32, ferrormessage: windows_core::BOOL, freserved: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CancelLink(&self, dwlink: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleUILinkInfoA_Impl for OleContractMock_Impl {
    fn GetLastUpdate(&self, dwlink: u32) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
}

impl IOleUILinkInfoW_Impl for OleContractMock_Impl {
    fn GetLastUpdate(&self, dwlink: u32) -> windows_core::Result<windows::Win32::Foundation::FILETIME> {
        self.not_implemented()
    }
}

impl IOleUIObjInfoA_Impl for OleContractMock_Impl {
    fn GetObjectInfo(&self, dwobject: u32, lpdwobjsize: *mut u32, lplpszlabel: *mut windows_core::PSTR, lplpsztype: *mut windows_core::PSTR, lplpszshorttype: *mut windows_core::PSTR, lplpszlocation: *mut windows_core::PSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConvertInfo(&self, dwobject: u32, lpclassid: *mut windows_core::GUID, lpwformat: *mut u16, lpconvertdefaultclassid: *mut windows_core::GUID, lplpclsidexclude: *mut *mut windows_core::GUID, lpcclsidexclude: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertObject(&self, dwobject: u32, clsidnew: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewInfo(&self, dwobject: u32, phmetapict: *const windows::Win32::Foundation::HGLOBAL, pdvaspect: *const u32, pncurrentscale: *const i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetViewInfo(&self, dwobject: u32, hmetapict: windows::Win32::Foundation::HGLOBAL, dvaspect: u32, ncurrentscale: i32, brelativetoorig: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleUIObjInfoW_Impl for OleContractMock_Impl {
    fn GetObjectInfo(&self, dwobject: u32, lpdwobjsize: *mut u32, lplpszlabel: *mut windows_core::PWSTR, lplpsztype: *mut windows_core::PWSTR, lplpszshorttype: *mut windows_core::PWSTR, lplpszlocation: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetConvertInfo(&self, dwobject: u32, lpclassid: *mut windows_core::GUID, lpwformat: *mut u16, lpconvertdefaultclassid: *mut windows_core::GUID, lplpclsidexclude: *mut *mut windows_core::GUID, lpcclsidexclude: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertObject(&self, dwobject: u32, clsidnew: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewInfo(&self, dwobject: u32, phmetapict: *const windows::Win32::Foundation::HGLOBAL, pdvaspect: *const u32, pncurrentscale: *const i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetViewInfo(&self, dwobject: u32, hmetapict: windows::Win32::Foundation::HGLOBAL, dvaspect: u32, ncurrentscale: i32, brelativetoorig: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOleUndoManager_Impl for OleContractMock_Impl {
    fn Open(&self, ppuu: windows_core::Ref<'_, IOleParentUndoUnit>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self, ppuu: windows_core::Ref<'_, IOleParentUndoUnit>, fcommit: windows_core::BOOL) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Add(&self, puu: windows_core::Ref<'_, IOleUndoUnit>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOpenParentState(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DiscardFrom(&self, puu: windows_core::Ref<'_, IOleUndoUnit>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UndoTo(&self, puu: windows_core::Ref<'_, IOleUndoUnit>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RedoTo(&self, puu: windows_core::Ref<'_, IOleUndoUnit>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumUndoable(&self) -> windows_core::Result<IEnumOleUndoUnits> {
        self.not_implemented()
    }
    fn EnumRedoable(&self) -> windows_core::Result<IEnumOleUndoUnits> {
        self.not_implemented()
    }
    fn GetLastUndoDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetLastRedoDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Enable(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPerPropertyBrowsing_Impl for OleContractMock_Impl {
    fn GetDisplayString(&self, dispid: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MapPropertyToPage(&self, dispid: i32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetPredefinedStrings(&self, dispid: i32, pcastringsout: *mut CALPOLESTR, pcacookiesout: *mut CADWORD) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPredefinedValue(&self, dispid: i32, dwcookie: u32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IPersistPropertyBag_Impl for OleContractMock_Impl {
    fn InitNew(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Load(&self, ppropbag: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IPropertyBag>, perrorlog: windows_core::Ref<'_, windows::Win32::System::Com::IErrorLog>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, ppropbag: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IPropertyBag>, fcleardirty: windows_core::BOOL, fsaveallproperties: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersist_Impl for OleContractMock_Impl {
    fn GetClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IPersistPropertyBag2_Impl for OleContractMock_Impl {
    fn InitNew(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Load(&self, ppropbag: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IPropertyBag2>, perrlog: windows_core::Ref<'_, windows::Win32::System::Com::IErrorLog>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, ppropbag: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IPropertyBag2>, fcleardirty: windows_core::BOOL, fsaveallproperties: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDirty(&self) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IPicture_Impl for OleContractMock_Impl {
    fn Handle(&self) -> windows_core::Result<OLE_HANDLE> {
        self.not_implemented()
    }
    fn hPal(&self) -> windows_core::Result<OLE_HANDLE> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<PICTYPE> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Height(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Render(&self, hdc: windows::Win32::Graphics::Gdi::HDC, x: i32, y: i32, cx: i32, cy: i32, xsrc: i32, ysrc: i32, cxsrc: i32, cysrc: i32, prcwbounds: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_hPal(&self, hpal: OLE_HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurDC(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HDC> {
        self.not_implemented()
    }
    fn SelectPicture(&self, hdcin: windows::Win32::Graphics::Gdi::HDC, phdcout: *mut windows::Win32::Graphics::Gdi::HDC, phbmpout: *mut OLE_HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeepOriginalFormat(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetKeepOriginalFormat(&self, keep: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PictureChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveAsFile(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, fsavememcopy: windows_core::BOOL) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Attributes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IPicture2_Impl for OleContractMock_Impl {
    fn Handle(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn hPal(&self) -> windows_core::Result<usize> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Height(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Render(&self, hdc: windows::Win32::Graphics::Gdi::HDC, x: i32, y: i32, cx: i32, cy: i32, xsrc: i32, ysrc: i32, cxsrc: i32, cysrc: i32, prcwbounds: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn set_hPal(&self, hpal: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurDC(&self) -> windows_core::Result<windows::Win32::Graphics::Gdi::HDC> {
        self.not_implemented()
    }
    fn SelectPicture(&self, hdcin: windows::Win32::Graphics::Gdi::HDC, phdcout: *mut windows::Win32::Graphics::Gdi::HDC, phbmpout: *mut usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeepOriginalFormat(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetKeepOriginalFormat(&self, keep: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PictureChanged(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveAsFile(&self, pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>, fsavememcopy: windows_core::BOOL) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Attributes(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IPointerInactive_Impl for OleContractMock_Impl {
    fn GetActivationPolicy(&self) -> windows_core::Result<POINTERINACTIVE> {
        self.not_implemented()
    }
    fn OnInactiveMouseMove(&self, prectbounds: *const windows::Win32::Foundation::RECT, x: i32, y: i32, grfkeystate: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnInactiveSetCursor(&self, prectbounds: *const windows::Win32::Foundation::RECT, x: i32, y: i32, dwmousemsg: u32, fsetalways: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrint_Impl for OleContractMock_Impl {
    fn SetInitialPageNum(&self, nfirstpage: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageInfo(&self, pnfirstpage: *mut i32, pcpages: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Print(&self, grfflags: u32, pptd: *mut *mut windows::Win32::System::Com::DVTARGETDEVICE, pppageset: *mut *mut PAGESET, pstgmoptions: *mut windows::Win32::System::Com::STGMEDIUM, pcallback: windows_core::Ref<'_, IContinueCallback>, nfirstpage: i32, pcpagesprinted: *mut i32, pnlastpage: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPropertyNotifySink_Impl for OleContractMock_Impl {
    fn OnChanged(&self, dispid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnRequestEdit(&self, dispid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPropertyPage_Impl for OleContractMock_Impl {
    fn SetPageSite(&self, ppagesite: windows_core::Ref<'_, IPropertyPageSite>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Activate(&self, hwndparent: windows::Win32::Foundation::HWND, prect: *const windows::Win32::Foundation::RECT, bmodal: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Deactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageInfo(&self, ppageinfo: *mut PROPPAGEINFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetObjects(&self, cobjects: u32, ppunk: *const Option<windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Show(&self, ncmdshow: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Move(&self, prect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPageDirty(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Apply(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Help(&self, pszhelpdir: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TranslateAccelerator(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPropertyPage2_Impl for OleContractMock_Impl {
    fn EditProperty(&self, dispid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPropertyPageSite_Impl for OleContractMock_Impl {
    fn OnStatusChange(&self, dwflags: &PROPPAGESTATUS) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLocaleID(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPageContainer(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn TranslateAccelerator(&self, pmsg: *const windows::Win32::UI::WindowsAndMessaging::MSG) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IProtectFocus_Impl for OleContractMock_Impl {
    fn AllowFocusChange(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IProtectedModeMenuServices_Impl for OleContractMock_Impl {
    fn CreateMenu(&self) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::HMENU> {
        self.not_implemented()
    }
    fn LoadMenu(&self, pszmodulename: &windows_core::PCWSTR, pszmenuname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::HMENU> {
        self.not_implemented()
    }
    fn LoadMenuID(&self, pszmodulename: &windows_core::PCWSTR, wresourceid: u16) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::HMENU> {
        self.not_implemented()
    }
}

impl IProvideClassInfo_Impl for OleContractMock_Impl {
    fn GetClassInfo(&self) -> windows_core::Result<windows::Win32::System::Com::ITypeInfo> {
        self.not_implemented()
    }
}

impl IProvideClassInfo2_Impl for OleContractMock_Impl {
    fn GetGUID(&self, dwguidkind: u32) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IProvideMultipleClassInfo_Impl for OleContractMock_Impl {
    fn GetMultiTypeInfoCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetInfoOfIndex(&self, iti: u32, dwflags: MULTICLASSINFO_FLAGS, ppticoclass: windows_core::OutRef<'_, windows::Win32::System::Com::ITypeInfo>, pdwtiflags: *mut u32, pcdispidreserved: *mut u32, piidprimary: *mut windows_core::GUID, piidsource: *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IProvideRuntimeContext_Impl for OleContractMock_Impl {
    fn GetCurrentSourceContext(&self, pdwcontext: *mut usize, pfexecutingglobalcode: *mut windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQuickActivate_Impl for OleContractMock_Impl {
    fn QuickActivate(&self, pqacontainer: *const QACONTAINER, pqacontrol: *mut QACONTROL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetContentExtent(&self, psizel: *const windows::Win32::Foundation::SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContentExtent(&self) -> windows_core::Result<windows::Win32::Foundation::SIZE> {
        self.not_implemented()
    }
}

impl IRecordInfo_Impl for OleContractMock_Impl {
    fn RecordInit(&self, pvnew: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecordClear(&self, pvexisting: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecordCopy(&self, pvexisting: *const core::ffi::c_void, pvnew: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGuid(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSize(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTypeInfo(&self) -> windows_core::Result<windows::Win32::System::Com::ITypeInfo> {
        self.not_implemented()
    }
    fn GetField(&self, pvdata: *const core::ffi::c_void, szfieldname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetFieldNoCopy(&self, pvdata: *const core::ffi::c_void, szfieldname: &windows_core::PCWSTR, pvarfield: *mut windows::Win32::System::Variant::VARIANT, ppvdatacarray: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutField(&self, wflags: u32, pvdata: *mut core::ffi::c_void, szfieldname: &windows_core::PCWSTR, pvarfield: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutFieldNoCopy(&self, wflags: u32, pvdata: *mut core::ffi::c_void, szfieldname: &windows_core::PCWSTR, pvarfield: *const windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFieldNames(&self, pcnames: *mut u32, rgbstrnames: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsMatchingType(&self, precordinfo: windows_core::Ref<'_, IRecordInfo>) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn RecordCreate(&self) -> *mut core::ffi::c_void {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn RecordCreateCopy(&self, pvsource: *const core::ffi::c_void, ppvdest: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecordDestroy(&self, pvrecord: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISimpleFrameSite_Impl for OleContractMock_Impl {
    fn PreMessageFilter(&self, hwnd: windows::Win32::Foundation::HWND, msg: u32, wp: windows::Win32::Foundation::WPARAM, lp: windows::Win32::Foundation::LPARAM, plresult: *mut windows::Win32::Foundation::LRESULT, pdwcookie: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostMessageFilter(&self, hwnd: windows::Win32::Foundation::HWND, msg: u32, wp: windows::Win32::Foundation::WPARAM, lp: windows::Win32::Foundation::LPARAM, plresult: *mut windows::Win32::Foundation::LRESULT, dwcookie: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISpecifyPropertyPages_Impl for OleContractMock_Impl {
    fn GetPages(&self) -> windows_core::Result<CAUUID> {
        self.not_implemented()
    }
}

impl ITypeChangeEvents_Impl for OleContractMock_Impl {
    fn RequestTypeChange(&self, changekind: CHANGEKIND, ptinfobefore: windows_core::Ref<'_, windows::Win32::System::Com::ITypeInfo>, pstrname: &windows_core::PCWSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AfterTypeChange(&self, changekind: CHANGEKIND, ptinfoafter: windows_core::Ref<'_, windows::Win32::System::Com::ITypeInfo>, pstrname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITypeFactory_Impl for OleContractMock_Impl {
    fn CreateFromTypeInfo(&self, ptypeinfo: windows_core::Ref<'_, windows::Win32::System::Com::ITypeInfo>, riid: *const windows_core::GUID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ITypeMarshal_Impl for OleContractMock_Impl {
    fn Size(&self, pvtype: *const core::ffi::c_void, dwdestcontext: u32, pvdestcontext: *const core::ffi::c_void) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Marshal(&self, pvtype: *const core::ffi::c_void, dwdestcontext: u32, pvdestcontext: *const core::ffi::c_void, cbbufferlength: u32, pbuffer: *mut u8, pcbwritten: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unmarshal(&self, pvtype: *mut core::ffi::c_void, dwflags: u32, cbbufferlength: u32, pbuffer: *const u8, pcbread: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Free(&self, pvtype: *const core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVBFormat_Impl for OleContractMock_Impl {
    fn Format(&self, vdata: *mut windows::Win32::System::Variant::VARIANT, bstrformat: &windows_core::BSTR, lpbuffer: *mut core::ffi::c_void, cb: u16, lcid: i32, sfirstdayofweek: i16, sfirstweekofyear: u16, rcb: *mut u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVBGetControl_Impl for OleContractMock_Impl {
    fn EnumControls(&self, dwolecontf: &OLECONTF, dwwhich: ENUM_CONTROLS_WHICH_FLAGS) -> windows_core::Result<windows::Win32::System::Com::IEnumUnknown> {
        self.not_implemented()
    }
}

impl IVariantChangeType_Impl for OleContractMock_Impl {
    fn ChangeType(&self, pvardst: *mut windows::Win32::System::Variant::VARIANT, pvarsrc: *const windows::Win32::System::Variant::VARIANT, lcid: u32, vtnew: windows::Win32::System::Variant::VARENUM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IViewObject_Impl for OleContractMock_Impl {
    fn Draw(&self, dwdrawaspect: windows::Win32::System::Com::DVASPECT, lindex: i32, pvaspect: *mut core::ffi::c_void, ptd: *const windows::Win32::System::Com::DVTARGETDEVICE, hdctargetdev: windows::Win32::Graphics::Gdi::HDC, hdcdraw: windows::Win32::Graphics::Gdi::HDC, lprcbounds: *const windows::Win32::Foundation::RECTL, lprcwbounds: *const windows::Win32::Foundation::RECTL, pfncontinue: isize, dwcontinue: usize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColorSet(&self, dwdrawaspect: windows::Win32::System::Com::DVASPECT, lindex: i32, pvaspect: *mut core::ffi::c_void, ptd: *const windows::Win32::System::Com::DVTARGETDEVICE, hictargetdev: windows::Win32::Graphics::Gdi::HDC, ppcolorset: *mut *mut windows::Win32::Graphics::Gdi::LOGPALETTE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Freeze(&self, dwdrawaspect: windows::Win32::System::Com::DVASPECT, lindex: i32, pvaspect: *mut core::ffi::c_void, pdwfreeze: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unfreeze(&self, dwfreeze: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAdvise(&self, aspects: windows::Win32::System::Com::DVASPECT, advf: u32, padvsink: windows_core::Ref<'_, windows::Win32::System::Com::IAdviseSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAdvise(&self, paspects: *mut u32, padvf: *mut u32, ppadvsink: windows_core::OutRef<'_, windows::Win32::System::Com::IAdviseSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IViewObject2_Impl for OleContractMock_Impl {
    fn GetExtent(&self, dwdrawaspect: windows::Win32::System::Com::DVASPECT, lindex: i32, ptd: *const windows::Win32::System::Com::DVTARGETDEVICE) -> windows_core::Result<windows::Win32::Foundation::SIZE> {
        self.not_implemented()
    }
}

impl IViewObjectEx_Impl for OleContractMock_Impl {
    fn GetRect(&self, dwaspect: u32) -> windows_core::Result<windows::Win32::Foundation::RECTL> {
        self.not_implemented()
    }
    fn GetViewStatus(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn QueryHitPoint(&self, dwaspect: u32, prectbounds: *const windows::Win32::Foundation::RECT, ptlloc: &windows::Win32::Foundation::POINT, lclosehint: i32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn QueryHitRect(&self, dwaspect: u32, prectbounds: *const windows::Win32::Foundation::RECT, prectloc: *const windows::Win32::Foundation::RECT, lclosehint: i32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetNaturalExtent(&self, dwaspect: windows::Win32::System::Com::DVASPECT, lindex: i32, ptd: *const windows::Win32::System::Com::DVTARGETDEVICE, hictargetdev: windows::Win32::Graphics::Gdi::HDC, pextentinfo: *const DVEXTENTINFO) -> windows_core::Result<windows::Win32::Foundation::SIZE> {
        self.not_implemented()
    }
}

impl IZoomEvents_Impl for OleContractMock_Impl {
    fn OnZoomPercentChanged(&self, ulzoompercent: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn ole_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(OleContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAdviseSinkEx>();
            let _ = (interface.vtable().OnViewStatusChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAdviseSink>();
            let _ = (interface.vtable().OnDataChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnViewChange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnRename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSave)(interface.as_raw());
            let _ = (interface.vtable().OnClose)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICanHandleException>();
            let _ = (interface.vtable().CanHandleException)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IClassFactory2>();
            let _ = (interface.vtable().GetLicInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestLicKey)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateInstanceLic)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IClassFactory>();
            let _ = (interface.vtable().CreateInstance)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LockServer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContinue>();
            let _ = (interface.vtable().FContinue)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IContinueCallback>();
            let _ = (interface.vtable().FContinue)(interface.as_raw());
            let _ = (interface.vtable().FContinuePrinting)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ICreateErrorInfo>();
            let _ = (interface.vtable().SetGUID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHelpFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHelpContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICreateTypeInfo>();
            let _ = (interface.vtable().SetGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTypeFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDocString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHelpContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVersion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddRefTypeInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddFuncDesc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddImplType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetImplTypeFlags)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSchema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddVarDesc)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFuncAndParamNames)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVarName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTypeDescAlias)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefineFuncAsDllEntry)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFuncDocString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVarDocString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFuncHelpContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVarHelpContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMops)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTypeIdldesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LayOut)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICreateTypeInfo2>();
            let _ = (interface.vtable().DeleteFuncDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteFuncDescByMemId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteVarDesc)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteVarDescByMemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteImplType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCustData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetFuncCustData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetParamCustData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVarCustData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetImplTypeCustData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHelpStringContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFuncHelpStringContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetVarHelpStringContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Invalidate)(interface.as_raw());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICreateTypeLib>();
            let _ = (interface.vtable().CreateTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVersion)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDocString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHelpFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHelpContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLcid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLibFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveAllChanges)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICreateTypeLib2>();
            let _ = (interface.vtable().DeleteTypeInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCustData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHelpStringContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHelpStringDll)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispError>();
            let _ = (interface.vtable().QueryErrorInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHresult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHelpInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatchEx>();
            let _ = (interface.vtable().GetDispID)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InvokeEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteMemberByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteMemberByDispID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMemberProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMemberName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextDispID)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNameSpaceParent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDropSource>();
            let _ = (interface.vtable().QueryContinueDrag)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GiveFeedback)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDropSourceNotify>();
            let _ = (interface.vtable().DragEnterTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DragLeaveTarget)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDropTarget>();
            let _ = (interface.vtable().DragEnter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DragOver)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DragLeave)(interface.as_raw());
            let _ = (interface.vtable().Drop)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnterpriseDropTarget>();
            let _ = (interface.vtable().SetDropSourceEnterpriseId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEvaluatingEdpPolicy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumOLEVERB>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumOleDocumentViews>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumOleUndoUnits>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumVARIANT>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IFont>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Italic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetItalic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Underline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUnderline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Strikethrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStrikethrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Weight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Charset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqual)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRatio)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryTextMetrics)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddRefHfont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseHfont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHdc)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetOleObject>();
            let _ = (interface.vtable().GetOleObject)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IGetVBAObject>();
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectIdentity>();
            let _ = (interface.vtable().IsEqualObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectWithSite>();
            let _ = (interface.vtable().SetSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSite)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleAdviseHolder>();
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumAdvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendOnRename)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SendOnSave)(interface.as_raw());
            let _ = (interface.vtable().SendOnClose)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IOleCache>();
            let _ = (interface.vtable().Cache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Uncache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleCache2>();
            let _ = (interface.vtable().UpdateCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DiscardCache)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleCacheControl>();
            let _ = (interface.vtable().OnRun)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnStop)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IOleClientSite>();
            let _ = (interface.vtable().SaveObject)(interface.as_raw());
            let _ = (interface.vtable().GetMoniker)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowObject)(interface.as_raw());
            let _ = (interface.vtable().OnShowWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestNewObjectLayout)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IOleCommandTarget>();
            let _ = (interface.vtable().QueryStatus)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Exec)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleContainer>();
            let _ = (interface.vtable().EnumObjects)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().LockContainer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IParseDisplayName>();
            let _ = (interface.vtable().ParseDisplayName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleControl>();
            let _ = (interface.vtable().GetControlInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnMnemonic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnAmbientPropertyChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FreezeEvents)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleControlSite>();
            let _ = (interface.vtable().OnControlInfoChanged)(interface.as_raw());
            let _ = (interface.vtable().LockInPlaceActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtendedControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransformCoords)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShowPropertyFrame)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IOleDocument>();
            let _ = (interface.vtable().CreateView)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDocMiscStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumViews)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleDocumentSite>();
            let _ = (interface.vtable().ActivateMe)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleDocumentView>();
            let _ = (interface.vtable().SetInPlaceSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInPlaceSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRectComplex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UIActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Open)(interface.as_raw());
            let _ = (interface.vtable().CloseView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveViewState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyViewState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleInPlaceActiveObject>();
            let _ = (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnFrameWindowActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDocWindowActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResizeBorder)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnableModeless)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleWindow>();
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContextSensitiveHelp)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleInPlaceFrame>();
            let _ = (interface.vtable().InsertMenus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetMenu)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveMenus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStatusText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableModeless)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleInPlaceUIWindow>();
            let _ = (interface.vtable().GetBorder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestBorderSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBorderSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActiveObject)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleInPlaceObject>();
            let _ = (interface.vtable().InPlaceDeactivate)(interface.as_raw());
            let _ = (interface.vtable().UIDeactivate)(interface.as_raw());
            let _ = (interface.vtable().SetObjectRects)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReactivateAndUndo)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IOleInPlaceObjectWindowless>();
            let _ = (interface.vtable().OnWindowMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDropTarget)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleInPlaceSite>();
            let _ = (interface.vtable().CanInPlaceActivate)(interface.as_raw());
            let _ = (interface.vtable().OnInPlaceActivate)(interface.as_raw());
            let _ = (interface.vtable().OnUIActivate)(interface.as_raw());
            let _ = (interface.vtable().GetWindowContext)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Scroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnUIDeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnInPlaceDeactivate)(interface.as_raw());
            let _ = (interface.vtable().DiscardUndoState)(interface.as_raw());
            let _ = (interface.vtable().DeactivateAndUndo)(interface.as_raw());
            let _ = (interface.vtable().OnPosRectChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleInPlaceSiteEx>();
            let _ = (interface.vtable().OnInPlaceActivateEx)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnInPlaceDeactivateEx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestUIActivate)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IOleInPlaceSiteWindowless>();
            let _ = (interface.vtable().CanWindowlessActivate)(interface.as_raw());
            let _ = (interface.vtable().GetCapture)(interface.as_raw());
            let _ = (interface.vtable().SetCapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFocus)(interface.as_raw());
            let _ = (interface.vtable().SetFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDC)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseDC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvalidateRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InvalidateRgn)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ScrollRect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AdjustRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDefWindowMessage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleItemContainer>();
            let _ = (interface.vtable().GetObject)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetObjectStorage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsRunning)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleLink>();
            let _ = (interface.vtable().SetUpdateOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUpdateOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceMoniker)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSourceMoniker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSourceDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourceDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BindToSource)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BindIfRunning)(interface.as_raw());
            let _ = (interface.vtable().GetBoundSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnbindSource)(interface.as_raw());
            let _ = (interface.vtable().Update)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleObject>();
            let _ = (interface.vtable().SetClientSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClientSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHostNames)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMoniker)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetMoniker)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitFromData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetClipboardData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DoVerb)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EnumVerbs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Update)(interface.as_raw());
            let _ = (interface.vtable().IsUpToDate)(interface.as_raw());
            let _ = (interface.vtable().GetUserClassID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetExtent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetExtent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumAdvise)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMiscStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetColorScheme)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleParentUndoUnit>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindUnit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParentState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleUndoUnit>();
            let _ = (interface.vtable().Do)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUnitType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnNextAdd)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IOleUILinkContainerA>();
            let _ = (interface.vtable().GetNextLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLinkUpdateOptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLinkUpdateOptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLinkSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLinkSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLinkSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateLink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelLink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleUILinkContainerW>();
            let _ = (interface.vtable().GetNextLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLinkUpdateOptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLinkUpdateOptions)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetLinkSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLinkSource)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenLinkSource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateLink)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CancelLink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleUILinkInfoA>();
            let _ = (interface.vtable().GetLastUpdate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleUILinkInfoW>();
            let _ = (interface.vtable().GetLastUpdate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleUIObjInfoA>();
            let _ = (interface.vtable().GetObjectInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConvertInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetViewInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleUIObjInfoW>();
            let _ = (interface.vtable().GetObjectInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetConvertInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ConvertObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetViewInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IOleUndoManager>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOpenParentState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiscardFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UndoTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RedoTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumUndoable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumRedoable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastUndoDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastRedoDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPerPropertyBrowsing>();
            let _ = (interface.vtable().GetDisplayString)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MapPropertyToPage)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPredefinedStrings)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPredefinedValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistPropertyBag>();
            let _ = (interface.vtable().InitNew)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersist>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPersistPropertyBag2>();
            let _ = (interface.vtable().InitNew)(interface.as_raw());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsDirty)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPicture>();
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hPal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Render)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().set_hPal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurDC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectPicture)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KeepOriginalFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeepOriginalFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PictureChanged)(interface.as_raw());
            let _ = (interface.vtable().SaveAsFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Attributes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPicture2>();
            let _ = (interface.vtable().Handle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().hPal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Render)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().set_hPal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurDC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectPicture)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().KeepOriginalFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeepOriginalFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PictureChanged)(interface.as_raw());
            let _ = (interface.vtable().SaveAsFile)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Attributes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPointerInactive>();
            let _ = (interface.vtable().GetActivationPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnInactiveMouseMove)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnInactiveSetCursor)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrint>();
            let _ = (interface.vtable().SetInitialPageNum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPageInfo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Print)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyNotifySink>();
            let _ = (interface.vtable().OnChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnRequestEdit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyPage>();
            let _ = (interface.vtable().SetPageSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Activate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Deactivate)(interface.as_raw());
            let _ = (interface.vtable().GetPageInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetObjects)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPageDirty)(interface.as_raw());
            let _ = (interface.vtable().Apply)(interface.as_raw());
            let _ = (interface.vtable().Help)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyPage2>();
            let _ = (interface.vtable().EditProperty)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertyPageSite>();
            let _ = (interface.vtable().OnStatusChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLocaleID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPageContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TranslateAccelerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProtectFocus>();
            let _ = (interface.vtable().AllowFocusChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProtectedModeMenuServices>();
            let _ = (interface.vtable().CreateMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadMenu)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().LoadMenuID)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProvideClassInfo>();
            let _ = (interface.vtable().GetClassInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProvideClassInfo2>();
            let _ = (interface.vtable().GetGUID)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProvideMultipleClassInfo>();
            let _ = (interface.vtable().GetMultiTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInfoOfIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProvideRuntimeContext>();
            let _ = (interface.vtable().GetCurrentSourceContext)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IQuickActivate>();
            let _ = (interface.vtable().QuickActivate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetContentExtent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentExtent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRecordInfo>();
            let _ = (interface.vtable().RecordInit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecordClear)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecordCopy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetField)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldNoCopy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PutField)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PutFieldNoCopy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFieldNames)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsMatchingType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecordCreate)(interface.as_raw());
            let _ = (interface.vtable().RecordCreateCopy)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RecordDestroy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISimpleFrameSite>();
            let _ = (interface.vtable().PreMessageFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PostMessageFilter)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpecifyPropertyPages>();
            let _ = (interface.vtable().GetPages)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeChangeEvents>();
            let _ = (interface.vtable().RequestTypeChange)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AfterTypeChange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeFactory>();
            let _ = (interface.vtable().CreateFromTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITypeMarshal>();
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Marshal)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unmarshal)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Free)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBFormat>();
            let _ = (interface.vtable().Format)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBGetControl>();
            let _ = (interface.vtable().EnumControls)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVariantChangeType>();
            let _ = (interface.vtable().ChangeType)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewObject>();
            let _ = (interface.vtable().Draw)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetColorSet)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Freeze)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Unfreeze)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAdvise)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAdvise)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewObject2>();
            let _ = (interface.vtable().GetExtent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IViewObjectEx>();
            let _ = (interface.vtable().GetRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetViewStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryHitPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryHitRect)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNaturalExtent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IZoomEvents>();
            let _ = (interface.vtable().OnZoomPercentChanged)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        449,
        "every cataloged Windows.Win32.System.Ole COM method and required base vtable slot was dispatched"
    );
}
