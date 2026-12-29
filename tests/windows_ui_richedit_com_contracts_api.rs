#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Controls::RichEdit::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IRichEditOle,
    IRichEditOleCallback,
    IRicheditUiaOverrides,
    ITextDocument,
    IDispatch,
    ITextDocument2,
    ITextDocument2Old,
    ITextFont,
    ITextFont2,
    ITextHost,
    ITextHost2,
    ITextPara,
    ITextPara2,
    ITextRange,
    ITextRange2,
    ITextSelection,
    ITextRow,
    ITextServices,
    ITextServices2,
    ITextStory,
    ITextStoryRanges,
    ITextStoryRanges2,
    ITextStrings
)]
#[derive(Default)]
struct RichEditContractMock {
    invocations: AtomicUsize,
}

impl RichEditContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(RichEditContractMock_Impl);

impl IRichEditOle_Impl for RichEditContractMock_Impl {
    fn GetClientSite(&self) -> windows_core::Result<windows::Win32::System::Ole::IOleClientSite> {
        self.not_implemented()
    }
    fn GetObjectCount(&self) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetLinkCount(&self) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetObject(
        &self,
        iob: i32,
        lpreobject: *mut REOBJECT,
        dwflags: RICH_EDIT_GET_OBJECT_FLAGS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertObject(&self, lpreobject: *mut REOBJECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertObject(
        &self,
        iob: i32,
        rclsidnew: *const windows_core::GUID,
        lpstrusertypenew: &windows_core::PCSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ActivateAs(
        &self,
        rclsid: *const windows_core::GUID,
        rclsidas: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHostNames(
        &self,
        lpstrcontainerapp: &windows_core::PCSTR,
        lpstrcontainerobj: &windows_core::PCSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLinkAvailable(
        &self,
        iob: i32,
        favailable: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDvaspect(&self, iob: i32, dvaspect: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HandsOffStorage(&self, iob: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveCompleted(
        &self,
        iob: i32,
        lpstg: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InPlaceDeactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContextSensitiveHelp(&self, fentermode: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClipboardData(
        &self,
        lpchrg: *mut CHARRANGE,
        reco: u32,
        lplpdataobj: windows_core::OutRef<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImportDataObject(
        &self,
        lpdataobj: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        cf: u16,
        hmetapict: windows::Win32::Foundation::HGLOBAL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRichEditOleCallback_Impl for RichEditContractMock_Impl {
    fn GetNewStorage(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Com::StructuredStorage::IStorage> {
        self.not_implemented()
    }
    fn GetInPlaceContext(
        &self,
        lplpframe: windows_core::OutRef<'_, windows::Win32::System::Ole::IOleInPlaceFrame>,
        lplpdoc: windows_core::OutRef<'_, windows::Win32::System::Ole::IOleInPlaceUIWindow>,
        lpframeinfo: *mut windows::Win32::System::Ole::OLEINPLACEFRAMEINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowContainerUI(&self, fshow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryInsertObject(
        &self,
        lpclsid: *mut windows_core::GUID,
        lpstg: windows_core::Ref<'_, windows::Win32::System::Com::StructuredStorage::IStorage>,
        cp: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteObject(
        &self,
        lpoleobj: windows_core::Ref<'_, windows::Win32::System::Ole::IOleObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryAcceptData(
        &self,
        lpdataobj: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        lpcfformat: *mut u16,
        reco: windows::Win32::System::SystemServices::RECO_FLAGS,
        freally: windows_core::BOOL,
        hmetapict: windows::Win32::Foundation::HGLOBAL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContextSensitiveHelp(&self, fentermode: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClipboardData(
        &self,
        lpchrg: *mut CHARRANGE,
        reco: u32,
        lplpdataobj: windows_core::OutRef<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDragDropEffect(
        &self,
        fdrag: windows_core::BOOL,
        grfkeystate: windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS,
        pdweffect: *mut windows::Win32::System::Ole::DROPEFFECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContextMenu(
        &self,
        seltype: RICH_EDIT_GET_CONTEXT_MENU_SEL_TYPE,
        lpoleobj: windows_core::Ref<'_, windows::Win32::System::Ole::IOleObject>,
        lpchrg: *mut CHARRANGE,
        lphmenu: *mut windows::Win32::UI::WindowsAndMessaging::HMENU,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRicheditUiaOverrides_Impl for RichEditContractMock_Impl {
    fn GetPropertyOverrideValue(
        &self,
        propertyid: i32,
        pretvalue: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextDocument_Impl for RichEditContractMock_Impl {
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSelection(&self) -> windows_core::Result<ITextSelection> {
        self.not_implemented()
    }
    fn GetStoryCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetStoryRanges(&self) -> windows_core::Result<ITextStoryRanges> {
        self.not_implemented()
    }
    fn GetSaved(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSaved(&self, value: tomConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultTabStop(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetDefaultTabStop(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn New(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Open(
        &self,
        pvar: *const windows::Win32::System::Variant::VARIANT,
        flags: tomConstants,
        codepage: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(
        &self,
        pvar: *const windows::Win32::System::Variant::VARIANT,
        flags: tomConstants,
        codepage: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Freeze(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Unfreeze(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn BeginEditCollection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndEditCollection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Undo(&self, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Redo(&self, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Range(&self, cpactive: i32, cpanchor: i32) -> windows_core::Result<ITextRange> {
        self.not_implemented()
    }
    fn RangeFromPoint(&self, x: i32, y: i32) -> windows_core::Result<ITextRange> {
        self.not_implemented()
    }
}

impl ITextDocument2_Impl for RichEditContractMock_Impl {
    fn GetCaretType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCaretType(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplays(&self) -> windows_core::Result<ITextDisplays> {
        self.not_implemented()
    }
    fn GetDocumentFont(&self) -> windows_core::Result<ITextFont2> {
        self.not_implemented()
    }
    fn SetDocumentFont(
        &self,
        pfont: windows_core::Ref<'_, ITextFont2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDocumentPara(&self) -> windows_core::Result<ITextPara2> {
        self.not_implemented()
    }
    fn SetDocumentPara(
        &self,
        ppara: windows_core::Ref<'_, ITextPara2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEastAsianFlags(&self) -> windows_core::Result<tomConstants> {
        self.not_implemented()
    }
    fn GetGenerator(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetIMEInProgress(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotificationMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetNotificationMode(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelection2(&self) -> windows_core::Result<ITextSelection2> {
        self.not_implemented()
    }
    fn GetStoryRanges2(&self) -> windows_core::Result<ITextStoryRanges2> {
        self.not_implemented()
    }
    fn GetTypographyOptions(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetWindow(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn AttachMsgFilter(
        &self,
        pfilter: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckTextLimit(&self, cch: i32, pcch: *const i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCallManager(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetClientRect(
        &self,
        r#type: tomConstants,
        pleft: *mut i32,
        ptop: *mut i32,
        pright: *mut i32,
        pbottom: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffectColor(&self, index: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetImmContext(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn GetPreferredFont(
        &self,
        cp: i32,
        charrep: i32,
        options: i32,
        curcharrep: i32,
        curfontsize: i32,
        pbstr: *mut windows_core::BSTR,
        ppitchandfamily: *mut i32,
        pnewfontsize: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(&self, r#type: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetStrings(&self) -> windows_core::Result<ITextStrings> {
        self.not_implemented()
    }
    fn Notify(&self, notify: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Range2(&self, cpactive: i32, cpanchor: i32) -> windows_core::Result<ITextRange2> {
        self.not_implemented()
    }
    fn RangeFromPoint2(&self, x: i32, y: i32, r#type: i32) -> windows_core::Result<ITextRange2> {
        self.not_implemented()
    }
    fn ReleaseCallManager(
        &self,
        pvoid: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseImmContext(&self, context: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEffectColor(&self, index: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperty(&self, r#type: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTypographyOptions(&self, options: i32, mask: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SysBeep(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateWindow(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMathProperties(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMathProperties(&self, options: i32, mask: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetActiveStory(&self) -> windows_core::Result<ITextStory> {
        self.not_implemented()
    }
    fn SetActiveStory(
        &self,
        pstory: windows_core::Ref<'_, ITextStory>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMainStory(&self) -> windows_core::Result<ITextStory> {
        self.not_implemented()
    }
    fn GetNewStory(&self) -> windows_core::Result<ITextStory> {
        self.not_implemented()
    }
    fn GetStory(&self, index: i32) -> windows_core::Result<ITextStory> {
        self.not_implemented()
    }
}

impl ITextDocument2Old_Impl for RichEditContractMock_Impl {
    fn AttachMsgFilter(
        &self,
        pfilter: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEffectColor(
        &self,
        index: i32,
        cr: windows::Win32::Foundation::COLORREF,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffectColor(
        &self,
        index: i32,
    ) -> windows_core::Result<windows::Win32::Foundation::COLORREF> {
        self.not_implemented()
    }
    fn GetCaretType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCaretType(&self, carettype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImmContext(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn ReleaseImmContext(&self, context: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPreferredFont(
        &self,
        cp: i32,
        charrep: i32,
        option: i32,
        charrepcur: i32,
        curfontsize: i32,
        pbstr: *mut windows_core::BSTR,
        ppitchandfamily: *mut i32,
        pnewfontsize: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNotificationMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetNotificationMode(&self, mode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClientRect(
        &self,
        r#type: i32,
        pleft: *mut i32,
        ptop: *mut i32,
        pright: *mut i32,
        pbottom: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSelection2(&self) -> windows_core::Result<ITextSelection> {
        self.not_implemented()
    }
    fn GetWindow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetFEFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UpdateWindow(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckTextLimit(&self, cch: i32, pcch: *const i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IMEInProgress(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SysBeep(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(&self, mode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Notify(&self, notify: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDocumentFont(&self) -> windows_core::Result<ITextFont> {
        self.not_implemented()
    }
    fn GetDocumentPara(&self) -> windows_core::Result<ITextPara> {
        self.not_implemented()
    }
    fn GetCallManager(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn ReleaseCallManager(
        &self,
        pvoid: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextFont_Impl for RichEditContractMock_Impl {
    fn GetDuplicate(&self) -> windows_core::Result<ITextFont> {
        self.not_implemented()
    }
    fn SetDuplicate(&self, pfont: windows_core::Ref<'_, ITextFont>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanChange(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsEqual(&self, pfont: windows_core::Ref<'_, ITextFont>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Reset(&self, value: tomConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStyle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetStyle(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllCaps(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAllCaps(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAnimation(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAnimation(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBackColor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBackColor(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBold(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBold(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEmboss(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEmboss(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetForeColor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetForeColor(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHidden(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHidden(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEngrave(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEngrave(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItalic(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetItalic(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKerning(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetKerning(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLanguageID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLanguageID(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOutline(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOutline(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPosition(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetPosition(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProtected(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetProtected(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetShadow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetShadow(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSize(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetSize(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSmallCaps(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSmallCaps(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpacing(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetSpacing(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStrikeThrough(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetStrikeThrough(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubscript(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSubscript(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSuperscript(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSuperscript(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUnderline(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetUnderline(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWeight(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetWeight(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextFont2_Impl for RichEditContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetAutoLigatures(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAutoLigatures(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAutospaceAlpha(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAutospaceAlpha(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAutospaceNumeric(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAutospaceNumeric(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAutospaceParens(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAutospaceParens(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCharRep(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCharRep(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCompressionMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCompressionMode(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCookie(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCookie(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDoubleStrike(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDoubleStrike(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDuplicate2(&self) -> windows_core::Result<ITextFont2> {
        self.not_implemented()
    }
    fn SetDuplicate2(&self, pfont: windows_core::Ref<'_, ITextFont2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLinkType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetMathZone(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMathZone(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModWidthPairs(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetModWidthPairs(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModWidthSpace(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetModWidthSpace(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOldNumbers(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOldNumbers(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOverlapping(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOverlapping(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPositionSubSuper(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPositionSubSuper(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetScaling(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetScaling(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpaceExtension(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetSpaceExtension(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUnderlinePositionMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetUnderlinePositionMode(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffects(&self, pvalue: *mut i32, pmask: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffects2(&self, pvalue: *mut i32, pmask: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(&self, r#type: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetPropertyInfo(
        &self,
        index: i32,
        ptype: *mut i32,
        pvalue: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEqual2(&self, pfont: windows_core::Ref<'_, ITextFont2>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEffects(&self, value: i32, mask: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEffects2(&self, value: i32, mask: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperty(&self, r#type: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextHost_Impl for RichEditContractMock_Impl {
    fn TxGetDC(&self) -> windows::Win32::Graphics::Gdi::HDC {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxReleaseDC(&self, hdc: windows::Win32::Graphics::Gdi::HDC) -> i32 {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxShowScrollBar(&self, fnbar: i32, fshow: windows_core::BOOL) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxEnableScrollBar(
        &self,
        fusbflags: windows::Win32::UI::WindowsAndMessaging::SCROLLBAR_CONSTANTS,
        fuarrowflags: i32,
    ) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxSetScrollRange(
        &self,
        fnbar: i32,
        nminpos: i32,
        nmaxpos: i32,
        fredraw: windows_core::BOOL,
    ) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxSetScrollPos(
        &self,
        fnbar: i32,
        npos: i32,
        fredraw: windows_core::BOOL,
    ) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxInvalidateRect(
        &self,
        prc: *mut windows::Win32::Foundation::RECT,
        fmode: windows_core::BOOL,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TxViewChange(&self, fupdate: windows_core::BOOL) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TxCreateCaret(
        &self,
        hbmp: windows::Win32::Graphics::Gdi::HBITMAP,
        xwidth: i32,
        yheight: i32,
    ) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxShowCaret(&self, fshow: windows_core::BOOL) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxSetCaretPos(&self, x: i32, y: i32) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxSetTimer(&self, idtimer: u32, utimeout: u32) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxKillTimer(&self, idtimer: u32) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TxScrollWindowEx(
        &self,
        dx: i32,
        dy: i32,
        lprcscroll: *mut windows::Win32::Foundation::RECT,
        lprcclip: *mut windows::Win32::Foundation::RECT,
        hrgnupdate: windows::Win32::Graphics::Gdi::HRGN,
        lprcupdate: *mut windows::Win32::Foundation::RECT,
        fuscroll: windows::Win32::UI::WindowsAndMessaging::SCROLL_WINDOW_FLAGS,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TxSetCapture(&self, fcapture: windows_core::BOOL) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TxSetFocus(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TxSetCursor(
        &self,
        hcur: windows::Win32::UI::WindowsAndMessaging::HCURSOR,
        ftext: windows_core::BOOL,
    ) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TxScreenToClient(&self, lppt: *mut windows::Win32::Foundation::POINT) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxClientToScreen(&self, lppt: *mut windows::Win32::Foundation::POINT) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxActivate(&self, ploldstate: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxDeactivate(&self, lnewstate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetClientRect(
        &self,
        prc: *mut windows::Win32::Foundation::RECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetViewInset(
        &self,
        prc: *mut windows::Win32::Foundation::RECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetCharFormat(&self, ppcf: *const *const CHARFORMATW) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetParaFormat(&self, pppf: *const *const PARAFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetSysColor(
        &self,
        nindex: windows::Win32::Graphics::Gdi::SYS_COLOR_INDEX,
    ) -> windows::Win32::Foundation::COLORREF {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxGetBackStyle(&self, pstyle: *mut TXTBACKSTYLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetMaxLength(&self, plength: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetScrollBars(&self, pdwscrollbar: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetPasswordChar(&self) -> windows_core::Result<i8> {
        self.not_implemented()
    }
    fn TxGetAcceleratorPos(&self, pcp: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetExtent(
        &self,
        lpextent: *mut windows::Win32::Foundation::SIZE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTxCharFormatChange(&self, pcf: *const CHARFORMATW) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTxParaFormatChange(&self, ppf: *const PARAFORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetPropertyBits(&self, dwmask: u32, pdwbits: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxNotify(&self, inotify: u32, pv: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxImmGetContext(&self) -> windows::Win32::UI::Input::Ime::HIMC {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxImmReleaseContext(&self, himc: windows::Win32::UI::Input::Ime::HIMC) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TxGetSelectionBarWidth(&self, lselbarwidth: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextHost2_Impl for RichEditContractMock_Impl {
    fn TxIsDoubleClickPending(&self) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxGetWindow(
        &self,
        phwnd: *mut windows::Win32::Foundation::HWND,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxSetForegroundWindow(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetPalette(&self) -> windows::Win32::Graphics::Gdi::HPALETTE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxGetEastAsianFlags(&self, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxSetCursor2(
        &self,
        hcur: windows::Win32::UI::WindowsAndMessaging::HCURSOR,
        btext: windows_core::BOOL,
    ) -> windows::Win32::UI::WindowsAndMessaging::HCURSOR {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn TxFreeTextServicesNotification(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn TxGetEditStyle(&self, dwitem: u32, pdwdata: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetWindowStyles(
        &self,
        pdwstyle: *mut u32,
        pdwexstyle: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxShowDropCaret(
        &self,
        fshow: windows_core::BOOL,
        hdc: windows::Win32::Graphics::Gdi::HDC,
        prc: *mut windows::Win32::Foundation::RECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxDestroyCaret(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetHorzExtent(&self, plhorzextent: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextPara_Impl for RichEditContractMock_Impl {
    fn GetDuplicate(&self) -> windows_core::Result<ITextPara> {
        self.not_implemented()
    }
    fn SetDuplicate(&self, ppara: windows_core::Ref<'_, ITextPara>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanChange(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsEqual(&self, ppara: windows_core::Ref<'_, ITextPara>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Reset(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStyle(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetStyle(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlignment(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAlignment(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHyphenation(&self) -> windows_core::Result<tomConstants> {
        self.not_implemented()
    }
    fn SetHyphenation(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFirstLineIndent(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn GetKeepTogether(&self) -> windows_core::Result<tomConstants> {
        self.not_implemented()
    }
    fn SetKeepTogether(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeepWithNext(&self) -> windows_core::Result<tomConstants> {
        self.not_implemented()
    }
    fn SetKeepWithNext(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLeftIndent(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn GetLineSpacing(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn GetLineSpacingRule(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetListAlignment(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetListAlignment(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetListLevelIndex(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetListLevelIndex(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetListStart(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetListStart(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetListTab(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetListTab(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetListType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetListType(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNoLineNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetNoLineNumber(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageBreakBefore(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPageBreakBefore(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRightIndent(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetRightIndent(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIndents(&self, first: f32, left: f32, right: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLineSpacing(&self, rule: i32, spacing: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpaceAfter(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetSpaceAfter(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpaceBefore(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetSpaceBefore(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWidowControl(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetWidowControl(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTabCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AddTab(&self, tbpos: f32, tbalign: i32, tbleader: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearAllTabs(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteTab(&self, tbpos: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTab(
        &self,
        itab: i32,
        ptbpos: *mut f32,
        ptbalign: *mut i32,
        ptbleader: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextPara2_Impl for RichEditContractMock_Impl {
    fn GetBorders(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetDuplicate2(&self) -> windows_core::Result<ITextPara2> {
        self.not_implemented()
    }
    fn SetDuplicate2(&self, ppara: windows_core::Ref<'_, ITextPara2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFontAlignment(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFontAlignment(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHangingPunctuation(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHangingPunctuation(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSnapToGrid(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSnapToGrid(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTrimPunctuationAtStart(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTrimPunctuationAtStart(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEffects(&self, pvalue: *mut i32, pmask: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(&self, r#type: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsEqual2(&self, ppara: windows_core::Ref<'_, ITextPara2>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEffects(&self, value: i32, mask: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperty(&self, r#type: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextRange_Impl for RichEditContractMock_Impl {
    fn GetText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetText(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChar(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetChar(&self, char: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDuplicate(&self) -> windows_core::Result<ITextRange> {
        self.not_implemented()
    }
    fn GetFormattedText(&self) -> windows_core::Result<ITextRange> {
        self.not_implemented()
    }
    fn SetFormattedText(
        &self,
        prange: windows_core::Ref<'_, ITextRange>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStart(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetStart(&self, cpfirst: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnd(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEnd(&self, cplim: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFont(&self) -> windows_core::Result<ITextFont> {
        self.not_implemented()
    }
    fn SetFont(&self, pfont: windows_core::Ref<'_, ITextFont>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPara(&self) -> windows_core::Result<ITextPara> {
        self.not_implemented()
    }
    fn SetPara(&self, ppara: windows_core::Ref<'_, ITextPara>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStoryLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetStoryType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Collapse(&self, bstart: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Expand(&self, unit: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetIndex(&self, unit: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetIndex(&self, unit: i32, index: i32, extend: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRange(&self, cpanchor: i32, cpactive: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InRange(&self, prange: windows_core::Ref<'_, ITextRange>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InStory(&self, prange: windows_core::Ref<'_, ITextRange>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IsEqual(&self, prange: windows_core::Ref<'_, ITextRange>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Select(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartOf(&self, unit: i32, extend: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EndOf(&self, unit: i32, extend: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Move(&self, unit: i32, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveStart(&self, unit: i32, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveEnd(&self, unit: i32, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveWhile(
        &self,
        cset: *const windows::Win32::System::Variant::VARIANT,
        count: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveStartWhile(
        &self,
        cset: *const windows::Win32::System::Variant::VARIANT,
        count: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveEndWhile(
        &self,
        cset: *const windows::Win32::System::Variant::VARIANT,
        count: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveUntil(
        &self,
        cset: *const windows::Win32::System::Variant::VARIANT,
        count: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveStartUntil(
        &self,
        cset: *const windows::Win32::System::Variant::VARIANT,
        count: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveEndUntil(
        &self,
        cset: *const windows::Win32::System::Variant::VARIANT,
        count: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FindText(
        &self,
        bstr: &windows_core::BSTR,
        count: i32,
        flags: tomConstants,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FindTextStart(
        &self,
        bstr: &windows_core::BSTR,
        count: i32,
        flags: tomConstants,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FindTextEnd(
        &self,
        bstr: &windows_core::BSTR,
        count: i32,
        flags: tomConstants,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Delete(&self, unit: i32, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Cut(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Copy(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Paste(
        &self,
        pvar: *const windows::Win32::System::Variant::VARIANT,
        format: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanPaste(
        &self,
        pvar: *const windows::Win32::System::Variant::VARIANT,
        format: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CanEdit(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ChangeCase(&self, r#type: tomConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPoint(
        &self,
        r#type: tomConstants,
        px: *mut i32,
        py: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPoint(
        &self,
        x: i32,
        y: i32,
        r#type: tomConstants,
        extend: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScrollIntoView(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEmbeddedObject(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ITextRange2_Impl for RichEditContractMock_Impl {
    fn GetCch(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetCells(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetColumn(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetDuplicate2(&self) -> windows_core::Result<ITextRange2> {
        self.not_implemented()
    }
    fn GetFont2(&self) -> windows_core::Result<ITextFont2> {
        self.not_implemented()
    }
    fn SetFont2(&self, pfont: windows_core::Ref<'_, ITextFont2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFormattedText2(&self) -> windows_core::Result<ITextRange2> {
        self.not_implemented()
    }
    fn SetFormattedText2(
        &self,
        prange: windows_core::Ref<'_, ITextRange2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGravity(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetGravity(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPara2(&self) -> windows_core::Result<ITextPara2> {
        self.not_implemented()
    }
    fn SetPara2(&self, ppara: windows_core::Ref<'_, ITextPara2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRow(&self) -> windows_core::Result<ITextRow> {
        self.not_implemented()
    }
    fn GetStartPara(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetTable(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetURL(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetURL(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSubrange(&self, cp1: i32, cp2: i32, activate: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BuildUpMath(&self, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteSubrange(&self, cpfirst: i32, cplim: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Find(
        &self,
        prange: windows_core::Ref<'_, ITextRange2>,
        count: i32,
        flags: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetChar2(&self, pchar: *mut i32, offset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDropCap(&self, pcline: *mut i32, pposition: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInlineObject(
        &self,
        ptype: *mut i32,
        palign: *mut i32,
        pchar: *mut i32,
        pchar1: *mut i32,
        pchar2: *mut i32,
        pcount: *mut i32,
        ptexstyle: *mut i32,
        pccol: *mut i32,
        plevel: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(&self, r#type: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetRect(
        &self,
        r#type: i32,
        pleft: *mut i32,
        ptop: *mut i32,
        pright: *mut i32,
        pbottom: *mut i32,
        phit: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubrange(
        &self,
        isubrange: i32,
        pcpfirst: *mut i32,
        pcplim: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetText2(&self, flags: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn HexToUnicode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertTable(&self, ccol: i32, crow: i32, autofit: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Linearize(&self, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetActiveSubrange(&self, cpanchor: i32, cpactive: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDropCap(&self, cline: i32, position: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperty(&self, r#type: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetText2(&self, flags: i32, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnicodeToHex(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInlineObject(
        &self,
        r#type: i32,
        align: i32,
        char: i32,
        char1: i32,
        char2: i32,
        count: i32,
        texstyle: i32,
        ccol: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMathFunctionType(&self, bstr: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InsertImage(
        &self,
        width: i32,
        height: i32,
        ascent: i32,
        r#type: i32,
        bstralttext: &windows_core::BSTR,
        pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextSelection_Impl for RichEditContractMock_Impl {
    fn GetFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFlags(&self, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveLeft(&self, unit: i32, count: i32, extend: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveRight(&self, unit: i32, count: i32, extend: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveUp(&self, unit: i32, count: i32, extend: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveDown(&self, unit: i32, count: i32, extend: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn HomeKey(&self, unit: tomConstants, extend: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EndKey(&self, unit: i32, extend: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TypeText(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextRow_Impl for RichEditContractMock_Impl {
    fn GetAlignment(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAlignment(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellCount(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellCountCache(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellCountCache(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellIndex(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellIndex(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellMargin(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellMargin(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHeight(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHeight(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIndent(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetIndent(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeepTogether(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetKeepTogether(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeepWithNext(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetKeepWithNext(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNestLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetRTL(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRTL(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellAlignment(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellAlignment(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellColorBack(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellColorBack(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellColorFore(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellColorFore(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellMergeFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellMergeFlags(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellShading(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellShading(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellVerticalText(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellVerticalText(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellWidth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCellWidth(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellBorderColors(
        &self,
        pcrleft: *mut i32,
        pcrtop: *mut i32,
        pcrright: *mut i32,
        pcrbottom: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCellBorderWidths(
        &self,
        pduleft: *mut i32,
        pdutop: *mut i32,
        pduright: *mut i32,
        pdubottom: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCellBorderColors(
        &self,
        crleft: i32,
        crtop: i32,
        crright: i32,
        crbottom: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCellBorderWidths(
        &self,
        duleft: i32,
        dutop: i32,
        duright: i32,
        dubottom: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Apply(&self, crow: i32, flags: tomConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanChange(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetProperty(&self, r#type: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Insert(&self, crow: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEqual(&self, prow: windows_core::Ref<'_, ITextRow>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Reset(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperty(&self, r#type: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextServices_Impl for RichEditContractMock_Impl {
    fn TxSendMessage(
        &self,
        msg: u32,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
        plresult: *mut windows::Win32::Foundation::LRESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxDraw(
        &self,
        dwdrawaspect: windows::Win32::System::Com::DVASPECT,
        lindex: i32,
        pvaspect: *mut core::ffi::c_void,
        ptd: *mut windows::Win32::System::Com::DVTARGETDEVICE,
        hdcdraw: windows::Win32::Graphics::Gdi::HDC,
        hictargetdev: windows::Win32::Graphics::Gdi::HDC,
        lprcbounds: *mut windows::Win32::Foundation::RECTL,
        lprcwbounds: *mut windows::Win32::Foundation::RECTL,
        lprcupdate: *mut windows::Win32::Foundation::RECT,
        pfncontinue: isize,
        dwcontinue: u32,
        lviewid: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetHScroll(
        &self,
        plmin: *mut i32,
        plmax: *mut i32,
        plpos: *mut i32,
        plpage: *mut i32,
        pfenabled: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetVScroll(
        &self,
        plmin: *mut i32,
        plmax: *mut i32,
        plpos: *mut i32,
        plpage: *mut i32,
        pfenabled: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTxSetCursor(
        &self,
        dwdrawaspect: windows::Win32::System::Com::DVASPECT,
        lindex: i32,
        pvaspect: *mut core::ffi::c_void,
        ptd: *mut windows::Win32::System::Com::DVTARGETDEVICE,
        hdcdraw: windows::Win32::Graphics::Gdi::HDC,
        hictargetdev: windows::Win32::Graphics::Gdi::HDC,
        lprcclient: *mut windows::Win32::Foundation::RECT,
        x: i32,
        y: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxQueryHitPoint(
        &self,
        dwdrawaspect: windows::Win32::System::Com::DVASPECT,
        lindex: i32,
        pvaspect: *mut core::ffi::c_void,
        ptd: *mut windows::Win32::System::Com::DVTARGETDEVICE,
        hdcdraw: windows::Win32::Graphics::Gdi::HDC,
        hictargetdev: windows::Win32::Graphics::Gdi::HDC,
        lprcclient: *mut windows::Win32::Foundation::RECT,
        x: i32,
        y: i32,
        phitresult: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTxInPlaceActivate(
        &self,
        prcclient: *mut windows::Win32::Foundation::RECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTxInPlaceDeactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTxUIActivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnTxUIDeactivate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetText(&self, pbstrtext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxSetText(&self, psztext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetCurTargetX(&self, param0: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetBaseLinePos(&self, param0: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetNaturalSize(
        &self,
        dwaspect: u32,
        hdcdraw: windows::Win32::Graphics::Gdi::HDC,
        hictargetdev: windows::Win32::Graphics::Gdi::HDC,
        ptd: *mut windows::Win32::System::Com::DVTARGETDEVICE,
        dwmode: u32,
        psizelextent: *const windows::Win32::Foundation::SIZE,
        pwidth: *mut i32,
        pheight: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetDropTarget(&self) -> windows_core::Result<windows::Win32::System::Ole::IDropTarget> {
        self.not_implemented()
    }
    fn OnTxPropertyBitsChange(&self, dwmask: u32, dwbits: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxGetCachedSize(&self, pdwwidth: *mut u32, pdwheight: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextServices2_Impl for RichEditContractMock_Impl {
    fn TxGetNaturalSize2(
        &self,
        dwaspect: u32,
        hdcdraw: windows::Win32::Graphics::Gdi::HDC,
        hictargetdev: windows::Win32::Graphics::Gdi::HDC,
        ptd: *mut windows::Win32::System::Com::DVTARGETDEVICE,
        dwmode: u32,
        psizelextent: *const windows::Win32::Foundation::SIZE,
        pwidth: *mut i32,
        pheight: *mut i32,
        pascent: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TxDrawD2D(
        &self,
        prendertarget: windows_core::Ref<'_, windows::Win32::Graphics::Direct2D::ID2D1RenderTarget>,
        lprcbounds: *mut windows::Win32::Foundation::RECTL,
        lprcupdate: *mut windows::Win32::Foundation::RECT,
        lviewid: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextStory_Impl for RichEditContractMock_Impl {
    fn GetActive(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetActive(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplay(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetIndex(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetType(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProperty(&self, r#type: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetRange(&self, cpactive: i32, cpanchor: i32) -> windows_core::Result<ITextRange2> {
        self.not_implemented()
    }
    fn GetText(&self, flags: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFormattedText(
        &self,
        punk: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperty(&self, r#type: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetText(&self, flags: i32, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextStoryRanges_Impl for RichEditContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<ITextRange> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ITextStoryRanges2_Impl for RichEditContractMock_Impl {
    fn Item2(&self, index: i32) -> windows_core::Result<ITextRange2> {
        self.not_implemented()
    }
}

impl ITextStrings_Impl for RichEditContractMock_Impl {
    fn Item(&self, index: i32) -> windows_core::Result<ITextRange2> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(
        &self,
        prange: windows_core::Ref<'_, ITextRange2>,
        istring: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cat2(&self, istring: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CatTop2(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteRange(&self, prange: windows_core::Ref<'_, ITextRange2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncodeFunction(
        &self,
        r#type: i32,
        align: i32,
        char: i32,
        char1: i32,
        char2: i32,
        count: i32,
        texstyle: i32,
        ccol: i32,
        prange: windows_core::Ref<'_, ITextRange2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCch(&self, istring: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InsertNullStr(&self, istring: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveBoundary(&self, istring: i32, cch: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrefixTop(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, istring: i32, cstring: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetFormattedText(
        &self,
        pranged: windows_core::Ref<'_, ITextRange2>,
        pranges: windows_core::Ref<'_, ITextRange2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOpCp(&self, istring: i32, cp: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuffixTop(
        &self,
        bstr: &windows_core::BSTR,
        prange: windows_core::Ref<'_, ITextRange2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Swap(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn richedit_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(RichEditContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IRichEditOle>();
            let _ = (interface.vtable().GetClientSite)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectCount)(interface.as_raw());
            let _ = (interface.vtable().GetLinkCount)(interface.as_raw());
            let _ = (interface.vtable().GetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ActivateAs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetHostNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLinkAvailable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDvaspect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HandsOffStorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaveCompleted)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InPlaceDeactivate)(interface.as_raw());
            let _ =
                (interface.vtable().ContextSensitiveHelp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClipboardData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportDataObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRichEditOleCallback>();
            let _ = (interface.vtable().GetNewStorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInPlaceContext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ShowContainerUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryInsertObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryAcceptData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ContextSensitiveHelp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClipboardData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDragDropEffect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetContextMenu)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRicheditUiaOverrides>();
            let _ = (interface.vtable().GetPropertyOverrideValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITextDocument>();
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStoryCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStoryRanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSaved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSaved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultTabStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultTabStop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().New)(interface.as_raw());
            let _ = (interface.vtable().Open)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Save)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Freeze)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unfreeze)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BeginEditCollection)(interface.as_raw());
            let _ = (interface.vtable().EndEditCollection)(interface.as_raw());
            let _ = (interface.vtable().Undo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Redo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Range)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RangeFromPoint)(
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
            let interface = object.as_interface::<ITextDocument2>();
            let _ = (interface.vtable().GetCaretType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCaretType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplays)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDocumentFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentPara)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDocumentPara)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEastAsianFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGenerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIMEInProgress)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetNotificationMode)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetNotificationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelection2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStoryRanges2)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetTypographyOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AttachMsgFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CheckTextLimit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCallManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClientRect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEffectColor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetImmContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreferredFont)(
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
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStrings)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Range2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RangeFromPoint2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReleaseCallManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseImmContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEffectColor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTypographyOptions)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SysBeep)(interface.as_raw());
            let _ = (interface.vtable().Update)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateWindow)(interface.as_raw());
            let _ = (interface.vtable().GetMathProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMathProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetActiveStory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActiveStory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMainStory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNewStory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITextDocument2Old>();
            let _ = (interface.vtable().AttachMsgFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEffectColor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEffectColor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCaretType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCaretType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImmContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseImmContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreferredFont)(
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
            let _ =
                (interface.vtable().GetNotificationMode)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetNotificationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClientRect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSelection2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFEFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateWindow)(interface.as_raw());
            let _ = (interface.vtable().CheckTextLimit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IMEInProgress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SysBeep)(interface.as_raw());
            let _ = (interface.vtable().Update)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentPara)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCallManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseCallManager)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextFont>();
            let _ = (interface.vtable().GetDuplicate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDuplicate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqual)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAllCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAnimation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAnimation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEmboss)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEmboss)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetForeColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetForeColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEngrave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEngrave)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItalic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetItalic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKerning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKerning)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguageID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLanguageID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOutline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOutline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProtected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProtected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetShadow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetShadow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSmallCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSmallCaps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStrikeThrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStrikeThrough)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubscript)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubscript)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSuperscript)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSuperscript)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUnderline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUnderline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWeight)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextFont2>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAutoLigatures)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoLigatures)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAutospaceAlpha)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutospaceAlpha)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetAutospaceNumeric)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAutospaceNumeric)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAutospaceParens)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutospaceParens)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCharRep)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCharRep)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCompressionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCompressionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCookie)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDoubleStrike)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDoubleStrike)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuplicate2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDuplicate2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLinkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMathZone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMathZone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetModWidthPairs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModWidthPairs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetModWidthSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModWidthSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOldNumbers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOldNumbers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOverlapping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOverlapping)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetPositionSubSuper)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPositionSubSuper)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScaling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScaling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSpaceExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSpaceExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUnderlinePositionMode)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetUnderlinePositionMode)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEffects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEffects2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsEqual2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetEffects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetEffects2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITextHost>();
            let _ = (interface.vtable().TxGetDC)(interface.as_raw());
            let _ = (interface.vtable().TxReleaseDC)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxShowScrollBar)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxEnableScrollBar)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxSetScrollRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxSetScrollPos)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxInvalidateRect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxViewChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxCreateCaret)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxShowCaret)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxSetCaretPos)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxSetTimer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxKillTimer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxScrollWindowEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxSetCapture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxSetFocus)(interface.as_raw());
            let _ = (interface.vtable().TxSetCursor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxScreenToClient)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxClientToScreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxDeactivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetClientRect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetViewInset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetCharFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetParaFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetSysColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetBackStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetMaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetScrollBars)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetPasswordChar)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TxGetAcceleratorPos)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetExtent)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OnTxCharFormatChange)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OnTxParaFormatChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetPropertyBits)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxNotify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxImmGetContext)(interface.as_raw());
            let _ =
                (interface.vtable().TxImmReleaseContext)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().TxGetSelectionBarWidth)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextHost2>();
            let _ = (interface.vtable().TxIsDoubleClickPending)(interface.as_raw());
            let _ = (interface.vtable().TxGetWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxSetForegroundWindow)(interface.as_raw());
            let _ = (interface.vtable().TxGetPalette)(interface.as_raw());
            let _ =
                (interface.vtable().TxGetEastAsianFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxSetCursor2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxFreeTextServicesNotification)(interface.as_raw());
            let _ = (interface.vtable().TxGetEditStyle)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxGetWindowStyles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxShowDropCaret)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxDestroyCaret)(interface.as_raw());
            let _ = (interface.vtable().TxGetHorzExtent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextPara>();
            let _ = (interface.vtable().GetDuplicate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDuplicate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqual)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHyphenation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHyphenation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFirstLineIndent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeepTogether)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeepTogether)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeepWithNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeepWithNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLeftIndent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLineSpacing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLineSpacingRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetListAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetListAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetListLevelIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetListLevelIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetListStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetListStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetListTab)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetListTab)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetListType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetListType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNoLineNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNoLineNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPageBreakBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPageBreakBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRightIndent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRightIndent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIndents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLineSpacing)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSpaceAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSpaceAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSpaceBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSpaceBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetWidowControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWidowControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTabCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddTab)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClearAllTabs)(interface.as_raw());
            let _ = (interface.vtable().DeleteTab)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTab)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITextPara2>();
            let _ = (interface.vtable().GetBorders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuplicate2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDuplicate2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFontAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFontAlignment)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetHangingPunctuation)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetHangingPunctuation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSnapToGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSnapToGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTrimPunctuationAtStart)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTrimPunctuationAtStart)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEffects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsEqual2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetEffects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITextRange>();
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetChar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuplicate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormattedText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormattedText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFont)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPara)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPara)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStoryLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStoryType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Collapse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Expand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InStory)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsEqual)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Select)(interface.as_raw());
            let _ = (interface.vtable().StartOf)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndOf)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Move)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveStart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveEnd)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveWhile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveStartWhile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveEndWhile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveUntil)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveStartUntil)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveEndUntil)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindTextStart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindTextEnd)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Cut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Copy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Paste)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CanPaste)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CanEdit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangeCase)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPoint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetPoint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ScrollIntoView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEmbeddedObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextRange2>();
            let _ = (interface.vtable().GetCch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCells)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuplicate2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFont2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFont2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormattedText2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFormattedText2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGravity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGravity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPara2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPara2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStartPara)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSubrange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BuildUpMath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteSubrange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Find)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetChar2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDropCap)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInlineObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRect)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSubrange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetText2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HexToUnicode)(interface.as_raw());
            let _ = (interface.vtable().InsertTable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Linearize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActiveSubrange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDropCap)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetText2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UnicodeToHex)(interface.as_raw());
            let _ = (interface.vtable().SetInlineObject)(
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
            let _ = (interface.vtable().GetMathFunctionType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertImage)(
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
            let interface = object.as_interface::<ITextSelection>();
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveLeft)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveRight)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveUp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveDown)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HomeKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EndKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TypeText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextRow>();
            let _ = (interface.vtable().GetAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCellCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellCountCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCellCountCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCellIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCellMargin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIndent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIndent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeepTogether)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeepTogether)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeepWithNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeepWithNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNestLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRTL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRTL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCellAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellColorBack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCellColorBack)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellColorFore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCellColorFore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellMergeFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCellMergeFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellShading)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCellShading)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetCellVerticalText)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetCellVerticalText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCellWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCellBorderColors)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCellBorderWidths)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCellBorderColors)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCellBorderWidths)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Apply)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CanChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Insert)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqual)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITextServices>();
            let _ = (interface.vtable().TxSendMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxDraw)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxGetHScroll)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxGetVScroll)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnTxSetCursor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxQueryHitPoint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OnTxInPlaceActivate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnTxInPlaceDeactivate)(interface.as_raw());
            let _ = (interface.vtable().OnTxUIActivate)(interface.as_raw());
            let _ = (interface.vtable().OnTxUIDeactivate)(interface.as_raw());
            let _ = (interface.vtable().TxGetText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxSetText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetCurTargetX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetBaseLinePos)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TxGetNaturalSize)(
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
            let _ = (interface.vtable().TxGetDropTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnTxPropertyBitsChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxGetCachedSize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITextServices2>();
            let _ = (interface.vtable().TxGetNaturalSize2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TxDrawD2D)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITextStory>();
            let _ = (interface.vtable().GetActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFormattedText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITextStoryRanges>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextStoryRanges2>();
            let _ = (interface.vtable().Item2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ITextStrings>();
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Append)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Cat2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CatTop2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EncodeFunction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertNullStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveBoundary)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PrefixTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetFormattedText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOpCp)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SuffixTop)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Swap)(interface.as_raw());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        534,
        "every cataloged Windows.Win32.UI.Controls.RichEdit COM method and required base vtable slot was dispatched"
    );
}
