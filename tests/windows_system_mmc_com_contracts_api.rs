#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::System::Mmc::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    Column,
    IDispatch,
    Columns,
    ContextMenu,
    Document,
    Extension,
    Extensions,
    Frame,
    IColumnData,
    IComponent,
    IComponent2,
    IComponentData,
    IComponentData2,
    IConsole,
    IConsole2,
    IConsole3,
    IConsoleNameSpace,
    IConsoleNameSpace2,
    IConsolePower,
    IConsolePowerSink,
    IConsoleVerb,
    IContextMenuCallback,
    IContextMenuCallback2,
    IContextMenuProvider,
    IControlbar,
    IDisplayHelp,
    IEnumTASK,
    IExtendContextMenu,
    IExtendControlbar,
    IExtendPropertySheet,
    IExtendPropertySheet2,
    IExtendTaskPad,
    IExtendView,
    IHeaderCtrl,
    IHeaderCtrl2,
    IImageList,
    IMMCVersionInfo,
    IMenuButton,
    IMessageView,
    INodeProperties,
    IPropertySheetCallback,
    IPropertySheetProvider,
    IRequiredExtensions,
    IResultData,
    IResultData2,
    IResultDataCompare,
    IResultDataCompareEx,
    IResultOwnerData,
    ISnapinAbout,
    ISnapinHelp,
    ISnapinHelp2,
    ISnapinProperties,
    ISnapinPropertiesCallback,
    IStringTable,
    IToolbar,
    IViewExtensionCallback,
    MenuItem,
    Node,
    Nodes,
    Properties,
    Property,
    ScopeNamespace,
    SnapIn,
    SnapIns,
    View,
    Views,
    _AppEvents,
    _Application,
    _EventConnector
)]
#[derive(Default)]
struct MmcContractMock {
    invocations: AtomicUsize,
}

impl MmcContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(MmcContractMock_Impl);

impl Column_Impl for MmcContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetWidth(&self, width: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayPosition(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDisplayPosition(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hidden(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetHidden(&self, hidden: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAsSortColumn(&self, sortorder: _ColumnSortOrder) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSortColumn(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl Columns_Impl for MmcContractMock_Impl {
    fn Item(&self, index: i32) -> windows_core::Result<Column> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ContextMenu_Impl for MmcContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        indexorpath: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<MenuItem> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl Document_Impl for MmcContractMock_Impl {
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaveAs(&self, filename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self, savechanges: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Views(&self) -> windows_core::Result<Views> {
        self.not_implemented()
    }
    fn SnapIns(&self) -> windows_core::Result<SnapIns> {
        self.not_implemented()
    }
    fn ActiveView(&self) -> windows_core::Result<View> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Location(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsSaved(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Mode(&self) -> windows_core::Result<_DocumentMode> {
        self.not_implemented()
    }
    fn SetMode(&self, mode: _DocumentMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootNode(&self) -> windows_core::Result<Node> {
        self.not_implemented()
    }
    fn ScopeNamespace(&self) -> windows_core::Result<ScopeNamespace> {
        self.not_implemented()
    }
    fn CreateProperties(&self) -> windows_core::Result<Properties> {
        self.not_implemented()
    }
    fn Application(&self) -> windows_core::Result<_Application> {
        self.not_implemented()
    }
}

impl Extension_Impl for MmcContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Vendor(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Version(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Extensions(&self) -> windows_core::Result<Extensions> {
        self.not_implemented()
    }
    fn SnapinCLSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EnableAllExtensions(&self, enable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enable(&self, enable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl Extensions_Impl for MmcContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<Extension> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl Frame_Impl for MmcContractMock_Impl {
    fn Maximize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Minimize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Restore(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Top(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTop(&self, top: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Bottom(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBottom(&self, bottom: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Left(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLeft(&self, left: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Right(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRight(&self, right: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IColumnData_Impl for MmcContractMock_Impl {
    fn SetColumnConfigData(
        &self,
        pcolid: *const SColumnSetID,
        pcolsetdata: *const MMC_COLUMN_SET_DATA,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnConfigData(
        &self,
        pcolid: *const SColumnSetID,
    ) -> windows_core::Result<*mut MMC_COLUMN_SET_DATA> {
        self.not_implemented()
    }
    fn SetColumnSortData(
        &self,
        pcolid: *const SColumnSetID,
        pcolsortdata: *const MMC_SORT_SET_DATA,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnSortData(
        &self,
        pcolid: *const SColumnSetID,
    ) -> windows_core::Result<*mut MMC_SORT_SET_DATA> {
        self.not_implemented()
    }
}

impl IComponent_Impl for MmcContractMock_Impl {
    fn Initialize(&self, lpconsole: windows_core::Ref<'_, IConsole>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Notify(
        &self,
        lpdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        event: MMC_NOTIFY_TYPE,
        arg: windows::Win32::Foundation::LPARAM,
        param3: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Destroy(&self, cookie: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryDataObject(
        &self,
        cookie: isize,
        r#type: DATA_OBJECT_TYPES,
    ) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
    fn GetResultViewType(
        &self,
        cookie: isize,
        ppviewtype: *mut windows_core::PWSTR,
        pviewoptions: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplayInfo(&self, presultdataitem: *mut RESULTDATAITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompareObjects(
        &self,
        lpdataobjecta: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        lpdataobjectb: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComponent2_Impl for MmcContractMock_Impl {
    fn QueryDispatch(
        &self,
        cookie: isize,
        r#type: DATA_OBJECT_TYPES,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn GetResultViewType2(
        &self,
        cookie: isize,
        presultviewtype: *mut RESULT_VIEW_TYPE_INFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestoreResultView(
        &self,
        cookie: isize,
        presultviewtype: *const RESULT_VIEW_TYPE_INFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComponentData_Impl for MmcContractMock_Impl {
    fn Initialize(
        &self,
        punknown: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateComponent(&self) -> windows_core::Result<IComponent> {
        self.not_implemented()
    }
    fn Notify(
        &self,
        lpdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        event: MMC_NOTIFY_TYPE,
        arg: windows::Win32::Foundation::LPARAM,
        param3: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Destroy(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryDataObject(
        &self,
        cookie: isize,
        r#type: DATA_OBJECT_TYPES,
    ) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
    fn GetDisplayInfo(&self, pscopedataitem: *mut SCOPEDATAITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CompareObjects(
        &self,
        lpdataobjecta: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        lpdataobjectb: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IComponentData2_Impl for MmcContractMock_Impl {
    fn QueryDispatch(
        &self,
        cookie: isize,
        r#type: DATA_OBJECT_TYPES,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IConsole_Impl for MmcContractMock_Impl {
    fn SetHeader(&self, pheader: windows_core::Ref<'_, IHeaderCtrl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetToolbar(&self, ptoolbar: windows_core::Ref<'_, IToolbar>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryResultView(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn QueryScopeImageList(&self) -> windows_core::Result<IImageList> {
        self.not_implemented()
    }
    fn QueryResultImageList(&self) -> windows_core::Result<IImageList> {
        self.not_implemented()
    }
    fn UpdateAllViews(
        &self,
        lpdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        data: windows::Win32::Foundation::LPARAM,
        hint: isize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MessageBox(
        &self,
        lpsztext: &windows_core::PCWSTR,
        lpsztitle: &windows_core::PCWSTR,
        fustyle: u32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn QueryConsoleVerb(&self) -> windows_core::Result<IConsoleVerb> {
        self.not_implemented()
    }
    fn SelectScopeItem(&self, hscopeitem: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMainWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn NewWindow(&self, hscopeitem: isize, loptions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConsole2_Impl for MmcContractMock_Impl {
    fn Expand(&self, hitem: isize, bexpand: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsTaskpadViewPreferred(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatusText(&self, pszstatustext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConsole3_Impl for MmcContractMock_Impl {
    fn RenameScopeItem(&self, hscopeitem: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConsoleNameSpace_Impl for MmcContractMock_Impl {
    fn InsertItem(&self, item: *mut SCOPEDATAITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteItem(&self, hitem: isize, fdeletethis: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetItem(&self, item: *const SCOPEDATAITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItem(&self, item: *mut SCOPEDATAITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChildItem(
        &self,
        item: isize,
        pitemchild: *mut isize,
        pcookie: *mut isize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextItem(
        &self,
        item: isize,
        pitemnext: *mut isize,
        pcookie: *mut isize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParentItem(
        &self,
        item: isize,
        pitemparent: *mut isize,
        pcookie: *mut isize,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConsoleNameSpace2_Impl for MmcContractMock_Impl {
    fn Expand(&self, hitem: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtension(
        &self,
        hitem: isize,
        lpclsid: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConsolePower_Impl for MmcContractMock_Impl {
    fn SetExecutionState(&self, dwadd: u32, dwremove: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetIdleTimer(&self, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IConsolePowerSink_Impl for MmcContractMock_Impl {
    fn OnPowerBroadcast(
        &self,
        nevent: u32,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<windows::Win32::Foundation::LRESULT> {
        self.not_implemented()
    }
}

impl IConsoleVerb_Impl for MmcContractMock_Impl {
    fn GetVerbState(
        &self,
        ecmdid: MMC_CONSOLE_VERB,
        nstate: MMC_BUTTON_STATE,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetVerbState(
        &self,
        ecmdid: MMC_CONSOLE_VERB,
        nstate: MMC_BUTTON_STATE,
        bstate: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultVerb(&self, ecmdid: MMC_CONSOLE_VERB) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDefaultVerb(&self) -> windows_core::Result<MMC_CONSOLE_VERB> {
        self.not_implemented()
    }
}

impl IContextMenuCallback_Impl for MmcContractMock_Impl {
    fn AddItem(&self, pitem: *const CONTEXTMENUITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContextMenuCallback2_Impl for MmcContractMock_Impl {
    fn AddItem(&self, pitem: *const CONTEXTMENUITEM2) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContextMenuProvider_Impl for MmcContractMock_Impl {
    fn EmptyMenuList(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPrimaryExtensionItems(
        &self,
        piextension: windows_core::Ref<'_, windows_core::IUnknown>,
        pidataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddThirdPartyExtensionItems(
        &self,
        pidataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ShowContextMenu(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        xpos: i32,
        ypos: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IControlbar_Impl for MmcContractMock_Impl {
    fn Create(
        &self,
        ntype: MMC_CONTROL_TYPE,
        pextendcontrolbar: windows_core::Ref<'_, IExtendControlbar>,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Attach(
        &self,
        ntype: MMC_CONTROL_TYPE,
        lpunknown: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Detach(
        &self,
        lpunknown: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDisplayHelp_Impl for MmcContractMock_Impl {
    fn ShowTopic(&self, pszhelptopic: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumTASK_Impl for MmcContractMock_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut MMC_TASK,
        pceltfetched: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumTASK> {
        self.not_implemented()
    }
}

impl IExtendContextMenu_Impl for MmcContractMock_Impl {
    fn AddMenuItems(
        &self,
        pidataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        picallback: windows_core::Ref<'_, IContextMenuCallback>,
        pinsertionallowed: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Command(
        &self,
        lcommandid: i32,
        pidataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExtendControlbar_Impl for MmcContractMock_Impl {
    fn SetControlbar(
        &self,
        pcontrolbar: windows_core::Ref<'_, IControlbar>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlbarNotify(
        &self,
        event: MMC_NOTIFY_TYPE,
        arg: windows::Win32::Foundation::LPARAM,
        param2: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExtendPropertySheet_Impl for MmcContractMock_Impl {
    fn CreatePropertyPages(
        &self,
        lpprovider: windows_core::Ref<'_, IPropertySheetCallback>,
        handle: isize,
        lpidataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryPagesFor(
        &self,
        lpdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExtendPropertySheet2_Impl for MmcContractMock_Impl {
    fn GetWatermarks(
        &self,
        lpidataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        lphwatermark: *mut windows::Win32::Graphics::Gdi::HBITMAP,
        lphheader: *mut windows::Win32::Graphics::Gdi::HBITMAP,
        lphpalette: *mut windows::Win32::Graphics::Gdi::HPALETTE,
        bstretch: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IExtendTaskPad_Impl for MmcContractMock_Impl {
    fn TaskNotify(
        &self,
        pdo: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        arg: *const windows::Win32::System::Variant::VARIANT,
        param2: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumTasks(
        &self,
        pdo: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        sztaskgroup: &windows_core::PCWSTR,
    ) -> windows_core::Result<IEnumTASK> {
        self.not_implemented()
    }
    fn GetTitle(
        &self,
        pszgroup: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetDescriptiveText(
        &self,
        pszgroup: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetBackground(
        &self,
        pszgroup: &windows_core::PCWSTR,
    ) -> windows_core::Result<MMC_TASK_DISPLAY_OBJECT> {
        self.not_implemented()
    }
    fn GetListPadInfo(
        &self,
        pszgroup: &windows_core::PCWSTR,
    ) -> windows_core::Result<MMC_LISTPAD_INFO> {
        self.not_implemented()
    }
}

impl IExtendView_Impl for MmcContractMock_Impl {
    fn GetViews(
        &self,
        pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        pviewextensioncallback: windows_core::Ref<'_, IViewExtensionCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHeaderCtrl_Impl for MmcContractMock_Impl {
    fn InsertColumn(
        &self,
        ncol: i32,
        title: &windows_core::PCWSTR,
        nformat: i32,
        nwidth: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteColumn(&self, ncol: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetColumnText(&self, ncol: i32, title: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnText(&self, ncol: i32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetColumnWidth(&self, ncol: i32, nwidth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnWidth(&self, ncol: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IHeaderCtrl2_Impl for MmcContractMock_Impl {
    fn SetChangeTimeOut(&self, utimeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetColumnFilter(
        &self,
        ncolumn: u32,
        dwtype: u32,
        pfilterdata: *const MMC_FILTERDATA,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnFilter(
        &self,
        ncolumn: u32,
        pdwtype: *mut u32,
        pfilterdata: *mut MMC_FILTERDATA,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IImageList_Impl for MmcContractMock_Impl {
    fn ImageListSetIcon(&self, picon: *const isize, nloc: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImageListSetStrip(
        &self,
        pbmapsm: *const isize,
        pbmaplg: *const isize,
        nstartloc: i32,
        cmask: windows::Win32::Foundation::COLORREF,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMMCVersionInfo_Impl for MmcContractMock_Impl {
    fn GetMMCVersion(
        &self,
        pversionmajor: *mut i32,
        pversionminor: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMenuButton_Impl for MmcContractMock_Impl {
    fn AddButton(
        &self,
        idcommand: i32,
        lpbuttontext: &windows_core::PCWSTR,
        lptooltiptext: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetButton(
        &self,
        idcommand: i32,
        lpbuttontext: &windows_core::PCWSTR,
        lptooltiptext: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetButtonState(
        &self,
        idcommand: i32,
        nstate: MMC_BUTTON_STATE,
        bstate: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMessageView_Impl for MmcContractMock_Impl {
    fn SetTitleText(&self, psztitletext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBodyText(&self, pszbodytext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIcon(&self, id: IconIdentifier) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INodeProperties_Impl for MmcContractMock_Impl {
    fn GetProperty(
        &self,
        pdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        szpropertyname: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IPropertySheetCallback_Impl for MmcContractMock_Impl {
    fn AddPage(
        &self,
        hpage: windows::Win32::UI::Controls::HPROPSHEETPAGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemovePage(
        &self,
        hpage: windows::Win32::UI::Controls::HPROPSHEETPAGE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPropertySheetProvider_Impl for MmcContractMock_Impl {
    fn CreatePropertySheet(
        &self,
        title: &windows_core::PCWSTR,
        r#type: u8,
        cookie: isize,
        pidataobjectm: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        dwoptions: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindPropertySheet(
        &self,
        hitem: isize,
        lpcomponent: windows_core::Ref<'_, IComponent>,
        lpdataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPrimaryPages(
        &self,
        lpunknown: windows_core::Ref<'_, windows_core::IUnknown>,
        bcreatehandle: windows_core::BOOL,
        hnotifywindow: windows::Win32::Foundation::HWND,
        bscopepane: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtensionPages(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Show(&self, window: isize, page: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRequiredExtensions_Impl for MmcContractMock_Impl {
    fn EnableAllExtensions(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFirstExtension(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn GetNextExtension(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IResultData_Impl for MmcContractMock_Impl {
    fn InsertItem(&self, item: *mut RESULTDATAITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteItem(&self, itemid: isize, ncol: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindItemByLParam(
        &self,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn DeleteAllRsltItems(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetItem(&self, item: *const RESULTDATAITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetItem(&self, item: *mut RESULTDATAITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNextItem(&self, item: *mut RESULTDATAITEM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModifyItemState(
        &self,
        nindex: i32,
        itemid: isize,
        uadd: u32,
        uremove: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModifyViewStyle(
        &self,
        add: MMC_RESULT_VIEW_STYLE,
        remove: MMC_RESULT_VIEW_STYLE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetViewMode(&self, lviewmode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn UpdateItem(&self, itemid: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Sort(
        &self,
        ncolumn: i32,
        dwsortoptions: u32,
        luserparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDescBarText(&self, desctext: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetItemCount(&self, nitemcount: i32, dwoptions: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IResultData2_Impl for MmcContractMock_Impl {
    fn RenameResultItem(&self, itemid: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IResultDataCompare_Impl for MmcContractMock_Impl {
    fn Compare(
        &self,
        luserparam: windows::Win32::Foundation::LPARAM,
        cookiea: isize,
        cookieb: isize,
        pnresult: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IResultDataCompareEx_Impl for MmcContractMock_Impl {
    fn Compare(&self, prdc: *const RDCOMPARE) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IResultOwnerData_Impl for MmcContractMock_Impl {
    fn FindItem(&self, pfindinfo: *const RESULTFINDINFO) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CacheHint(&self, nstartindex: i32, nendindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SortItems(
        &self,
        ncolumn: i32,
        dwsortoptions: u32,
        luserparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISnapinAbout_Impl for MmcContractMock_Impl {
    fn GetSnapinDescription(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetProvider(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetSnapinVersion(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetSnapinImage(
        &self,
    ) -> windows_core::Result<windows::Win32::UI::WindowsAndMessaging::HICON> {
        self.not_implemented()
    }
    fn GetStaticFolderImage(
        &self,
        hsmallimage: *mut windows::Win32::Graphics::Gdi::HBITMAP,
        hsmallimageopen: *mut windows::Win32::Graphics::Gdi::HBITMAP,
        hlargeimage: *mut windows::Win32::Graphics::Gdi::HBITMAP,
        cmask: *mut windows::Win32::Foundation::COLORREF,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISnapinHelp_Impl for MmcContractMock_Impl {
    fn GetHelpTopic(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISnapinHelp2_Impl for MmcContractMock_Impl {
    fn GetLinkedTopics(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl ISnapinProperties_Impl for MmcContractMock_Impl {
    fn Initialize(
        &self,
        pproperties: windows_core::Ref<'_, Properties>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryPropertyNames(
        &self,
        pcallback: windows_core::Ref<'_, ISnapinPropertiesCallback>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PropertiesChanged(
        &self,
        cproperties: i32,
        pproperties: *const MMC_SNAPIN_PROPERTY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISnapinPropertiesCallback_Impl for MmcContractMock_Impl {
    fn AddPropertyName(
        &self,
        pszpropname: &windows_core::PCWSTR,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStringTable_Impl for MmcContractMock_Impl {
    fn AddString(&self, pszadd: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetString(
        &self,
        stringid: u32,
        cchbuffer: u32,
        lpbuffer: windows_core::PWSTR,
        pcchout: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStringLength(&self, stringid: u32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn DeleteString(&self, stringid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAllStrings(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindString(&self, pszfind: &windows_core::PCWSTR) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Enumerate(&self) -> windows_core::Result<windows::Win32::System::Com::IEnumString> {
        self.not_implemented()
    }
}

impl IToolbar_Impl for MmcContractMock_Impl {
    fn AddBitmap(
        &self,
        nimages: i32,
        hbmp: windows::Win32::Graphics::Gdi::HBITMAP,
        cxsize: i32,
        cysize: i32,
        crmask: windows::Win32::Foundation::COLORREF,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddButtons(&self, nbuttons: i32, lpbuttons: *const MMCBUTTON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertButton(&self, nindex: i32, lpbutton: *const MMCBUTTON) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteButton(&self, nindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetButtonState(
        &self,
        idcommand: i32,
        nstate: MMC_BUTTON_STATE,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetButtonState(
        &self,
        idcommand: i32,
        nstate: MMC_BUTTON_STATE,
        bstate: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IViewExtensionCallback_Impl for MmcContractMock_Impl {
    fn AddView(&self, pextviewdata: *const MMC_EXT_VIEW_DATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl MenuItem_Impl for MmcContractMock_Impl {
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LanguageIndependentName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LanguageIndependentPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Execute(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl Node_Impl for MmcContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_Property(
        &self,
        propertyname: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Bookmark(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsScopeNode(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Nodetype(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl Nodes_Impl for MmcContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<Node> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl Properties_Impl for MmcContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, name: &windows_core::BSTR) -> windows_core::Result<Property> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Remove(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl Property_Impl for MmcContractMock_Impl {
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        value: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ScopeNamespace_Impl for MmcContractMock_Impl {
    fn GetParent(&self, node: windows_core::Ref<'_, Node>) -> windows_core::Result<Node> {
        self.not_implemented()
    }
    fn GetChild(&self, node: windows_core::Ref<'_, Node>) -> windows_core::Result<Node> {
        self.not_implemented()
    }
    fn GetNext(&self, node: windows_core::Ref<'_, Node>) -> windows_core::Result<Node> {
        self.not_implemented()
    }
    fn GetRoot(&self) -> windows_core::Result<Node> {
        self.not_implemented()
    }
    fn Expand(&self, node: windows_core::Ref<'_, Node>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl SnapIn_Impl for MmcContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Vendor(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Version(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Extensions(&self) -> windows_core::Result<Extensions> {
        self.not_implemented()
    }
    fn SnapinCLSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Properties(&self) -> windows_core::Result<Properties> {
        self.not_implemented()
    }
    fn EnableAllExtensions(&self, enable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl SnapIns_Impl for MmcContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<SnapIn> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(
        &self,
        snapinnameorclsid: &windows_core::BSTR,
        parentsnapin: &windows::Win32::System::Variant::VARIANT,
        properties: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<SnapIn> {
        self.not_implemented()
    }
    fn Remove(&self, snapin: windows_core::Ref<'_, SnapIn>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl View_Impl for MmcContractMock_Impl {
    fn ActiveScopeNode(&self) -> windows_core::Result<Node> {
        self.not_implemented()
    }
    fn SetActiveScopeNode(&self, node: windows_core::Ref<'_, Node>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Selection(&self) -> windows_core::Result<Nodes> {
        self.not_implemented()
    }
    fn ListItems(&self) -> windows_core::Result<Nodes> {
        self.not_implemented()
    }
    fn SnapinScopeObject(
        &self,
        scopenode: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn SnapinSelectionObject(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Is(
        &self,
        view: windows_core::Ref<'_, View>,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Document(&self) -> windows_core::Result<Document> {
        self.not_implemented()
    }
    fn SelectAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Select(&self, node: windows_core::Ref<'_, Node>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Deselect(&self, node: windows_core::Ref<'_, Node>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSelected(
        &self,
        node: windows_core::Ref<'_, Node>,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn DisplayScopeNodePropertySheet(
        &self,
        scopenode: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplaySelectionPropertySheet(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyScopeNode(
        &self,
        scopenode: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopySelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteScopeNode(
        &self,
        scopenode: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenameScopeNode(
        &self,
        newname: &windows_core::BSTR,
        scopenode: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenameSelectedItem(&self, newname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ScopeNodeContextMenu(
        &self,
        scopenode: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<ContextMenu> {
        self.not_implemented()
    }
    fn SelectionContextMenu(&self) -> windows_core::Result<ContextMenu> {
        self.not_implemented()
    }
    fn RefreshScopeNode(
        &self,
        scopenode: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RefreshSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteSelectionMenuItem(
        &self,
        menuitempath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteScopeNodeMenuItem(
        &self,
        menuitempath: &windows_core::BSTR,
        scopenode: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteShellCommand(
        &self,
        command: &windows_core::BSTR,
        directory: &windows_core::BSTR,
        parameters: &windows_core::BSTR,
        windowstate: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Frame(&self) -> windows_core::Result<Frame> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScopeTreeVisible(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetScopeTreeVisible(&self, visible: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Back(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Forward(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetStatusBarText(&self, statusbartext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Memento(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ViewMemento(&self, memento: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Columns(&self) -> windows_core::Result<Columns> {
        self.not_implemented()
    }
    fn get_CellContents(
        &self,
        node: windows_core::Ref<'_, Node>,
        column: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ExportList(
        &self,
        file: &windows_core::BSTR,
        exportoptions: _ExportListOptions,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ListViewMode(&self) -> windows_core::Result<_ListViewMode> {
        self.not_implemented()
    }
    fn SetListViewMode(&self, mode: _ListViewMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlObject(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl Views_Impl for MmcContractMock_Impl {
    fn Item(&self, index: i32) -> windows_core::Result<View> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Add(
        &self,
        node: windows_core::Ref<'_, Node>,
        viewoptions: _ViewOptions,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl _AppEvents_Impl for MmcContractMock_Impl {
    fn OnQuit(&self, application: windows_core::Ref<'_, _Application>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDocumentOpen(
        &self,
        document: windows_core::Ref<'_, Document>,
        new: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDocumentClose(
        &self,
        document: windows_core::Ref<'_, Document>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSnapInAdded(
        &self,
        document: windows_core::Ref<'_, Document>,
        snapin: windows_core::Ref<'_, SnapIn>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSnapInRemoved(
        &self,
        document: windows_core::Ref<'_, Document>,
        snapin: windows_core::Ref<'_, SnapIn>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnNewView(&self, view: windows_core::Ref<'_, View>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnViewClose(&self, view: windows_core::Ref<'_, View>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnViewChange(
        &self,
        view: windows_core::Ref<'_, View>,
        newownernode: windows_core::Ref<'_, Node>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnSelectionChange(
        &self,
        view: windows_core::Ref<'_, View>,
        newnodes: windows_core::Ref<'_, Nodes>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnContextMenuExecuted(
        &self,
        menuitem: windows_core::Ref<'_, MenuItem>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnToolbarButtonClicked(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnListUpdated(&self, view: windows_core::Ref<'_, View>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl _Application_Impl for MmcContractMock_Impl {
    fn Help(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Quit(&self) {
        self.invocations.fetch_add(1, Ordering::Relaxed);
    }
    fn Document(&self) -> windows_core::Result<Document> {
        self.not_implemented()
    }
    fn Load(&self, filename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Frame(&self) -> windows_core::Result<Frame> {
        self.not_implemented()
    }
    fn Visible(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Show(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hide(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UserControl(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetUserControl(&self, usercontrol: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VersionMajor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn VersionMinor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl _EventConnector_Impl for MmcContractMock_Impl {
    fn ConnectTo(
        &self,
        application: windows_core::Ref<'_, _Application>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disconnect(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn mmc_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(MmcContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<Column>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Hidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHidden)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAsSortColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSortColumn)(interface.as_raw(), Default::default());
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
            let interface = object.as_interface::<Columns>();
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ContextMenu>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<Document>();
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().SaveAs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Views)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SnapIns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActiveView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Location)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSaved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Mode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScopeNamespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Application)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<Extension>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Vendor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Extensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SnapinCLSID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().EnableAllExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<Extensions>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<Frame>();
            let _ = (interface.vtable().Maximize)(interface.as_raw());
            let _ = (interface.vtable().Minimize)(interface.as_raw());
            let _ = (interface.vtable().Restore)(interface.as_raw());
            let _ = (interface.vtable().Top)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Left)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Right)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRight)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IColumnData>();
            let _ = (interface.vtable().SetColumnConfigData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetColumnConfigData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetColumnSortData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetColumnSortData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComponent>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Notify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Destroy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryDataObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetResultViewType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDisplayInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompareObjects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComponent2>();
            let _ = (interface.vtable().QueryDispatch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetResultViewType2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RestoreResultView)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComponentData>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateComponent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Notify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Destroy)(interface.as_raw());
            let _ = (interface.vtable().QueryDataObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDisplayInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CompareObjects)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IComponentData2>();
            let _ = (interface.vtable().QueryDispatch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IConsole>();
            let _ = (interface.vtable().SetHeader)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetToolbar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryResultView)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().QueryScopeImageList)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().QueryResultImageList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateAllViews)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MessageBox)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryConsoleVerb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectScopeItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMainWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NewWindow)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IConsole2>();
            let _ = (interface.vtable().Expand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsTaskpadViewPreferred)(interface.as_raw());
            let _ = (interface.vtable().SetStatusText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IConsole3>();
            let _ = (interface.vtable().RenameScopeItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IConsoleNameSpace>();
            let _ = (interface.vtable().InsertItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChildItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNextItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetParentItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IConsoleNameSpace2>();
            let _ = (interface.vtable().Expand)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IConsolePower>();
            let _ = (interface.vtable().SetExecutionState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ResetIdleTimer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IConsolePowerSink>();
            let _ = (interface.vtable().OnPowerBroadcast)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IConsoleVerb>();
            let _ = (interface.vtable().GetVerbState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetVerbState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDefaultVerb)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultVerb)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextMenuCallback>();
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextMenuCallback2>();
            let _ = (interface.vtable().AddItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContextMenuProvider>();
            let _ = (interface.vtable().EmptyMenuList)(interface.as_raw());
            let _ = (interface.vtable().AddPrimaryExtensionItems)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddThirdPartyExtensionItems)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ShowContextMenu)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IControlbar>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Attach)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Detach)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDisplayHelp>();
            let _ = (interface.vtable().ShowTopic)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumTASK>();
            let _ = (interface.vtable().Next)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IExtendContextMenu>();
            let _ = (interface.vtable().AddMenuItems)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Command)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IExtendControlbar>();
            let _ = (interface.vtable().SetControlbar)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ControlbarNotify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IExtendPropertySheet>();
            let _ = (interface.vtable().CreatePropertyPages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryPagesFor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IExtendPropertySheet2>();
            let _ = (interface.vtable().GetWatermarks)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IExtendTaskPad>();
            let _ = (interface.vtable().TaskNotify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumTasks)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTitle)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDescriptiveText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBackground)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetListPadInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IExtendView>();
            let _ = (interface.vtable().GetViews)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IHeaderCtrl>();
            let _ = (interface.vtable().InsertColumn)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColumnText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetColumnText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetColumnWidth)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetColumnWidth)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IHeaderCtrl2>();
            let _ = (interface.vtable().SetChangeTimeOut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColumnFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetColumnFilter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IImageList>();
            let _ = (interface.vtable().ImageListSetIcon)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImageListSetStrip)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMMCVersionInfo>();
            let _ = (interface.vtable().GetMMCVersion)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMenuButton>();
            let _ = (interface.vtable().AddButton)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetButton)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetButtonState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IMessageView>();
            let _ = (interface.vtable().SetTitleText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBodyText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<INodeProperties>();
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPropertySheetCallback>();
            let _ = (interface.vtable().AddPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemovePage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPropertySheetProvider>();
            let _ = (interface.vtable().CreatePropertySheet)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindPropertySheet)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddPrimaryPages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddExtensionPages)(interface.as_raw());
            let _ = (interface.vtable().Show)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IRequiredExtensions>();
            let _ = (interface.vtable().EnableAllExtensions)(interface.as_raw());
            let _ = (interface.vtable().GetFirstExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextExtension)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IResultData>();
            let _ = (interface.vtable().InsertItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindItemByLParam)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteAllRsltItems)(interface.as_raw());
            let _ = (interface.vtable().SetItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifyItemState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ModifyViewStyle)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetViewMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetViewMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpdateItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sort)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDescBarText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetItemCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IResultData2>();
            let _ = (interface.vtable().RenameResultItem)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IResultDataCompare>();
            let _ = (interface.vtable().Compare)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IResultDataCompareEx>();
            let _ = (interface.vtable().Compare)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IResultOwnerData>();
            let _ = (interface.vtable().FindItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CacheHint)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SortItems)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISnapinAbout>();
            let _ =
                (interface.vtable().GetSnapinDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProvider)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSnapinVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSnapinImage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStaticFolderImage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISnapinHelp>();
            let _ = (interface.vtable().GetHelpTopic)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISnapinHelp2>();
            let _ = (interface.vtable().GetLinkedTopics)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISnapinProperties>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().QueryPropertyNames)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertiesChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISnapinPropertiesCallback>();
            let _ = (interface.vtable().AddPropertyName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IStringTable>();
            let _ = (interface.vtable().AddString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStringLength)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteAllStrings)(interface.as_raw());
            let _ = (interface.vtable().FindString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Enumerate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IToolbar>();
            let _ = (interface.vtable().AddBitmap)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddButtons)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertButton)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteButton)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetButtonState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetButtonState)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IViewExtensionCallback>();
            let _ = (interface.vtable().AddView)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<MenuItem>();
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LanguageIndependentName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LanguageIndependentPath)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Execute)(interface.as_raw());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<Node>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Property)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Bookmark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsScopeNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Nodetype)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<Nodes>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<Properties>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<Property>();
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ScopeNamespace>();
            let _ = (interface.vtable().GetParent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetChild)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNext)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRoot)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Expand)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<SnapIn>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Vendor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Extensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SnapinCLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Properties)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().EnableAllExtensions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<SnapIns>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<View>();
            let _ = (interface.vtable().ActiveScopeNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActiveScopeNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Selection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ListItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SnapinScopeObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SnapinSelectionObject)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().Is)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Document)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectAll)(interface.as_raw());
            let _ = (interface.vtable().Select)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Deselect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSelected)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplayScopeNodePropertySheet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().DisplaySelectionPropertySheet)(interface.as_raw());
            let _ = (interface.vtable().CopyScopeNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopySelection)(interface.as_raw());
            let _ = (interface.vtable().DeleteScopeNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteSelection)(interface.as_raw());
            let _ = (interface.vtable().RenameScopeNode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RenameSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_ScopeNodeContextMenu)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SelectionContextMenu)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RefreshScopeNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RefreshSelection)(interface.as_raw());
            let _ = (interface.vtable().ExecuteSelectionMenuItem)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecuteScopeNodeMenuItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecuteShellCommand)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Frame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().ScopeTreeVisible)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetScopeTreeVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Back)(interface.as_raw());
            let _ = (interface.vtable().Forward)(interface.as_raw());
            let _ = (interface.vtable().SetStatusBarText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Memento)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ViewMemento)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Columns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_CellContents)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExportList)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ListViewMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetListViewMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ControlObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<Views>();
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<_AppEvents>();
            let _ = (interface.vtable().OnQuit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnDocumentOpen)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnDocumentClose)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnSnapInAdded)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSnapInRemoved)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnNewView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnViewClose)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnViewChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnSelectionChange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OnContextMenuExecuted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OnToolbarButtonClicked)(interface.as_raw());
            let _ = (interface.vtable().OnListUpdated)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<_Application>();
            let _ = (interface.vtable().Help)(interface.as_raw());
            let _ = (interface.vtable().Quit)(interface.as_raw());
            let _ = (interface.vtable().Document)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Frame)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Visible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw());
            let _ = (interface.vtable().Hide)(interface.as_raw());
            let _ = (interface.vtable().UserControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUserControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VersionMajor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VersionMinor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<_EventConnector>();
            let _ = (interface.vtable().ConnectTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Disconnect)(interface.as_raw());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        323,
        "every cataloged Windows.Win32.System.Mmc COM method and required base vtable slot was dispatched"
    );
}
