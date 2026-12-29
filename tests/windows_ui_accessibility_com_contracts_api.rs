#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Accessibility::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAccIdentity,
    IAccPropServer,
    IAccPropServices,
    IAccessible,
    IDispatch,
    IAccessibleEx,
    IAccessibleHandler,
    IAccessibleHostingElementProviders,
    IAccessibleWindowlessSite,
    IAnnotationProvider,
    ICustomNavigationProvider,
    IDockProvider,
    IDragProvider,
    IDropTargetProvider,
    IExpandCollapseProvider,
    IGridItemProvider,
    IGridProvider,
    IInvokeProvider,
    IItemContainerProvider,
    ILegacyIAccessibleProvider,
    IMultipleViewProvider,
    IObjectModelProvider,
    IProxyProviderWinEventHandler,
    IProxyProviderWinEventSink,
    IRangeValueProvider,
    IRawElementProviderAdviseEvents,
    IRawElementProviderFragment,
    IRawElementProviderFragmentRoot,
    IRawElementProviderHostingAccessibles,
    IRawElementProviderHwndOverride,
    IRawElementProviderSimple,
    IRawElementProviderSimple2,
    IRawElementProviderSimple3,
    IRawElementProviderWindowlessSite,
    IRichEditUiaInformation,
    IRicheditWindowlessAccessibility,
    IScrollItemProvider,
    IScrollProvider,
    ISelectionItemProvider,
    ISelectionProvider,
    ISelectionProvider2,
    ISpreadsheetItemProvider,
    ISpreadsheetProvider,
    IStylesProvider,
    ISynchronizedInputProvider,
    ITableItemProvider,
    ITableProvider,
    ITextChildProvider,
    ITextEditProvider,
    ITextProvider,
    ITextProvider2,
    ITextRangeProvider,
    ITextRangeProvider2,
    IToggleProvider,
    ITransformProvider,
    ITransformProvider2,
    IUIAutomation,
    IUIAutomation2,
    IUIAutomation3,
    IUIAutomation4,
    IUIAutomation5,
    IUIAutomation6,
    IUIAutomationActiveTextPositionChangedEventHandler,
    IUIAutomationAndCondition,
    IUIAutomationCondition,
    IUIAutomationAnnotationPattern,
    IUIAutomationBoolCondition,
    IUIAutomationCacheRequest,
    IUIAutomationChangesEventHandler,
    IUIAutomationCustomNavigationPattern,
    IUIAutomationDockPattern,
    IUIAutomationDragPattern,
    IUIAutomationDropTargetPattern,
    IUIAutomationElement,
    IUIAutomationElement2,
    IUIAutomationElement3,
    IUIAutomationElement4,
    IUIAutomationElement5,
    IUIAutomationElement6,
    IUIAutomationElement7,
    IUIAutomationElement8,
    IUIAutomationElement9,
    IUIAutomationElementArray,
    IUIAutomationEventHandler,
    IUIAutomationEventHandlerGroup,
    IUIAutomationExpandCollapsePattern,
    IUIAutomationFocusChangedEventHandler,
    IUIAutomationGridItemPattern,
    IUIAutomationGridPattern,
    IUIAutomationInvokePattern,
    IUIAutomationItemContainerPattern,
    IUIAutomationLegacyIAccessiblePattern,
    IUIAutomationMultipleViewPattern,
    IUIAutomationNotCondition,
    IUIAutomationNotificationEventHandler,
    IUIAutomationObjectModelPattern,
    IUIAutomationOrCondition,
    IUIAutomationPatternHandler,
    IUIAutomationPatternInstance,
    IUIAutomationPropertyChangedEventHandler,
    IUIAutomationPropertyCondition,
    IUIAutomationProxyFactory,
    IUIAutomationProxyFactoryEntry,
    IUIAutomationProxyFactoryMapping,
    IUIAutomationRangeValuePattern,
    IUIAutomationRegistrar,
    IUIAutomationScrollItemPattern,
    IUIAutomationScrollPattern,
    IUIAutomationSelectionItemPattern,
    IUIAutomationSelectionPattern,
    IUIAutomationSelectionPattern2,
    IUIAutomationSpreadsheetItemPattern,
    IUIAutomationSpreadsheetPattern,
    IUIAutomationStructureChangedEventHandler,
    IUIAutomationStylesPattern,
    IUIAutomationSynchronizedInputPattern,
    IUIAutomationTableItemPattern,
    IUIAutomationTablePattern,
    IUIAutomationTextChildPattern,
    IUIAutomationTextEditPattern,
    IUIAutomationTextPattern,
    IUIAutomationTextEditTextChangedEventHandler,
    IUIAutomationTextPattern2,
    IUIAutomationTextRange,
    IUIAutomationTextRange2,
    IUIAutomationTextRange3,
    IUIAutomationTextRangeArray,
    IUIAutomationTogglePattern,
    IUIAutomationTransformPattern,
    IUIAutomationTransformPattern2,
    IUIAutomationTreeWalker,
    IUIAutomationValuePattern,
    IUIAutomationVirtualizedItemPattern,
    IUIAutomationWindowPattern,
    IValueProvider,
    IVirtualizedItemProvider,
    IWindowProvider
)]
#[derive(Default)]
struct AccessibilityContractMock {
    invocations: AtomicUsize,
}

impl AccessibilityContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(AccessibilityContractMock_Impl);

impl IAccIdentity_Impl for AccessibilityContractMock_Impl {
    fn GetIdentityString(&self, dwidchild: u32, ppidstring: *mut *mut u8, pdwidstringlen: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAccPropServer_Impl for AccessibilityContractMock_Impl {
    fn GetPropValue(&self, pidstring: *const u8, dwidstringlen: u32, idprop: &windows_core::GUID, pvarvalue: *mut windows::Win32::System::Variant::VARIANT, pfhasprop: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAccPropServices_Impl for AccessibilityContractMock_Impl {
    fn SetPropValue(&self, pidstring: *const u8, dwidstringlen: u32, idprop: &windows_core::GUID, var: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPropServer(&self, pidstring: *const u8, dwidstringlen: u32, paprops: *const windows_core::GUID, cprops: i32, pserver: windows_core::Ref<'_, IAccPropServer>, annoscope: AnnoScope) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearProps(&self, pidstring: *const u8, dwidstringlen: u32, paprops: *const windows_core::GUID, cprops: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHwndProp(&self, hwnd: windows::Win32::Foundation::HWND, idobject: u32, idchild: u32, idprop: &windows_core::GUID, var: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHwndPropStr(&self, hwnd: windows::Win32::Foundation::HWND, idobject: u32, idchild: u32, idprop: &windows_core::GUID, str: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHwndPropServer(&self, hwnd: windows::Win32::Foundation::HWND, idobject: u32, idchild: u32, paprops: *const windows_core::GUID, cprops: i32, pserver: windows_core::Ref<'_, IAccPropServer>, annoscope: AnnoScope) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearHwndProps(&self, hwnd: windows::Win32::Foundation::HWND, idobject: u32, idchild: u32, paprops: *const windows_core::GUID, cprops: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ComposeHwndIdentityString(&self, hwnd: windows::Win32::Foundation::HWND, idobject: u32, idchild: u32, ppidstring: *mut *mut u8, pdwidstringlen: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DecomposeHwndIdentityString(&self, pidstring: *const u8, dwidstringlen: u32, phwnd: *mut windows::Win32::Foundation::HWND, pidobject: *mut u32, pidchild: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHmenuProp(&self, hmenu: windows::Win32::UI::WindowsAndMessaging::HMENU, idchild: u32, idprop: &windows_core::GUID, var: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHmenuPropStr(&self, hmenu: windows::Win32::UI::WindowsAndMessaging::HMENU, idchild: u32, idprop: &windows_core::GUID, str: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHmenuPropServer(&self, hmenu: windows::Win32::UI::WindowsAndMessaging::HMENU, idchild: u32, paprops: *const windows_core::GUID, cprops: i32, pserver: windows_core::Ref<'_, IAccPropServer>, annoscope: AnnoScope) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearHmenuProps(&self, hmenu: windows::Win32::UI::WindowsAndMessaging::HMENU, idchild: u32, paprops: *const windows_core::GUID, cprops: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ComposeHmenuIdentityString(&self, hmenu: windows::Win32::UI::WindowsAndMessaging::HMENU, idchild: u32, ppidstring: *mut *mut u8, pdwidstringlen: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DecomposeHmenuIdentityString(&self, pidstring: *const u8, dwidstringlen: u32, phmenu: *mut windows::Win32::UI::WindowsAndMessaging::HMENU, pidchild: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAccessible_Impl for AccessibilityContractMock_Impl {
    fn accParent(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn accChildCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_accChild(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn get_accName(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_accValue(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_accDescription(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_accRole(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn get_accState(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn get_accHelp(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_accHelpTopic(&self, pszhelpfile: *mut windows_core::BSTR, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_accKeyboardShortcut(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn accFocus(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn accSelection(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn get_accDefaultAction(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn accSelect(&self, flagsselect: i32, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn accLocation(&self, pxleft: *mut i32, pytop: *mut i32, pcxwidth: *mut i32, pcyheight: *mut i32, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn accNavigate(&self, navdir: i32, varstart: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn accHitTest(&self, xleft: i32, ytop: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn accDoDefaultAction(&self, varchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_accName(&self, varchild: &windows::Win32::System::Variant::VARIANT, szname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_accValue(&self, varchild: &windows::Win32::System::Variant::VARIANT, szvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAccessibleEx_Impl for AccessibilityContractMock_Impl {
    fn GetObjectForChild(&self, idchild: i32) -> windows_core::Result<IAccessibleEx> {
        self.not_implemented()
    }
    fn GetIAccessiblePair(&self, ppacc: windows_core::OutRef<'_, IAccessible>, pidchild: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRuntimeId(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn ConvertReturnedElement(&self, pin: windows_core::Ref<'_, IRawElementProviderSimple>) -> windows_core::Result<IAccessibleEx> {
        self.not_implemented()
    }
}

impl IAccessibleHandler_Impl for AccessibilityContractMock_Impl {
    fn AccessibleObjectFromID(&self, hwnd: i32, lobjectid: i32) -> windows_core::Result<IAccessible> {
        self.not_implemented()
    }
}

impl IAccessibleHostingElementProviders_Impl for AccessibilityContractMock_Impl {
    fn GetEmbeddedFragmentRoots(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetObjectIdForProvider(&self, pprovider: windows_core::Ref<'_, IRawElementProviderSimple>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IAccessibleWindowlessSite_Impl for AccessibilityContractMock_Impl {
    fn AcquireObjectIdRange(&self, rangesize: i32, prangeowner: windows_core::Ref<'_, IAccessibleHandler>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ReleaseObjectIdRange(&self, rangebase: i32, prangeowner: windows_core::Ref<'_, IAccessibleHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryObjectIdRanges(&self, prangesowner: windows_core::Ref<'_, IAccessibleHandler>) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetParentAccessible(&self) -> windows_core::Result<IAccessible> {
        self.not_implemented()
    }
}

impl IAnnotationProvider_Impl for AccessibilityContractMock_Impl {
    fn AnnotationTypeId(&self) -> windows_core::Result<UIA_ANNOTATIONTYPE> {
        self.not_implemented()
    }
    fn AnnotationTypeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Author(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DateTime(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Target(&self) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
}

impl ICustomNavigationProvider_Impl for AccessibilityContractMock_Impl {
    fn Navigate(&self, direction: NavigateDirection) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
}

impl IDockProvider_Impl for AccessibilityContractMock_Impl {
    fn SetDockPosition(&self, dockposition: DockPosition) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DockPosition(&self) -> windows_core::Result<DockPosition> {
        self.not_implemented()
    }
}

impl IDragProvider_Impl for AccessibilityContractMock_Impl {
    fn IsGrabbed(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn DropEffect(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DropEffects(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetGrabbedItems(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IDropTargetProvider_Impl for AccessibilityContractMock_Impl {
    fn DropTargetEffect(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DropTargetEffects(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IExpandCollapseProvider_Impl for AccessibilityContractMock_Impl {
    fn Expand(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Collapse(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExpandCollapseState(&self) -> windows_core::Result<ExpandCollapseState> {
        self.not_implemented()
    }
}

impl IGridItemProvider_Impl for AccessibilityContractMock_Impl {
    fn Row(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Column(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RowSpan(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ColumnSpan(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ContainingGrid(&self) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
}

impl IGridProvider_Impl for AccessibilityContractMock_Impl {
    fn GetItem(&self, row: i32, column: i32) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
    fn RowCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ColumnCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IInvokeProvider_Impl for AccessibilityContractMock_Impl {
    fn Invoke(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IItemContainerProvider_Impl for AccessibilityContractMock_Impl {
    fn FindItemByProperty(&self, pstartafter: windows_core::Ref<'_, IRawElementProviderSimple>, propertyid: UIA_PROPERTY_ID, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
}

impl ILegacyIAccessibleProvider_Impl for AccessibilityContractMock_Impl {
    fn Select(&self, flagsselect: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoDefaultAction(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(&self, szvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIAccessible(&self) -> windows_core::Result<IAccessible> {
        self.not_implemented()
    }
    fn ChildId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Role(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Help(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn KeyboardShortcut(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSelection(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn DefaultAction(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IMultipleViewProvider_Impl for AccessibilityContractMock_Impl {
    fn GetViewName(&self, viewid: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCurrentView(&self, viewid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentView(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetSupportedViews(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IObjectModelProvider_Impl for AccessibilityContractMock_Impl {
    fn GetUnderlyingObjectModel(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IProxyProviderWinEventHandler_Impl for AccessibilityContractMock_Impl {
    fn RespondToWinEvent(&self, idwinevent: u32, hwnd: windows::Win32::Foundation::HWND, idobject: i32, idchild: i32, psink: windows_core::Ref<'_, IProxyProviderWinEventSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IProxyProviderWinEventSink_Impl for AccessibilityContractMock_Impl {
    fn AddAutomationPropertyChangedEvent(&self, pprovider: windows_core::Ref<'_, IRawElementProviderSimple>, id: UIA_PROPERTY_ID, newvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAutomationEvent(&self, pprovider: windows_core::Ref<'_, IRawElementProviderSimple>, id: UIA_EVENT_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStructureChangedEvent(&self, pprovider: windows_core::Ref<'_, IRawElementProviderSimple>, structurechangetype: StructureChangeType, runtimeid: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRangeValueProvider_Impl for AccessibilityContractMock_Impl {
    fn SetValue(&self, val: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn IsReadOnly(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Maximum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Minimum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn LargeChange(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SmallChange(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
}

impl IRawElementProviderAdviseEvents_Impl for AccessibilityContractMock_Impl {
    fn AdviseEventAdded(&self, eventid: UIA_EVENT_ID, propertyids: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AdviseEventRemoved(&self, eventid: UIA_EVENT_ID, propertyids: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRawElementProviderFragment_Impl for AccessibilityContractMock_Impl {
    fn Navigate(&self, direction: NavigateDirection) -> windows_core::Result<IRawElementProviderFragment> {
        self.not_implemented()
    }
    fn GetRuntimeId(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn BoundingRectangle(&self) -> windows_core::Result<UiaRect> {
        self.not_implemented()
    }
    fn GetEmbeddedFragmentRoots(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn SetFocus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FragmentRoot(&self) -> windows_core::Result<IRawElementProviderFragmentRoot> {
        self.not_implemented()
    }
}

impl IRawElementProviderFragmentRoot_Impl for AccessibilityContractMock_Impl {
    fn ElementProviderFromPoint(&self, x: f64, y: f64) -> windows_core::Result<IRawElementProviderFragment> {
        self.not_implemented()
    }
    fn GetFocus(&self) -> windows_core::Result<IRawElementProviderFragment> {
        self.not_implemented()
    }
}

impl IRawElementProviderHostingAccessibles_Impl for AccessibilityContractMock_Impl {
    fn GetEmbeddedAccessibles(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IRawElementProviderHwndOverride_Impl for AccessibilityContractMock_Impl {
    fn GetOverrideProviderForHwnd(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
}

impl IRawElementProviderSimple_Impl for AccessibilityContractMock_Impl {
    fn ProviderOptions(&self) -> windows_core::Result<ProviderOptions> {
        self.not_implemented()
    }
    fn GetPatternProvider(&self, patternid: UIA_PATTERN_ID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetPropertyValue(&self, propertyid: UIA_PROPERTY_ID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn HostRawElementProvider(&self) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
}

impl IRawElementProviderSimple2_Impl for AccessibilityContractMock_Impl {
    fn ShowContextMenu(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRawElementProviderSimple3_Impl for AccessibilityContractMock_Impl {
    fn GetMetadataValue(&self, targetid: i32, metadataid: UIA_METADATA_ID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IRawElementProviderWindowlessSite_Impl for AccessibilityContractMock_Impl {
    fn GetAdjacentFragment(&self, direction: NavigateDirection) -> windows_core::Result<IRawElementProviderFragment> {
        self.not_implemented()
    }
    fn GetRuntimeIdPrefix(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IRichEditUiaInformation_Impl for AccessibilityContractMock_Impl {
    fn GetBoundaryRectangle(&self, puiarect: *mut UiaRect) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsVisible(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRicheditWindowlessAccessibility_Impl for AccessibilityContractMock_Impl {
    fn CreateProvider(&self, psite: windows_core::Ref<'_, IRawElementProviderWindowlessSite>) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
}

impl IScrollItemProvider_Impl for AccessibilityContractMock_Impl {
    fn ScrollIntoView(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IScrollProvider_Impl for AccessibilityContractMock_Impl {
    fn Scroll(&self, horizontalamount: ScrollAmount, verticalamount: ScrollAmount) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScrollPercent(&self, horizontalpercent: f64, verticalpercent: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HorizontalScrollPercent(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn VerticalScrollPercent(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn HorizontalViewSize(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn VerticalViewSize(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn HorizontallyScrollable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn VerticallyScrollable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ISelectionItemProvider_Impl for AccessibilityContractMock_Impl {
    fn Select(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddToSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFromSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSelected(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SelectionContainer(&self) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
}

impl ISelectionProvider_Impl for AccessibilityContractMock_Impl {
    fn GetSelection(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CanSelectMultiple(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsSelectionRequired(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ISelectionProvider2_Impl for AccessibilityContractMock_Impl {
    fn FirstSelectedItem(&self) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
    fn LastSelectedItem(&self) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
    fn CurrentSelectedItem(&self) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
    fn ItemCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ISpreadsheetItemProvider_Impl for AccessibilityContractMock_Impl {
    fn Formula(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetAnnotationObjects(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetAnnotationTypes(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl ISpreadsheetProvider_Impl for AccessibilityContractMock_Impl {
    fn GetItemByName(&self, name: &windows_core::PCWSTR) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
}

impl IStylesProvider_Impl for AccessibilityContractMock_Impl {
    fn StyleId(&self) -> windows_core::Result<UIA_STYLE_ID> {
        self.not_implemented()
    }
    fn StyleName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn FillColor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FillPatternStyle(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Shape(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn FillPatternColor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ExtendedProperties(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ISynchronizedInputProvider_Impl for AccessibilityContractMock_Impl {
    fn StartListening(&self, inputtype: SynchronizedInputType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITableItemProvider_Impl for AccessibilityContractMock_Impl {
    fn GetRowHeaderItems(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetColumnHeaderItems(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl ITableProvider_Impl for AccessibilityContractMock_Impl {
    fn GetRowHeaders(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetColumnHeaders(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn RowOrColumnMajor(&self) -> windows_core::Result<RowOrColumnMajor> {
        self.not_implemented()
    }
}

impl ITextChildProvider_Impl for AccessibilityContractMock_Impl {
    fn TextContainer(&self) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
    fn TextRange(&self) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
}

impl ITextEditProvider_Impl for AccessibilityContractMock_Impl {
    fn GetActiveComposition(&self) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
    fn GetConversionTarget(&self) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
}

impl ITextProvider_Impl for AccessibilityContractMock_Impl {
    fn GetSelection(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetVisibleRanges(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn RangeFromChild(&self, childelement: windows_core::Ref<'_, IRawElementProviderSimple>) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
    fn RangeFromPoint(&self, point: &UiaPoint) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
    fn DocumentRange(&self) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
    fn SupportedTextSelection(&self) -> windows_core::Result<SupportedTextSelection> {
        self.not_implemented()
    }
}

impl ITextProvider2_Impl for AccessibilityContractMock_Impl {
    fn RangeFromAnnotation(&self, annotationelement: windows_core::Ref<'_, IRawElementProviderSimple>) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
    fn GetCaretRange(&self, isactive: *mut windows_core::BOOL) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
}

impl ITextRangeProvider_Impl for AccessibilityContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
    fn Compare(&self, range: windows_core::Ref<'_, ITextRangeProvider>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CompareEndpoints(&self, endpoint: TextPatternRangeEndpoint, targetrange: windows_core::Ref<'_, ITextRangeProvider>, targetendpoint: TextPatternRangeEndpoint) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ExpandToEnclosingUnit(&self, unit: TextUnit) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindAttribute(&self, attributeid: UIA_TEXTATTRIBUTE_ID, val: &windows::Win32::System::Variant::VARIANT, backward: windows_core::BOOL) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
    fn FindText(&self, text: &windows_core::BSTR, backward: windows_core::BOOL, ignorecase: windows_core::BOOL) -> windows_core::Result<ITextRangeProvider> {
        self.not_implemented()
    }
    fn GetAttributeValue(&self, attributeid: UIA_TEXTATTRIBUTE_ID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetBoundingRectangles(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetEnclosingElement(&self) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
    fn GetText(&self, maxlength: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Move(&self, unit: TextUnit, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveEndpointByUnit(&self, endpoint: TextPatternRangeEndpoint, unit: TextUnit, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveEndpointByRange(&self, endpoint: TextPatternRangeEndpoint, targetrange: windows_core::Ref<'_, ITextRangeProvider>, targetendpoint: TextPatternRangeEndpoint) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Select(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddToSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFromSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScrollIntoView(&self, aligntotop: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChildren(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl ITextRangeProvider2_Impl for AccessibilityContractMock_Impl {
    fn ShowContextMenu(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IToggleProvider_Impl for AccessibilityContractMock_Impl {
    fn Toggle(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ToggleState(&self) -> windows_core::Result<ToggleState> {
        self.not_implemented()
    }
}

impl ITransformProvider_Impl for AccessibilityContractMock_Impl {
    fn Move(&self, x: f64, y: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resize(&self, width: f64, height: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rotate(&self, degrees: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanMove(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CanResize(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CanRotate(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITransformProvider2_Impl for AccessibilityContractMock_Impl {
    fn Zoom(&self, zoom: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanZoom(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ZoomLevel(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn ZoomMinimum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn ZoomMaximum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn ZoomByUnit(&self, zoomunit: ZoomUnit) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomation_Impl for AccessibilityContractMock_Impl {
    fn CompareElements(&self, el1: windows_core::Ref<'_, IUIAutomationElement>, el2: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CompareRuntimeIds(&self, runtimeid1: *const windows::Win32::System::Com::SAFEARRAY, runtimeid2: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetRootElement(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn ElementFromHandle(&self, hwnd: windows::Win32::Foundation::HWND) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn ElementFromPoint(&self, pt: &windows::Win32::Foundation::POINT) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetFocusedElement(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetRootElementBuildCache(&self, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn ElementFromHandleBuildCache(&self, hwnd: windows::Win32::Foundation::HWND, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn ElementFromPointBuildCache(&self, pt: &windows::Win32::Foundation::POINT, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetFocusedElementBuildCache(&self, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CreateTreeWalker(&self, pcondition: windows_core::Ref<'_, IUIAutomationCondition>) -> windows_core::Result<IUIAutomationTreeWalker> {
        self.not_implemented()
    }
    fn ControlViewWalker(&self) -> windows_core::Result<IUIAutomationTreeWalker> {
        self.not_implemented()
    }
    fn ContentViewWalker(&self) -> windows_core::Result<IUIAutomationTreeWalker> {
        self.not_implemented()
    }
    fn RawViewWalker(&self) -> windows_core::Result<IUIAutomationTreeWalker> {
        self.not_implemented()
    }
    fn RawViewCondition(&self) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn ControlViewCondition(&self) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn ContentViewCondition(&self) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreateCacheRequest(&self) -> windows_core::Result<IUIAutomationCacheRequest> {
        self.not_implemented()
    }
    fn CreateTrueCondition(&self) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreateFalseCondition(&self) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreatePropertyCondition(&self, propertyid: UIA_PROPERTY_ID, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreatePropertyConditionEx(&self, propertyid: UIA_PROPERTY_ID, value: &windows::Win32::System::Variant::VARIANT, flags: PropertyConditionFlags) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreateAndCondition(&self, condition1: windows_core::Ref<'_, IUIAutomationCondition>, condition2: windows_core::Ref<'_, IUIAutomationCondition>) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreateAndConditionFromArray(&self, conditions: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreateAndConditionFromNativeArray(&self, conditions: *const Option<IUIAutomationCondition>, conditioncount: i32) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreateOrCondition(&self, condition1: windows_core::Ref<'_, IUIAutomationCondition>, condition2: windows_core::Ref<'_, IUIAutomationCondition>) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreateOrConditionFromArray(&self, conditions: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreateOrConditionFromNativeArray(&self, conditions: *const Option<IUIAutomationCondition>, conditioncount: i32) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn CreateNotCondition(&self, condition: windows_core::Ref<'_, IUIAutomationCondition>) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn AddAutomationEventHandler(&self, eventid: UIA_EVENT_ID, element: windows_core::Ref<'_, IUIAutomationElement>, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAutomationEventHandler(&self, eventid: UIA_EVENT_ID, element: windows_core::Ref<'_, IUIAutomationElement>, handler: windows_core::Ref<'_, IUIAutomationEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPropertyChangedEventHandlerNativeArray(&self, element: windows_core::Ref<'_, IUIAutomationElement>, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationPropertyChangedEventHandler>, propertyarray: *const UIA_PROPERTY_ID, propertycount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPropertyChangedEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationPropertyChangedEventHandler>, propertyarray: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemovePropertyChangedEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, handler: windows_core::Ref<'_, IUIAutomationPropertyChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStructureChangedEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationStructureChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStructureChangedEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, handler: windows_core::Ref<'_, IUIAutomationStructureChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFocusChangedEventHandler(&self, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationFocusChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFocusChangedEventHandler(&self, handler: windows_core::Ref<'_, IUIAutomationFocusChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllEventHandlers(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IntNativeArrayToSafeArray(&self, array: *const i32, arraycount: i32) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn IntSafeArrayToNativeArray(&self, intarray: *const windows::Win32::System::Com::SAFEARRAY, array: *mut *mut i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RectToVariant(&self, rc: &windows::Win32::Foundation::RECT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn VariantToRect(&self, var: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn SafeArrayToRectNativeArray(&self, rects: *const windows::Win32::System::Com::SAFEARRAY, rectarray: *mut *mut windows::Win32::Foundation::RECT) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CreateProxyFactoryEntry(&self, factory: windows_core::Ref<'_, IUIAutomationProxyFactory>) -> windows_core::Result<IUIAutomationProxyFactoryEntry> {
        self.not_implemented()
    }
    fn ProxyFactoryMapping(&self) -> windows_core::Result<IUIAutomationProxyFactoryMapping> {
        self.not_implemented()
    }
    fn GetPropertyProgrammaticName(&self, property: UIA_PROPERTY_ID) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPatternProgrammaticName(&self, pattern: UIA_PATTERN_ID) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PollForPotentialSupportedPatterns(&self, pelement: windows_core::Ref<'_, IUIAutomationElement>, patternids: *mut *mut windows::Win32::System::Com::SAFEARRAY, patternnames: *mut *mut windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PollForPotentialSupportedProperties(&self, pelement: windows_core::Ref<'_, IUIAutomationElement>, propertyids: *mut *mut windows::Win32::System::Com::SAFEARRAY, propertynames: *mut *mut windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckNotSupported(&self, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn ReservedNotSupportedValue(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn ReservedMixedAttributeValue(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn ElementFromIAccessible(&self, accessible: windows_core::Ref<'_, IAccessible>, childid: i32) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn ElementFromIAccessibleBuildCache(&self, accessible: windows_core::Ref<'_, IAccessible>, childid: i32, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
}

impl IUIAutomation2_Impl for AccessibilityContractMock_Impl {
    fn AutoSetFocus(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetAutoSetFocus(&self, autosetfocus: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectionTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetConnectionTimeout(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TransactionTimeout(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetTransactionTimeout(&self, timeout: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomation3_Impl for AccessibilityContractMock_Impl {
    fn AddTextEditTextChangedEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, scope: TreeScope, texteditchangetype: TextEditChangeType, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationTextEditTextChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveTextEditTextChangedEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, handler: windows_core::Ref<'_, IUIAutomationTextEditTextChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomation4_Impl for AccessibilityContractMock_Impl {
    fn AddChangesEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, scope: TreeScope, changetypes: *const i32, changescount: i32, pcacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationChangesEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveChangesEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, handler: windows_core::Ref<'_, IUIAutomationChangesEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomation5_Impl for AccessibilityContractMock_Impl {
    fn AddNotificationEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationNotificationEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveNotificationEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, handler: windows_core::Ref<'_, IUIAutomationNotificationEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomation6_Impl for AccessibilityContractMock_Impl {
    fn CreateEventHandlerGroup(&self) -> windows_core::Result<IUIAutomationEventHandlerGroup> {
        self.not_implemented()
    }
    fn AddEventHandlerGroup(&self, element: windows_core::Ref<'_, IUIAutomationElement>, handlergroup: windows_core::Ref<'_, IUIAutomationEventHandlerGroup>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEventHandlerGroup(&self, element: windows_core::Ref<'_, IUIAutomationElement>, handlergroup: windows_core::Ref<'_, IUIAutomationEventHandlerGroup>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConnectionRecoveryBehavior(&self) -> windows_core::Result<ConnectionRecoveryBehaviorOptions> {
        self.not_implemented()
    }
    fn SetConnectionRecoveryBehavior(&self, connectionrecoverybehavioroptions: ConnectionRecoveryBehaviorOptions) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CoalesceEvents(&self) -> windows_core::Result<CoalesceEventsOptions> {
        self.not_implemented()
    }
    fn SetCoalesceEvents(&self, coalesceeventsoptions: CoalesceEventsOptions) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddActiveTextPositionChangedEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationActiveTextPositionChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveActiveTextPositionChangedEventHandler(&self, element: windows_core::Ref<'_, IUIAutomationElement>, handler: windows_core::Ref<'_, IUIAutomationActiveTextPositionChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationActiveTextPositionChangedEventHandler_Impl for AccessibilityContractMock_Impl {
    fn HandleActiveTextPositionChangedEvent(&self, sender: windows_core::Ref<'_, IUIAutomationElement>, range: windows_core::Ref<'_, IUIAutomationTextRange>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationAndCondition_Impl for AccessibilityContractMock_Impl {
    fn ChildCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetChildrenAsNativeArray(&self, childarray: *mut *mut Option<IUIAutomationCondition>, childarraycount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChildren(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IUIAutomationCondition_Impl for AccessibilityContractMock_Impl {
}

impl IUIAutomationAnnotationPattern_Impl for AccessibilityContractMock_Impl {
    fn CurrentAnnotationTypeId(&self) -> windows_core::Result<UIA_ANNOTATIONTYPE> {
        self.not_implemented()
    }
    fn CurrentAnnotationTypeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentAuthor(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentDateTime(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentTarget(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CachedAnnotationTypeId(&self) -> windows_core::Result<UIA_ANNOTATIONTYPE> {
        self.not_implemented()
    }
    fn CachedAnnotationTypeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedAuthor(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedDateTime(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedTarget(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
}

impl IUIAutomationBoolCondition_Impl for AccessibilityContractMock_Impl {
    fn BooleanValue(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUIAutomationCacheRequest_Impl for AccessibilityContractMock_Impl {
    fn AddProperty(&self, propertyid: UIA_PROPERTY_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPattern(&self, patternid: UIA_PATTERN_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IUIAutomationCacheRequest> {
        self.not_implemented()
    }
    fn TreeScope(&self) -> windows_core::Result<TreeScope> {
        self.not_implemented()
    }
    fn SetTreeScope(&self, scope: TreeScope) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TreeFilter(&self) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
    fn SetTreeFilter(&self, filter: windows_core::Ref<'_, IUIAutomationCondition>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutomationElementMode(&self) -> windows_core::Result<AutomationElementMode> {
        self.not_implemented()
    }
    fn SetAutomationElementMode(&self, mode: AutomationElementMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationChangesEventHandler_Impl for AccessibilityContractMock_Impl {
    fn HandleChangesEvent(&self, sender: windows_core::Ref<'_, IUIAutomationElement>, uiachanges: *const UiaChangeInfo, changescount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationCustomNavigationPattern_Impl for AccessibilityContractMock_Impl {
    fn Navigate(&self, direction: NavigateDirection) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
}

impl IUIAutomationDockPattern_Impl for AccessibilityContractMock_Impl {
    fn SetDockPosition(&self, dockpos: DockPosition) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentDockPosition(&self) -> windows_core::Result<DockPosition> {
        self.not_implemented()
    }
    fn CachedDockPosition(&self) -> windows_core::Result<DockPosition> {
        self.not_implemented()
    }
}

impl IUIAutomationDragPattern_Impl for AccessibilityContractMock_Impl {
    fn CurrentIsGrabbed(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedIsGrabbed(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentDropEffect(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedDropEffect(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentDropEffects(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CachedDropEffects(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetCurrentGrabbedItems(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn GetCachedGrabbedItems(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
}

impl IUIAutomationDropTargetPattern_Impl for AccessibilityContractMock_Impl {
    fn CurrentDropTargetEffect(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedDropTargetEffect(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentDropTargetEffects(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CachedDropTargetEffects(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IUIAutomationElement_Impl for AccessibilityContractMock_Impl {
    fn SetFocus(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRuntimeId(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn FindFirst(&self, scope: TreeScope, condition: windows_core::Ref<'_, IUIAutomationCondition>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn FindAll(&self, scope: TreeScope, condition: windows_core::Ref<'_, IUIAutomationCondition>) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn FindFirstBuildCache(&self, scope: TreeScope, condition: windows_core::Ref<'_, IUIAutomationCondition>, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn FindAllBuildCache(&self, scope: TreeScope, condition: windows_core::Ref<'_, IUIAutomationCondition>, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn BuildUpdatedCache(&self, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetCurrentPropertyValue(&self, propertyid: UIA_PROPERTY_ID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetCurrentPropertyValueEx(&self, propertyid: UIA_PROPERTY_ID, ignoredefaultvalue: windows_core::BOOL) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetCachedPropertyValue(&self, propertyid: UIA_PROPERTY_ID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetCachedPropertyValueEx(&self, propertyid: UIA_PROPERTY_ID, ignoredefaultvalue: windows_core::BOOL) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetCurrentPatternAs(&self, patternid: UIA_PATTERN_ID, riid: *const windows_core::GUID, patternobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCachedPatternAs(&self, patternid: UIA_PATTERN_ID, riid: *const windows_core::GUID, patternobject: *mut *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentPattern(&self, patternid: UIA_PATTERN_ID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetCachedPattern(&self, patternid: UIA_PATTERN_ID) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetCachedParent(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetCachedChildren(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CurrentProcessId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentControlType(&self) -> windows_core::Result<UIA_CONTROLTYPE_ID> {
        self.not_implemented()
    }
    fn CurrentLocalizedControlType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentAcceleratorKey(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentAccessKey(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentHasKeyboardFocus(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentIsKeyboardFocusable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentIsEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentAutomationId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentClassName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentHelpText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentCulture(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentIsControlElement(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentIsContentElement(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentIsPassword(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentNativeWindowHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn CurrentItemType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentIsOffscreen(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentOrientation(&self) -> windows_core::Result<OrientationType> {
        self.not_implemented()
    }
    fn CurrentFrameworkId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentIsRequiredForForm(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentItemStatus(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentBoundingRectangle(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn CurrentLabeledBy(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CurrentAriaRole(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentAriaProperties(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentIsDataValidForForm(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentControllerFor(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CurrentDescribedBy(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CurrentFlowsTo(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CurrentProviderDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedProcessId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedControlType(&self) -> windows_core::Result<UIA_CONTROLTYPE_ID> {
        self.not_implemented()
    }
    fn CachedLocalizedControlType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedAcceleratorKey(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedAccessKey(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedHasKeyboardFocus(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedIsKeyboardFocusable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedIsEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedAutomationId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedClassName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedHelpText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedCulture(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedIsControlElement(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedIsContentElement(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedIsPassword(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedNativeWindowHandle(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn CachedItemType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedIsOffscreen(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedOrientation(&self) -> windows_core::Result<OrientationType> {
        self.not_implemented()
    }
    fn CachedFrameworkId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedIsRequiredForForm(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedItemStatus(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedBoundingRectangle(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn CachedLabeledBy(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CachedAriaRole(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedAriaProperties(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedIsDataValidForForm(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedControllerFor(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CachedDescribedBy(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CachedFlowsTo(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CachedProviderDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetClickablePoint(&self, clickable: *mut windows::Win32::Foundation::POINT) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUIAutomationElement2_Impl for AccessibilityContractMock_Impl {
    fn CurrentOptimizeForVisualContent(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedOptimizeForVisualContent(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentLiveSetting(&self) -> windows_core::Result<LiveSetting> {
        self.not_implemented()
    }
    fn CachedLiveSetting(&self) -> windows_core::Result<LiveSetting> {
        self.not_implemented()
    }
    fn CurrentFlowsFrom(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CachedFlowsFrom(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
}

impl IUIAutomationElement3_Impl for AccessibilityContractMock_Impl {
    fn ShowContextMenu(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentIsPeripheral(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedIsPeripheral(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUIAutomationElement4_Impl for AccessibilityContractMock_Impl {
    fn CurrentPositionInSet(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentSizeOfSet(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentAnnotationTypes(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CurrentAnnotationObjects(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CachedPositionInSet(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedSizeOfSet(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedLevel(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedAnnotationTypes(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CachedAnnotationObjects(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
}

impl IUIAutomationElement5_Impl for AccessibilityContractMock_Impl {
    fn CurrentLandmarkType(&self) -> windows_core::Result<UIA_LANDMARKTYPE_ID> {
        self.not_implemented()
    }
    fn CurrentLocalizedLandmarkType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedLandmarkType(&self) -> windows_core::Result<UIA_LANDMARKTYPE_ID> {
        self.not_implemented()
    }
    fn CachedLocalizedLandmarkType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IUIAutomationElement6_Impl for AccessibilityContractMock_Impl {
    fn CurrentFullDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedFullDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IUIAutomationElement7_Impl for AccessibilityContractMock_Impl {
    fn FindFirstWithOptions(&self, scope: TreeScope, condition: windows_core::Ref<'_, IUIAutomationCondition>, traversaloptions: TreeTraversalOptions, root: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn FindAllWithOptions(&self, scope: TreeScope, condition: windows_core::Ref<'_, IUIAutomationCondition>, traversaloptions: TreeTraversalOptions, root: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn FindFirstWithOptionsBuildCache(&self, scope: TreeScope, condition: windows_core::Ref<'_, IUIAutomationCondition>, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, traversaloptions: TreeTraversalOptions, root: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn FindAllWithOptionsBuildCache(&self, scope: TreeScope, condition: windows_core::Ref<'_, IUIAutomationCondition>, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, traversaloptions: TreeTraversalOptions, root: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn GetCurrentMetadataValue(&self, targetid: i32, metadataid: UIA_METADATA_ID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IUIAutomationElement8_Impl for AccessibilityContractMock_Impl {
    fn CurrentHeadingLevel(&self) -> windows_core::Result<UIA_HEADINGLEVEL_ID> {
        self.not_implemented()
    }
    fn CachedHeadingLevel(&self) -> windows_core::Result<UIA_HEADINGLEVEL_ID> {
        self.not_implemented()
    }
}

impl IUIAutomationElement9_Impl for AccessibilityContractMock_Impl {
    fn CurrentIsDialog(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedIsDialog(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUIAutomationElementArray_Impl for AccessibilityContractMock_Impl {
    fn Length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetElement(&self, index: i32) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
}

impl IUIAutomationEventHandler_Impl for AccessibilityContractMock_Impl {
    fn HandleAutomationEvent(&self, sender: windows_core::Ref<'_, IUIAutomationElement>, eventid: UIA_EVENT_ID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationEventHandlerGroup_Impl for AccessibilityContractMock_Impl {
    fn AddActiveTextPositionChangedEventHandler(&self, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationActiveTextPositionChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAutomationEventHandler(&self, eventid: UIA_EVENT_ID, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddChangesEventHandler(&self, scope: TreeScope, changetypes: *const i32, changescount: i32, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationChangesEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddNotificationEventHandler(&self, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationNotificationEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPropertyChangedEventHandler(&self, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationPropertyChangedEventHandler>, propertyarray: *const UIA_PROPERTY_ID, propertycount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStructureChangedEventHandler(&self, scope: TreeScope, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationStructureChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTextEditTextChangedEventHandler(&self, scope: TreeScope, texteditchangetype: TextEditChangeType, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>, handler: windows_core::Ref<'_, IUIAutomationTextEditTextChangedEventHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationExpandCollapsePattern_Impl for AccessibilityContractMock_Impl {
    fn Expand(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Collapse(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentExpandCollapseState(&self) -> windows_core::Result<ExpandCollapseState> {
        self.not_implemented()
    }
    fn CachedExpandCollapseState(&self) -> windows_core::Result<ExpandCollapseState> {
        self.not_implemented()
    }
}

impl IUIAutomationFocusChangedEventHandler_Impl for AccessibilityContractMock_Impl {
    fn HandleFocusChangedEvent(&self, sender: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationGridItemPattern_Impl for AccessibilityContractMock_Impl {
    fn CurrentContainingGrid(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CurrentRow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentColumn(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentRowSpan(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentColumnSpan(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedContainingGrid(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CachedRow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedColumn(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedRowSpan(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedColumnSpan(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IUIAutomationGridPattern_Impl for AccessibilityContractMock_Impl {
    fn GetItem(&self, row: i32, column: i32) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CurrentRowCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentColumnCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedRowCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedColumnCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IUIAutomationInvokePattern_Impl for AccessibilityContractMock_Impl {
    fn Invoke(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationItemContainerPattern_Impl for AccessibilityContractMock_Impl {
    fn FindItemByProperty(&self, pstartafter: windows_core::Ref<'_, IUIAutomationElement>, propertyid: UIA_PROPERTY_ID, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
}

impl IUIAutomationLegacyIAccessiblePattern_Impl for AccessibilityContractMock_Impl {
    fn Select(&self, flagsselect: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoDefaultAction(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(&self, szvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentChildId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentValue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentRole(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CurrentState(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CurrentHelp(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentKeyboardShortcut(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCurrentSelection(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CurrentDefaultAction(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedChildId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedValue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedRole(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CachedState(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CachedHelp(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedKeyboardShortcut(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCachedSelection(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CachedDefaultAction(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetIAccessible(&self) -> windows_core::Result<IAccessible> {
        self.not_implemented()
    }
}

impl IUIAutomationMultipleViewPattern_Impl for AccessibilityContractMock_Impl {
    fn GetViewName(&self, view: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCurrentView(&self, view: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentCurrentView(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetCurrentSupportedViews(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CachedCurrentView(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetCachedSupportedViews(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IUIAutomationNotCondition_Impl for AccessibilityContractMock_Impl {
    fn GetChild(&self) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
}

impl IUIAutomationNotificationEventHandler_Impl for AccessibilityContractMock_Impl {
    fn HandleNotificationEvent(&self, sender: windows_core::Ref<'_, IUIAutomationElement>, notificationkind: NotificationKind, notificationprocessing: NotificationProcessing, displaystring: &windows_core::BSTR, activityid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationObjectModelPattern_Impl for AccessibilityContractMock_Impl {
    fn GetUnderlyingObjectModel(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IUIAutomationOrCondition_Impl for AccessibilityContractMock_Impl {
    fn ChildCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetChildrenAsNativeArray(&self, childarray: *mut *mut Option<IUIAutomationCondition>, childarraycount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChildren(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IUIAutomationPatternHandler_Impl for AccessibilityContractMock_Impl {
    fn CreateClientWrapper(&self, ppatterninstance: windows_core::Ref<'_, IUIAutomationPatternInstance>) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Dispatch(&self, ptarget: windows_core::Ref<'_, windows_core::IUnknown>, index: u32, pparams: *const UIAutomationParameter, cparams: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationPatternInstance_Impl for AccessibilityContractMock_Impl {
    fn GetProperty(&self, index: u32, cached: windows_core::BOOL, r#type: UIAutomationType, pptr: *mut core::ffi::c_void) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CallMethod(&self, index: u32, pparams: *const UIAutomationParameter, cparams: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationPropertyChangedEventHandler_Impl for AccessibilityContractMock_Impl {
    fn HandlePropertyChangedEvent(&self, sender: windows_core::Ref<'_, IUIAutomationElement>, propertyid: UIA_PROPERTY_ID, newvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationPropertyCondition_Impl for AccessibilityContractMock_Impl {
    fn PropertyId(&self) -> windows_core::Result<UIA_PROPERTY_ID> {
        self.not_implemented()
    }
    fn PropertyValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PropertyConditionFlags(&self) -> windows_core::Result<PropertyConditionFlags> {
        self.not_implemented()
    }
}

impl IUIAutomationProxyFactory_Impl for AccessibilityContractMock_Impl {
    fn CreateProvider(&self, hwnd: windows::Win32::Foundation::HWND, idobject: i32, idchild: i32) -> windows_core::Result<IRawElementProviderSimple> {
        self.not_implemented()
    }
    fn ProxyFactoryId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IUIAutomationProxyFactoryEntry_Impl for AccessibilityContractMock_Impl {
    fn ProxyFactory(&self) -> windows_core::Result<IUIAutomationProxyFactory> {
        self.not_implemented()
    }
    fn ClassName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ImageName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AllowSubstringMatch(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CanCheckBaseClass(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn NeedsAdviseEvents(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetClassName(&self, classname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetImageName(&self, imagename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllowSubstringMatch(&self, allowsubstringmatch: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCanCheckBaseClass(&self, cancheckbaseclass: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNeedsAdviseEvents(&self, adviseevents: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWinEventsForAutomationEvent(&self, eventid: UIA_EVENT_ID, propertyid: UIA_PROPERTY_ID, winevents: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetWinEventsForAutomationEvent(&self, eventid: UIA_EVENT_ID, propertyid: UIA_PROPERTY_ID) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IUIAutomationProxyFactoryMapping_Impl for AccessibilityContractMock_Impl {
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTable(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetEntry(&self, index: u32) -> windows_core::Result<IUIAutomationProxyFactoryEntry> {
        self.not_implemented()
    }
    fn SetTable(&self, factorylist: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertEntries(&self, before: u32, factorylist: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertEntry(&self, before: u32, factory: windows_core::Ref<'_, IUIAutomationProxyFactoryEntry>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveEntry(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearTable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestoreDefaultTable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationRangeValuePattern_Impl for AccessibilityContractMock_Impl {
    fn SetValue(&self, val: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentValue(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CurrentIsReadOnly(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentMaximum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CurrentMinimum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CurrentLargeChange(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CurrentSmallChange(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedValue(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedIsReadOnly(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedMaximum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedMinimum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedLargeChange(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedSmallChange(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
}

impl IUIAutomationRegistrar_Impl for AccessibilityContractMock_Impl {
    fn RegisterProperty(&self, property: *const UIAutomationPropertyInfo) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RegisterEvent(&self, event: *const UIAutomationEventInfo) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RegisterPattern(&self, pattern: *const UIAutomationPatternInfo, ppatternid: *mut i32, ppatternavailablepropertyid: *mut i32, propertyidcount: u32, ppropertyids: *mut i32, eventidcount: u32, peventids: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationScrollItemPattern_Impl for AccessibilityContractMock_Impl {
    fn ScrollIntoView(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationScrollPattern_Impl for AccessibilityContractMock_Impl {
    fn Scroll(&self, horizontalamount: ScrollAmount, verticalamount: ScrollAmount) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetScrollPercent(&self, horizontalpercent: f64, verticalpercent: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentHorizontalScrollPercent(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CurrentVerticalScrollPercent(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CurrentHorizontalViewSize(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CurrentVerticalViewSize(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CurrentHorizontallyScrollable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentVerticallyScrollable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedHorizontalScrollPercent(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedVerticalScrollPercent(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedHorizontalViewSize(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedVerticalViewSize(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedHorizontallyScrollable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedVerticallyScrollable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUIAutomationSelectionItemPattern_Impl for AccessibilityContractMock_Impl {
    fn Select(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddToSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFromSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentIsSelected(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentSelectionContainer(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CachedIsSelected(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedSelectionContainer(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
}

impl IUIAutomationSelectionPattern_Impl for AccessibilityContractMock_Impl {
    fn GetCurrentSelection(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CurrentCanSelectMultiple(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentIsSelectionRequired(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCachedSelection(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CachedCanSelectMultiple(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedIsSelectionRequired(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUIAutomationSelectionPattern2_Impl for AccessibilityContractMock_Impl {
    fn CurrentFirstSelectedItem(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CurrentLastSelectedItem(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CurrentCurrentSelectedItem(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CurrentItemCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedFirstSelectedItem(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CachedLastSelectedItem(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CachedCurrentSelectedItem(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn CachedItemCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IUIAutomationSpreadsheetItemPattern_Impl for AccessibilityContractMock_Impl {
    fn CurrentFormula(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCurrentAnnotationObjects(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn GetCurrentAnnotationTypes(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn CachedFormula(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCachedAnnotationObjects(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn GetCachedAnnotationTypes(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IUIAutomationSpreadsheetPattern_Impl for AccessibilityContractMock_Impl {
    fn GetItemByName(&self, name: &windows_core::BSTR) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
}

impl IUIAutomationStructureChangedEventHandler_Impl for AccessibilityContractMock_Impl {
    fn HandleStructureChangedEvent(&self, sender: windows_core::Ref<'_, IUIAutomationElement>, changetype: StructureChangeType, runtimeid: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationStylesPattern_Impl for AccessibilityContractMock_Impl {
    fn CurrentStyleId(&self) -> windows_core::Result<UIA_STYLE_ID> {
        self.not_implemented()
    }
    fn CurrentStyleName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentFillColor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentFillPatternStyle(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentShape(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentFillPatternColor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CurrentExtendedProperties(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCurrentExtendedPropertiesAsArray(&self, propertyarray: *mut *mut ExtendedProperty, propertycount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CachedStyleId(&self) -> windows_core::Result<UIA_STYLE_ID> {
        self.not_implemented()
    }
    fn CachedStyleName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedFillColor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedFillPatternStyle(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedShape(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedFillPatternColor(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CachedExtendedProperties(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCachedExtendedPropertiesAsArray(&self, propertyarray: *mut *mut ExtendedProperty, propertycount: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationSynchronizedInputPattern_Impl for AccessibilityContractMock_Impl {
    fn StartListening(&self, inputtype: SynchronizedInputType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cancel(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationTableItemPattern_Impl for AccessibilityContractMock_Impl {
    fn GetCurrentRowHeaderItems(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn GetCurrentColumnHeaderItems(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn GetCachedRowHeaderItems(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn GetCachedColumnHeaderItems(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
}

impl IUIAutomationTablePattern_Impl for AccessibilityContractMock_Impl {
    fn GetCurrentRowHeaders(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn GetCurrentColumnHeaders(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CurrentRowOrColumnMajor(&self) -> windows_core::Result<RowOrColumnMajor> {
        self.not_implemented()
    }
    fn GetCachedRowHeaders(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn GetCachedColumnHeaders(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn CachedRowOrColumnMajor(&self) -> windows_core::Result<RowOrColumnMajor> {
        self.not_implemented()
    }
}

impl IUIAutomationTextChildPattern_Impl for AccessibilityContractMock_Impl {
    fn TextContainer(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn TextRange(&self) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
}

impl IUIAutomationTextEditPattern_Impl for AccessibilityContractMock_Impl {
    fn GetActiveComposition(&self) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
    fn GetConversionTarget(&self) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
}

impl IUIAutomationTextPattern_Impl for AccessibilityContractMock_Impl {
    fn RangeFromPoint(&self, pt: &windows::Win32::Foundation::POINT) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
    fn RangeFromChild(&self, child: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
    fn GetSelection(&self) -> windows_core::Result<IUIAutomationTextRangeArray> {
        self.not_implemented()
    }
    fn GetVisibleRanges(&self) -> windows_core::Result<IUIAutomationTextRangeArray> {
        self.not_implemented()
    }
    fn DocumentRange(&self) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
    fn SupportedTextSelection(&self) -> windows_core::Result<SupportedTextSelection> {
        self.not_implemented()
    }
}

impl IUIAutomationTextEditTextChangedEventHandler_Impl for AccessibilityContractMock_Impl {
    fn HandleTextEditTextChangedEvent(&self, sender: windows_core::Ref<'_, IUIAutomationElement>, texteditchangetype: TextEditChangeType, eventstrings: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationTextPattern2_Impl for AccessibilityContractMock_Impl {
    fn RangeFromAnnotation(&self, annotation: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
    fn GetCaretRange(&self, isactive: *mut windows_core::BOOL) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
}

impl IUIAutomationTextRange_Impl for AccessibilityContractMock_Impl {
    fn Clone(&self) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
    fn Compare(&self, range: windows_core::Ref<'_, IUIAutomationTextRange>) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CompareEndpoints(&self, srcendpoint: TextPatternRangeEndpoint, range: windows_core::Ref<'_, IUIAutomationTextRange>, targetendpoint: TextPatternRangeEndpoint) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ExpandToEnclosingUnit(&self, textunit: TextUnit) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FindAttribute(&self, attr: UIA_TEXTATTRIBUTE_ID, val: &windows::Win32::System::Variant::VARIANT, backward: windows_core::BOOL) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
    fn FindText(&self, text: &windows_core::BSTR, backward: windows_core::BOOL, ignorecase: windows_core::BOOL) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
    fn GetAttributeValue(&self, attr: UIA_TEXTATTRIBUTE_ID) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetBoundingRectangles(&self) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
    fn GetEnclosingElement(&self) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetText(&self, maxlength: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Move(&self, unit: TextUnit, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveEndpointByUnit(&self, endpoint: TextPatternRangeEndpoint, unit: TextUnit, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MoveEndpointByRange(&self, srcendpoint: TextPatternRangeEndpoint, range: windows_core::Ref<'_, IUIAutomationTextRange>, targetendpoint: TextPatternRangeEndpoint) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Select(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddToSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFromSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScrollIntoView(&self, aligntotop: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetChildren(&self) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
}

impl IUIAutomationTextRange2_Impl for AccessibilityContractMock_Impl {
    fn ShowContextMenu(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationTextRange3_Impl for AccessibilityContractMock_Impl {
    fn GetEnclosingElementBuildCache(&self, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetChildrenBuildCache(&self, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElementArray> {
        self.not_implemented()
    }
    fn GetAttributeValues(&self, attributeids: *const UIA_TEXTATTRIBUTE_ID, attributeidcount: i32) -> windows_core::Result<*mut windows::Win32::System::Com::SAFEARRAY> {
        self.not_implemented()
    }
}

impl IUIAutomationTextRangeArray_Impl for AccessibilityContractMock_Impl {
    fn Length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetElement(&self, index: i32) -> windows_core::Result<IUIAutomationTextRange> {
        self.not_implemented()
    }
}

impl IUIAutomationTogglePattern_Impl for AccessibilityContractMock_Impl {
    fn Toggle(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentToggleState(&self) -> windows_core::Result<ToggleState> {
        self.not_implemented()
    }
    fn CachedToggleState(&self) -> windows_core::Result<ToggleState> {
        self.not_implemented()
    }
}

impl IUIAutomationTransformPattern_Impl for AccessibilityContractMock_Impl {
    fn Move(&self, x: f64, y: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resize(&self, width: f64, height: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rotate(&self, degrees: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentCanMove(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentCanResize(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentCanRotate(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedCanMove(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedCanResize(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedCanRotate(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUIAutomationTransformPattern2_Impl for AccessibilityContractMock_Impl {
    fn Zoom(&self, zoomvalue: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ZoomByUnit(&self, zoomunit: ZoomUnit) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentCanZoom(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedCanZoom(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentZoomLevel(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedZoomLevel(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CurrentZoomMinimum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedZoomMinimum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CurrentZoomMaximum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn CachedZoomMaximum(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
}

impl IUIAutomationTreeWalker_Impl for AccessibilityContractMock_Impl {
    fn GetParentElement(&self, element: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetFirstChildElement(&self, element: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetLastChildElement(&self, element: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetNextSiblingElement(&self, element: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetPreviousSiblingElement(&self, element: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn NormalizeElement(&self, element: windows_core::Ref<'_, IUIAutomationElement>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetParentElementBuildCache(&self, element: windows_core::Ref<'_, IUIAutomationElement>, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetFirstChildElementBuildCache(&self, element: windows_core::Ref<'_, IUIAutomationElement>, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetLastChildElementBuildCache(&self, element: windows_core::Ref<'_, IUIAutomationElement>, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetNextSiblingElementBuildCache(&self, element: windows_core::Ref<'_, IUIAutomationElement>, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn GetPreviousSiblingElementBuildCache(&self, element: windows_core::Ref<'_, IUIAutomationElement>, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn NormalizeElementBuildCache(&self, element: windows_core::Ref<'_, IUIAutomationElement>, cacherequest: windows_core::Ref<'_, IUIAutomationCacheRequest>) -> windows_core::Result<IUIAutomationElement> {
        self.not_implemented()
    }
    fn Condition(&self) -> windows_core::Result<IUIAutomationCondition> {
        self.not_implemented()
    }
}

impl IUIAutomationValuePattern_Impl for AccessibilityContractMock_Impl {
    fn SetValue(&self, val: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentValue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CurrentIsReadOnly(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedValue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CachedIsReadOnly(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IUIAutomationVirtualizedItemPattern_Impl for AccessibilityContractMock_Impl {
    fn Realize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAutomationWindowPattern_Impl for AccessibilityContractMock_Impl {
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForInputIdle(&self, milliseconds: i32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetWindowVisualState(&self, state: WindowVisualState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentCanMaximize(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentCanMinimize(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentIsModal(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentIsTopmost(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CurrentWindowVisualState(&self) -> windows_core::Result<WindowVisualState> {
        self.not_implemented()
    }
    fn CurrentWindowInteractionState(&self) -> windows_core::Result<WindowInteractionState> {
        self.not_implemented()
    }
    fn CachedCanMaximize(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedCanMinimize(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedIsModal(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedIsTopmost(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CachedWindowVisualState(&self) -> windows_core::Result<WindowVisualState> {
        self.not_implemented()
    }
    fn CachedWindowInteractionState(&self) -> windows_core::Result<WindowInteractionState> {
        self.not_implemented()
    }
}

impl IValueProvider_Impl for AccessibilityContractMock_Impl {
    fn SetValue(&self, val: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsReadOnly(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IVirtualizedItemProvider_Impl for AccessibilityContractMock_Impl {
    fn Realize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IWindowProvider_Impl for AccessibilityContractMock_Impl {
    fn SetVisualState(&self, state: WindowVisualState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WaitForInputIdle(&self, milliseconds: i32) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CanMaximize(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn CanMinimize(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsModal(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn WindowVisualState(&self) -> windows_core::Result<WindowVisualState> {
        self.not_implemented()
    }
    fn WindowInteractionState(&self) -> windows_core::Result<WindowInteractionState> {
        self.not_implemented()
    }
    fn IsTopmost(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

#[test]
fn accessibility_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(AccessibilityContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAccIdentity>();
            let _ = (interface.vtable().GetIdentityString)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccPropServer>();
            let _ = (interface.vtable().GetPropValue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccPropServices>();
            let _ = (interface.vtable().SetPropValue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPropServer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearProps)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHwndProp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHwndPropStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHwndPropServer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearHwndProps)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ComposeHwndIdentityString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DecomposeHwndIdentityString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHmenuProp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHmenuPropStr)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetHmenuPropServer)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearHmenuProps)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ComposeHmenuIdentityString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DecomposeHmenuIdentityString)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessible>();
            let _ = (interface.vtable().accParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accChildCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_accChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accRole)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accState)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accHelp)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accHelpTopic)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().get_accKeyboardShortcut)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().accFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().accSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_accDefaultAction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().accSelect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().accLocation)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().accNavigate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().accHitTest)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().accDoDefaultAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_accName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().put_accValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessibleEx>();
            let _ = (interface.vtable().GetObjectForChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIAccessiblePair)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRuntimeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConvertReturnedElement)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessibleHandler>();
            let _ = (interface.vtable().AccessibleObjectFromID)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessibleHostingElementProviders>();
            let _ = (interface.vtable().GetEmbeddedFragmentRoots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectIdForProvider)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAccessibleWindowlessSite>();
            let _ = (interface.vtable().AcquireObjectIdRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ReleaseObjectIdRange)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().QueryObjectIdRanges)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParentAccessible)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAnnotationProvider>();
            let _ = (interface.vtable().AnnotationTypeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AnnotationTypeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Author)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Target)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICustomNavigationProvider>();
            let _ = (interface.vtable().Navigate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDockProvider>();
            let _ = (interface.vtable().SetDockPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DockPosition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDragProvider>();
            let _ = (interface.vtable().IsGrabbed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DropEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DropEffects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGrabbedItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDropTargetProvider>();
            let _ = (interface.vtable().DropTargetEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DropTargetEffects)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IExpandCollapseProvider>();
            let _ = (interface.vtable().Expand)(interface.as_raw());
            let _ = (interface.vtable().Collapse)(interface.as_raw());
            let _ = (interface.vtable().ExpandCollapseState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGridItemProvider>();
            let _ = (interface.vtable().Row)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Column)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RowSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ColumnSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContainingGrid)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGridProvider>();
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RowCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ColumnCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInvokeProvider>();
            let _ = (interface.vtable().Invoke)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IItemContainerProvider>();
            let _ = (interface.vtable().FindItemByProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ILegacyIAccessibleProvider>();
            let _ = (interface.vtable().Select)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DoDefaultAction)(interface.as_raw());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIAccessible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChildId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Role)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Help)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeyboardShortcut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultAction)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMultipleViewProvider>();
            let _ = (interface.vtable().GetViewName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCurrentView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSupportedViews)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectModelProvider>();
            let _ = (interface.vtable().GetUnderlyingObjectModel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IProxyProviderWinEventHandler>();
            let _ = (interface.vtable().RespondToWinEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IProxyProviderWinEventSink>();
            let _ = (interface.vtable().AddAutomationPropertyChangedEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddAutomationEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddStructureChangedEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRangeValueProvider>();
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Maximum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Minimum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LargeChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SmallChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRawElementProviderAdviseEvents>();
            let _ = (interface.vtable().AdviseEventAdded)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AdviseEventRemoved)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRawElementProviderFragment>();
            let _ = (interface.vtable().Navigate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRuntimeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BoundingRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEmbeddedFragmentRoots)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFocus)(interface.as_raw());
            let _ = (interface.vtable().FragmentRoot)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRawElementProviderFragmentRoot>();
            let _ = (interface.vtable().ElementProviderFromPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFocus)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRawElementProviderHostingAccessibles>();
            let _ = (interface.vtable().GetEmbeddedAccessibles)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRawElementProviderHwndOverride>();
            let _ = (interface.vtable().GetOverrideProviderForHwnd)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRawElementProviderSimple>();
            let _ = (interface.vtable().ProviderOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPatternProvider)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HostRawElementProvider)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRawElementProviderSimple2>();
            let _ = (interface.vtable().ShowContextMenu)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRawElementProviderSimple3>();
            let _ = (interface.vtable().GetMetadataValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRawElementProviderWindowlessSite>();
            let _ = (interface.vtable().GetAdjacentFragment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRuntimeIdPrefix)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRichEditUiaInformation>();
            let _ = (interface.vtable().GetBoundaryRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsVisible)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IRicheditWindowlessAccessibility>();
            let _ = (interface.vtable().CreateProvider)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IScrollItemProvider>();
            let _ = (interface.vtable().ScrollIntoView)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IScrollProvider>();
            let _ = (interface.vtable().Scroll)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScrollPercent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().HorizontalScrollPercent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VerticalScrollPercent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HorizontalViewSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VerticalViewSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HorizontallyScrollable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VerticallyScrollable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISelectionItemProvider>();
            let _ = (interface.vtable().Select)(interface.as_raw());
            let _ = (interface.vtable().AddToSelection)(interface.as_raw());
            let _ = (interface.vtable().RemoveFromSelection)(interface.as_raw());
            let _ = (interface.vtable().IsSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelectionContainer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISelectionProvider>();
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanSelectMultiple)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSelectionRequired)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISelectionProvider2>();
            let _ = (interface.vtable().FirstSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ItemCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpreadsheetItemProvider>();
            let _ = (interface.vtable().Formula)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAnnotationObjects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAnnotationTypes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISpreadsheetProvider>();
            let _ = (interface.vtable().GetItemByName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IStylesProvider>();
            let _ = (interface.vtable().StyleId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StyleName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FillColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FillPatternStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FillPatternColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISynchronizedInputProvider>();
            let _ = (interface.vtable().StartListening)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ITableItemProvider>();
            let _ = (interface.vtable().GetRowHeaderItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumnHeaderItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITableProvider>();
            let _ = (interface.vtable().GetRowHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColumnHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RowOrColumnMajor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextChildProvider>();
            let _ = (interface.vtable().TextContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TextRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextEditProvider>();
            let _ = (interface.vtable().GetActiveComposition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConversionTarget)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextProvider>();
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVisibleRanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RangeFromChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RangeFromPoint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DocumentRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportedTextSelection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextProvider2>();
            let _ = (interface.vtable().RangeFromAnnotation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCaretRange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextRangeProvider>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Compare)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareEndpoints)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExpandToEnclosingUnit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributeValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBoundingRectangles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnclosingElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveEndpointByUnit)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveEndpointByRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Select)(interface.as_raw());
            let _ = (interface.vtable().AddToSelection)(interface.as_raw());
            let _ = (interface.vtable().RemoveFromSelection)(interface.as_raw());
            let _ = (interface.vtable().ScrollIntoView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChildren)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextRangeProvider2>();
            let _ = (interface.vtable().ShowContextMenu)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IToggleProvider>();
            let _ = (interface.vtable().Toggle)(interface.as_raw());
            let _ = (interface.vtable().ToggleState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransformProvider>();
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Resize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Rotate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanMove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanResize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanRotate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITransformProvider2>();
            let _ = (interface.vtable().Zoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanZoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ZoomLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ZoomMinimum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ZoomMaximum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ZoomByUnit)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomation>();
            let _ = (interface.vtable().CompareElements)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareRuntimeIds)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRootElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ElementFromHandle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ElementFromPoint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFocusedElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRootElementBuildCache)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ElementFromHandleBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ElementFromPointBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFocusedElementBuildCache)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTreeWalker)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ControlViewWalker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContentViewWalker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RawViewWalker)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RawViewCondition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ControlViewCondition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContentViewCondition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateCacheRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateTrueCondition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateFalseCondition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePropertyCondition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreatePropertyConditionEx)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAndCondition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAndConditionFromArray)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateAndConditionFromNativeArray)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateOrCondition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateOrConditionFromArray)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateOrConditionFromNativeArray)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateNotCondition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddAutomationEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAutomationEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPropertyChangedEventHandlerNativeArray)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPropertyChangedEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemovePropertyChangedEventHandler)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddStructureChangedEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveStructureChangedEventHandler)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddFocusChangedEventHandler)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveFocusChangedEventHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAllEventHandlers)(interface.as_raw());
            let _ = (interface.vtable().IntNativeArrayToSafeArray)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IntSafeArrayToNativeArray)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RectToVariant)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().VariantToRect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SafeArrayToRectNativeArray)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateProxyFactoryEntry)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ProxyFactoryMapping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyProgrammaticName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPatternProgrammaticName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().PollForPotentialSupportedPatterns)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PollForPotentialSupportedProperties)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CheckNotSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ReservedNotSupportedValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReservedMixedAttributeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ElementFromIAccessible)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ElementFromIAccessibleBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomation2>();
            let _ = (interface.vtable().AutoSetFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoSetFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectionTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConnectionTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransactionTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransactionTimeout)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomation3>();
            let _ = (interface.vtable().AddTextEditTextChangedEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveTextEditTextChangedEventHandler)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomation4>();
            let _ = (interface.vtable().AddChangesEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveChangesEventHandler)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomation5>();
            let _ = (interface.vtable().AddNotificationEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveNotificationEventHandler)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomation6>();
            let _ = (interface.vtable().CreateEventHandlerGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddEventHandlerGroup)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveEventHandlerGroup)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ConnectionRecoveryBehavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetConnectionRecoveryBehavior)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CoalesceEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCoalesceEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddActiveTextPositionChangedEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveActiveTextPositionChangedEventHandler)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationActiveTextPositionChangedEventHandler>();
            let _ = (interface.vtable().HandleActiveTextPositionChangedEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationAndCondition>();
            let _ = (interface.vtable().ChildCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChildrenAsNativeArray)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChildren)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationCondition>();
        }
        {
            let interface = object.as_interface::<IUIAutomationAnnotationPattern>();
            let _ = (interface.vtable().CurrentAnnotationTypeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAnnotationTypeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAuthor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedAnnotationTypeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedAnnotationTypeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedAuthor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedDateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedTarget)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationBoolCondition>();
            let _ = (interface.vtable().BooleanValue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationCacheRequest>();
            let _ = (interface.vtable().AddProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPattern)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TreeScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTreeScope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TreeFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTreeFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutomationElementMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutomationElementMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationChangesEventHandler>();
            let _ = (interface.vtable().HandleChangesEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationCustomNavigationPattern>();
            let _ = (interface.vtable().Navigate)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationDockPattern>();
            let _ = (interface.vtable().SetDockPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDockPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedDockPosition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationDragPattern>();
            let _ = (interface.vtable().CurrentIsGrabbed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsGrabbed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDropEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedDropEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDropEffects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedDropEffects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentGrabbedItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedGrabbedItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationDropTargetPattern>();
            let _ = (interface.vtable().CurrentDropTargetEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedDropTargetEffect)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDropTargetEffects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedDropTargetEffects)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationElement>();
            let _ = (interface.vtable().SetFocus)(interface.as_raw());
            let _ = (interface.vtable().GetRuntimeId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindFirst)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindAll)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindFirstBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindAllBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BuildUpdatedCache)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentPropertyValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentPropertyValueEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCachedPropertyValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCachedPropertyValueEx)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentPatternAs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCachedPatternAs)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentPattern)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCachedPattern)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCachedParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedChildren)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentControlType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentLocalizedControlType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAcceleratorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAccessKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentHasKeyboardFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsKeyboardFocusable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAutomationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentClassName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentHelpText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCulture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsControlElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsContentElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsPassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentNativeWindowHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentItemType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsOffscreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentOrientation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentFrameworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsRequiredForForm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentItemStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentBoundingRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentLabeledBy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAriaRole)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAriaProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsDataValidForForm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentControllerFor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDescribedBy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentFlowsTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentProviderDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedProcessId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedControlType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedLocalizedControlType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedAcceleratorKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedAccessKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedHasKeyboardFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsKeyboardFocusable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedAutomationId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedClassName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedHelpText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedCulture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsControlElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsContentElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsPassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedNativeWindowHandle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedItemType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsOffscreen)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedOrientation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedFrameworkId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsRequiredForForm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedItemStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedBoundingRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedLabeledBy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedAriaRole)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedAriaProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsDataValidForForm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedControllerFor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedDescribedBy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedFlowsTo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedProviderDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClickablePoint)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationElement2>();
            let _ = (interface.vtable().CurrentOptimizeForVisualContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedOptimizeForVisualContent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentLiveSetting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedLiveSetting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentFlowsFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedFlowsFrom)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationElement3>();
            let _ = (interface.vtable().ShowContextMenu)(interface.as_raw());
            let _ = (interface.vtable().CurrentIsPeripheral)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsPeripheral)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationElement4>();
            let _ = (interface.vtable().CurrentPositionInSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentSizeOfSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAnnotationTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentAnnotationObjects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedPositionInSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedSizeOfSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedAnnotationTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedAnnotationObjects)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationElement5>();
            let _ = (interface.vtable().CurrentLandmarkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentLocalizedLandmarkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedLandmarkType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedLocalizedLandmarkType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationElement6>();
            let _ = (interface.vtable().CurrentFullDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedFullDescription)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationElement7>();
            let _ = (interface.vtable().FindFirstWithOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindAllWithOptions)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindFirstWithOptionsBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindAllWithOptionsBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCurrentMetadataValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationElement8>();
            let _ = (interface.vtable().CurrentHeadingLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedHeadingLevel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationElement9>();
            let _ = (interface.vtable().CurrentIsDialog)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsDialog)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationElementArray>();
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetElement)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationEventHandler>();
            let _ = (interface.vtable().HandleAutomationEvent)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationEventHandlerGroup>();
            let _ = (interface.vtable().AddActiveTextPositionChangedEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddAutomationEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddChangesEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddNotificationEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPropertyChangedEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddStructureChangedEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddTextEditTextChangedEventHandler)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationExpandCollapsePattern>();
            let _ = (interface.vtable().Expand)(interface.as_raw());
            let _ = (interface.vtable().Collapse)(interface.as_raw());
            let _ = (interface.vtable().CurrentExpandCollapseState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedExpandCollapseState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationFocusChangedEventHandler>();
            let _ = (interface.vtable().HandleFocusChangedEvent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationGridItemPattern>();
            let _ = (interface.vtable().CurrentContainingGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentRowSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentColumnSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedContainingGrid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedRowSpan)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedColumnSpan)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationGridPattern>();
            let _ = (interface.vtable().GetItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CurrentRowCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentColumnCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedRowCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedColumnCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationInvokePattern>();
            let _ = (interface.vtable().Invoke)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUIAutomationItemContainerPattern>();
            let _ = (interface.vtable().FindItemByProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationLegacyIAccessiblePattern>();
            let _ = (interface.vtable().Select)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DoDefaultAction)(interface.as_raw());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentChildId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentRole)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentHelp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentKeyboardShortcut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentDefaultAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedChildId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedRole)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedHelp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedKeyboardShortcut)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedDefaultAction)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIAccessible)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationMultipleViewPattern>();
            let _ = (interface.vtable().GetViewName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCurrentView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCurrentView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentSupportedViews)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedCurrentView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedSupportedViews)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationNotCondition>();
            let _ = (interface.vtable().GetChild)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationNotificationEventHandler>();
            let _ = (interface.vtable().HandleNotificationEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationObjectModelPattern>();
            let _ = (interface.vtable().GetUnderlyingObjectModel)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationOrCondition>();
            let _ = (interface.vtable().ChildCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChildrenAsNativeArray)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChildren)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationPatternHandler>();
            let _ = (interface.vtable().CreateClientWrapper)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Dispatch)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationPatternInstance>();
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CallMethod)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationPropertyChangedEventHandler>();
            let _ = (interface.vtable().HandlePropertyChangedEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationPropertyCondition>();
            let _ = (interface.vtable().PropertyId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertyValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PropertyConditionFlags)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationProxyFactory>();
            let _ = (interface.vtable().CreateProvider)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ProxyFactoryId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationProxyFactoryEntry>();
            let _ = (interface.vtable().ProxyFactory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClassName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ImageName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AllowSubstringMatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanCheckBaseClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NeedsAdviseEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClassName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImageName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllowSubstringMatch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCanCheckBaseClass)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNeedsAdviseEvents)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWinEventsForAutomationEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWinEventsForAutomationEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationProxyFactoryMapping>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEntry)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InsertEntries)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertEntry)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveEntry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClearTable)(interface.as_raw());
            let _ = (interface.vtable().RestoreDefaultTable)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUIAutomationRangeValuePattern>();
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentMaximum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentMinimum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentLargeChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentSmallChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedMaximum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedMinimum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedLargeChange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedSmallChange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationRegistrar>();
            let _ = (interface.vtable().RegisterProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterEvent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RegisterPattern)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationScrollItemPattern>();
            let _ = (interface.vtable().ScrollIntoView)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUIAutomationScrollPattern>();
            let _ = (interface.vtable().Scroll)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetScrollPercent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CurrentHorizontalScrollPercent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentVerticalScrollPercent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentHorizontalViewSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentVerticalViewSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentHorizontallyScrollable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentVerticallyScrollable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedHorizontalScrollPercent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedVerticalScrollPercent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedHorizontalViewSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedVerticalViewSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedHorizontallyScrollable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedVerticallyScrollable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationSelectionItemPattern>();
            let _ = (interface.vtable().Select)(interface.as_raw());
            let _ = (interface.vtable().AddToSelection)(interface.as_raw());
            let _ = (interface.vtable().RemoveFromSelection)(interface.as_raw());
            let _ = (interface.vtable().CurrentIsSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentSelectionContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedSelectionContainer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationSelectionPattern>();
            let _ = (interface.vtable().GetCurrentSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCanSelectMultiple)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsSelectionRequired)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedCanSelectMultiple)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsSelectionRequired)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationSelectionPattern2>();
            let _ = (interface.vtable().CurrentFirstSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentLastSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCurrentSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentItemCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedFirstSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedLastSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedCurrentSelectedItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedItemCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationSpreadsheetItemPattern>();
            let _ = (interface.vtable().CurrentFormula)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentAnnotationObjects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentAnnotationTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedFormula)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedAnnotationObjects)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedAnnotationTypes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationSpreadsheetPattern>();
            let _ = (interface.vtable().GetItemByName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationStructureChangedEventHandler>();
            let _ = (interface.vtable().HandleStructureChangedEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationStylesPattern>();
            let _ = (interface.vtable().CurrentStyleId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentStyleName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentFillColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentFillPatternStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentShape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentFillPatternColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentExtendedProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentExtendedPropertiesAsArray)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CachedStyleId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedStyleName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedFillColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedFillPatternStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedShape)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedFillPatternColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedExtendedProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedExtendedPropertiesAsArray)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationSynchronizedInputPattern>();
            let _ = (interface.vtable().StartListening)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cancel)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUIAutomationTableItemPattern>();
            let _ = (interface.vtable().GetCurrentRowHeaderItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentColumnHeaderItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedRowHeaderItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedColumnHeaderItems)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTablePattern>();
            let _ = (interface.vtable().GetCurrentRowHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrentColumnHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentRowOrColumnMajor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedRowHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachedColumnHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedRowOrColumnMajor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTextChildPattern>();
            let _ = (interface.vtable().TextContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TextRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTextEditPattern>();
            let _ = (interface.vtable().GetActiveComposition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetConversionTarget)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTextPattern>();
            let _ = (interface.vtable().RangeFromPoint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RangeFromChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVisibleRanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DocumentRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportedTextSelection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTextEditTextChangedEventHandler>();
            let _ = (interface.vtable().HandleTextEditTextChangedEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTextPattern2>();
            let _ = (interface.vtable().RangeFromAnnotation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCaretRange)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTextRange>();
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Compare)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CompareEndpoints)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExpandToEnclosingUnit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().FindText)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributeValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBoundingRectangles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnclosingElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetText)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveEndpointByUnit)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().MoveEndpointByRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Select)(interface.as_raw());
            let _ = (interface.vtable().AddToSelection)(interface.as_raw());
            let _ = (interface.vtable().RemoveFromSelection)(interface.as_raw());
            let _ = (interface.vtable().ScrollIntoView)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetChildren)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTextRange2>();
            let _ = (interface.vtable().ShowContextMenu)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUIAutomationTextRange3>();
            let _ = (interface.vtable().GetEnclosingElementBuildCache)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetChildrenBuildCache)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAttributeValues)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTextRangeArray>();
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetElement)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTogglePattern>();
            let _ = (interface.vtable().Toggle)(interface.as_raw());
            let _ = (interface.vtable().CurrentToggleState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedToggleState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTransformPattern>();
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Resize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Rotate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCanMove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCanResize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCanRotate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedCanMove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedCanResize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedCanRotate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTransformPattern2>();
            let _ = (interface.vtable().Zoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ZoomByUnit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCanZoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedCanZoom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentZoomLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedZoomLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentZoomMinimum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedZoomMinimum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentZoomMaximum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedZoomMaximum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationTreeWalker>();
            let _ = (interface.vtable().GetParentElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFirstChildElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastChildElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSiblingElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreviousSiblingElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().NormalizeElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParentElementBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFirstChildElementBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetLastChildElementBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetNextSiblingElementBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPreviousSiblingElementBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NormalizeElementBuildCache)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Condition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationValuePattern>();
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsReadOnly)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsReadOnly)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAutomationVirtualizedItemPattern>();
            let _ = (interface.vtable().Realize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUIAutomationWindowPattern>();
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().WaitForInputIdle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetWindowVisualState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCanMaximize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCanMinimize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsModal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentIsTopmost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentWindowVisualState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentWindowInteractionState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedCanMaximize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedCanMinimize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsModal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedIsTopmost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedWindowVisualState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CachedWindowInteractionState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IValueProvider>();
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsReadOnly)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVirtualizedItemProvider>();
            let _ = (interface.vtable().Realize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IWindowProvider>();
            let _ = (interface.vtable().SetVisualState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().WaitForInputIdle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CanMaximize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CanMinimize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsModal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowVisualState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowInteractionState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTopmost)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        744,
        "every cataloged Windows.Win32.UI.Accessibility COM method and required base vtable slot was dispatched"
    );
}
