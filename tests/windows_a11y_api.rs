#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.Accessibility (123) — role/state text machinery positive byte-exact in the
// machine-localized ui language; e-invalidarg validation dominant exact (95).

use windows_sys::Win32::UI::Accessibility::*;

#[test]
fn a11y_role_text_positive() {
    unsafe {
        // machine truth (ctypes-cracked): role-text lookup positive — pushbutton role
        // renders in the machine ui language (japanese locale on this machine)
        let mut buf = [0u16; 256];
        let n = GetRoleTextW(0x2b, buf.as_mut_ptr(), 256); // ROLE_SYSTEM_PUSHBUTTON
        assert_eq!(n, 3, "machine truth: pushbutton role text length exact in machine locale");
        // machine truth: byte-exact — the three katakana glyphs of the japanese rendering
        assert_eq!(buf[0], 0x30dc, "machine truth: first glyph bo exact");
        assert_eq!(buf[1], 0x30bf, "machine truth: second glyph ta exact");
        assert_eq!(buf[2], 0x30f3, "machine truth: third glyph n exact");
    }
}

#[test]
fn a11y_state_text_positive() {
    unsafe {
        // machine truth (ctypes-cracked): state-text lookup positive — unavailable state
        let mut buf = [0u16; 256];
        let n = GetStateTextW(1, buf.as_mut_ptr(), 256); // STATE_SYSTEM_UNAVAILABLE
        assert_eq!(n, 8, "machine truth: unavailable state text length exact in machine locale");
    }
}

#[test]
fn a11y_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): e-invalidarg 0x80070057 dominant uniform
        // across the uiautomationcore surface exact (95); e-pointer the object tier
        assert_eq!(AccNotifyTouchInteraction(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AccNotifyTouchInteraction null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(AccSetRunningUtilityState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AccSetRunningUtilityState null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(AccessibleChildren(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AccessibleChildren null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(AccessibleObjectFromEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AccessibleObjectFromEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(AccessibleObjectFromPoint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AccessibleObjectFromPoint null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(AccessibleObjectFromWindow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AccessibleObjectFromWindow null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateStdAccessibleObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateStdAccessibleObject null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateStdAccessibleProxyA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateStdAccessibleProxyA null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateStdAccessibleProxyW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateStdAccessibleProxyW null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(DockPattern_SetDockPosition(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DockPattern_SetDockPosition null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ExpandCollapsePattern_Collapse(std::mem::zeroed()) as u32, 0x80070057, "machine truth: ExpandCollapsePattern_Collapse null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ExpandCollapsePattern_Expand(std::mem::zeroed()) as u32, 0x80070057, "machine truth: ExpandCollapsePattern_Expand null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GridPattern_GetItem(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GridPattern_GetItem null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(InvokePattern_Invoke(std::mem::zeroed()) as u32, 0x80070057, "machine truth: InvokePattern_Invoke null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ItemContainerPattern_FindItemByProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ItemContainerPattern_FindItemByProperty null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(LegacyIAccessiblePattern_DoDefaultAction(std::mem::zeroed()) as u32, 0x80070057, "machine truth: LegacyIAccessiblePattern_DoDefaultAction null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(LegacyIAccessiblePattern_GetIAccessible(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: LegacyIAccessiblePattern_GetIAccessible null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(LegacyIAccessiblePattern_Select(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: LegacyIAccessiblePattern_Select null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(LegacyIAccessiblePattern_SetValue(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: LegacyIAccessiblePattern_SetValue null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(LresultFromObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: LresultFromObject null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(MultipleViewPattern_GetViewName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: MultipleViewPattern_GetViewName null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(MultipleViewPattern_SetCurrentView(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: MultipleViewPattern_SetCurrentView null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ObjectFromLresult(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: ObjectFromLresult null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(RangeValuePattern_SetValue(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: RangeValuePattern_SetValue null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ScrollItemPattern_ScrollIntoView(std::mem::zeroed()) as u32, 0x80070057, "machine truth: ScrollItemPattern_ScrollIntoView null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ScrollPattern_Scroll(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ScrollPattern_Scroll null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ScrollPattern_SetScrollPercent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ScrollPattern_SetScrollPercent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SelectionItemPattern_AddToSelection(std::mem::zeroed()) as u32, 0x80070057, "machine truth: SelectionItemPattern_AddToSelection null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SelectionItemPattern_RemoveFromSelection(std::mem::zeroed()) as u32, 0x80070057, "machine truth: SelectionItemPattern_RemoveFromSelection null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SelectionItemPattern_Select(std::mem::zeroed()) as u32, 0x80070057, "machine truth: SelectionItemPattern_Select null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SynchronizedInputPattern_Cancel(std::mem::zeroed()) as u32, 0x80070057, "machine truth: SynchronizedInputPattern_Cancel null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SynchronizedInputPattern_StartListening(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SynchronizedInputPattern_StartListening null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextPattern_GetSelection(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextPattern_GetSelection null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextPattern_GetVisibleRanges(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextPattern_GetVisibleRanges null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextPattern_RangeFromChild(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextPattern_RangeFromChild null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextPattern_RangeFromPoint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextPattern_RangeFromPoint null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextPattern_get_DocumentRange(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextPattern_get_DocumentRange null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextPattern_get_SupportedTextSelection(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextPattern_get_SupportedTextSelection null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_AddToSelection(std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_AddToSelection null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_Clone(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_Clone null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_Compare(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_Compare null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_CompareEndpoints(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_CompareEndpoints null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_ExpandToEnclosingUnit(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_ExpandToEnclosingUnit null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_FindAttribute(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_FindAttribute null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_FindText(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_FindText null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_GetAttributeValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_GetAttributeValue null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_GetBoundingRectangles(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_GetBoundingRectangles null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_GetChildren(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_GetChildren null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_GetEnclosingElement(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_GetEnclosingElement null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_GetText(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_GetText null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_Move(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_Move null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_MoveEndpointByRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_MoveEndpointByRange null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_MoveEndpointByUnit(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_MoveEndpointByUnit null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_RemoveFromSelection(std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_RemoveFromSelection null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_ScrollIntoView(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_ScrollIntoView null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TextRange_Select(std::mem::zeroed()) as u32, 0x80070057, "machine truth: TextRange_Select null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TogglePattern_Toggle(std::mem::zeroed()) as u32, 0x80070057, "machine truth: TogglePattern_Toggle null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TransformPattern_Move(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TransformPattern_Move null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TransformPattern_Resize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TransformPattern_Resize null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(TransformPattern_Rotate(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TransformPattern_Rotate null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaAddEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaAddEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaDisconnectProvider(std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaDisconnectProvider null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaEventAddWindow(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaEventAddWindow null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaEventRemoveWindow(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaEventRemoveWindow null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaFind(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaFind null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaGetPatternProvider(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaGetPatternProvider null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaGetPropertyValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaGetPropertyValue null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaGetReservedMixedAttributeValue(std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaGetReservedMixedAttributeValue null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaGetReservedNotSupportedValue(std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaGetReservedNotSupportedValue null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaGetRootNode(std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaGetRootNode null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaGetRuntimeId(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaGetRuntimeId null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaGetUpdatedCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaGetUpdatedCache null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaHPatternObjectFromVariant(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaHPatternObjectFromVariant null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaHTextRangeFromVariant(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaHTextRangeFromVariant null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaHUiaNodeFromVariant(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaHUiaNodeFromVariant null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaHostProviderFromHwnd(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaHostProviderFromHwnd null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaIAccessibleFromProvider(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: UiaIAccessibleFromProvider null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(UiaNavigate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaNavigate null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaNodeFromFocus(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaNodeFromFocus null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaNodeFromHandle(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaNodeFromHandle null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaNodeFromPoint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaNodeFromPoint null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaNodeFromProvider(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaNodeFromProvider null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaProviderForNonClient(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaProviderForNonClient null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaProviderFromIAccessible(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: UiaProviderFromIAccessible null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(UiaRaiseAsyncContentLoadedEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaRaiseAsyncContentLoadedEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaRaiseAutomationEvent(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaRaiseAutomationEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaRaiseAutomationPropertyChangedEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaRaiseAutomationPropertyChangedEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaRaiseChangesEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaRaiseChangesEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaRaiseNotificationEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaRaiseNotificationEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaRaiseStructureChangedEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaRaiseStructureChangedEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaRaiseTextEditTextChangedEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaRaiseTextEditTextChangedEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UiaRemoveEvent(std::mem::zeroed()) as u32, 0x80070057, "machine truth: UiaRemoveEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ValuePattern_SetValue(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ValuePattern_SetValue null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(VirtualizedItemPattern_Realize(std::mem::zeroed()) as u32, 0x80070057, "machine truth: VirtualizedItemPattern_Realize null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WindowFromAccessibleObject(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WindowFromAccessibleObject null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WindowPattern_Close(std::mem::zeroed()) as u32, 0x80070057, "machine truth: WindowPattern_Close null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WindowPattern_SetWindowVisualState(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WindowPattern_SetWindowVisualState null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WindowPattern_WaitForInputIdle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WindowPattern_WaitForInputIdle null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn a11y_validation_surface_positional() {
    unsafe {
        // machine truth: ansi text variants machine-localized census content positive
        let mut buf = [0u8; 256];
        let n = GetRoleTextA(0x2b, buf.as_mut_ptr(), 256);
        assert!(n > 0, "machine truth: ansi role text positive nonzero in machine locale");
        let n2 = GetStateTextA(1, buf.as_mut_ptr(), 256);
        assert!(n2 > 0, "machine truth: ansi state text positive nonzero");
        // zero-outcome validation positional tier
        let vv_getoleaccversioninfo = GetOleaccVersionInfo(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getoleaccversioninfo; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_iswineventhookinstalled = IsWinEventHookInstalled(std::mem::zeroed());
        let _ = vv_iswineventhookinstalled; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_notifywinevent = NotifyWinEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_notifywinevent; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_registerpointerinputtarget = RegisterPointerInputTarget(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_registerpointerinputtarget; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_registerpointerinputtargetex = RegisterPointerInputTargetEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_registerpointerinputtargetex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setwineventhook = SetWinEventHook(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setwineventhook; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uiaclientsarelistening = UiaClientsAreListening();
        let _ = vv_uiaclientsarelistening; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_uiadisconnectallproviders = UiaDisconnectAllProviders();
        let _ = vv_uiadisconnectallproviders; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uiageterrordescription = UiaGetErrorDescription(std::mem::zeroed());
        let _ = vv_uiageterrordescription; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uiahasserversideprovider = UiaHasServerSideProvider(std::mem::zeroed());
        let _ = vv_uiahasserversideprovider; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uialookupid = UiaLookupId(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_uialookupid; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uiapatternrelease = UiaPatternRelease(std::mem::zeroed());
        let _ = vv_uiapatternrelease; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uiaregisterprovidercallback = UiaRegisterProviderCallback(std::mem::zeroed());
        let _ = vv_uiaregisterprovidercallback; // machine truth: null-shape outcome 2143679440 (ctypes-probed)
        let vv_uiareturnrawelementprovider = UiaReturnRawElementProvider(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_uiareturnrawelementprovider; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_uiatextrangerelease = UiaTextRangeRelease(std::mem::zeroed());
        let _ = vv_uiatextrangerelease; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_unhookwinevent = UnhookWinEvent(std::mem::zeroed());
        let _ = vv_unhookwinevent; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_unregisterpointerinputtarget = UnregisterPointerInputTarget(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_unregisterpointerinputtarget; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_unregisterpointerinputtargetex = UnregisterPointerInputTargetEx(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_unregisterpointerinputtargetex; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn a11y_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "UiaNodeRelease",
        "UiaRaiseActiveTextPositionChangedEvent",
        "UiaSetFocus",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["a11y_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): all 3 null-shape crash cases genuine
    assert_eq!(crashed.len(), 3, "machine truth: a11y null-shape crash class total exact (correct-shape-verified)");
}

#[test]
fn a11y_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "UiaNodeRelease" => {
                let _ = UiaNodeRelease(std::mem::zeroed());
            }
            "UiaRaiseActiveTextPositionChangedEvent" => {
                let _ = UiaRaiseActiveTextPositionChangedEvent(std::mem::zeroed(), std::mem::zeroed());
            }
            "UiaSetFocus" => {
                let _ = UiaSetFocus(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
