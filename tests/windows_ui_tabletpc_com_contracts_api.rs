#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Com::*;
use windows::Win32::UI::TabletPC::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IDynamicRenderer,
    IGestureRecognizer,
    IHandwrittenTextInsertion,
    IInkCollector,
    IDispatch,
    IInkCursor,
    IInkCursorButton,
    IInkCursorButtons,
    IInkCursors,
    IInkCustomStrokes,
    IInkDisp,
    IInkDivider,
    IInkDivisionResult,
    IInkDivisionUnit,
    IInkDivisionUnits,
    IInkDrawingAttributes,
    IInkEdit,
    IInkExtendedProperties,
    IInkExtendedProperty,
    IInkGesture,
    IInkLineInfo,
    IInkOverlay,
    IInkPicture,
    IInkRecognitionAlternate,
    IInkRecognitionAlternates,
    IInkRecognitionResult,
    IInkRecognizer,
    IInkRecognizer2,
    IInkRecognizerContext,
    IInkRecognizerContext2,
    IInkRecognizerGuide,
    IInkRecognizers,
    IInkRectangle,
    IInkRenderer,
    IInkStrokeDisp,
    IInkStrokes,
    IInkTablet,
    IInkTablet2,
    IInkTablet3,
    IInkTablets,
    IInkTransform,
    IInkWordList,
    IInkWordList2,
    IInputPanelWindowHandle,
    IMathInputControl,
    IPenInputPanel,
    IRealTimeStylus,
    IRealTimeStylus2,
    IRealTimeStylus3,
    IRealTimeStylusSynchronization,
    IStrokeBuilder,
    IStylusPlugin,
    ITextInputPanel,
    ITextInputPanelEventSink,
    ITextInputPanelRunInfo,
    ITipAutoCompleteClient,
    ITipAutoCompleteProvider
)]
#[derive(Default)]
struct TabletPcContractMock {
    invocations: AtomicUsize,
}

impl TabletPcContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(TabletPcContractMock_Impl);

impl IDynamicRenderer_Impl for TabletPcContractMock_Impl {
    fn Enabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, benabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HWND(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE_PTR> {
        self.not_implemented()
    }
    fn SetHWND(&self, hwnd: windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClipRectangle(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn SetClipRectangle(&self, prccliprect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClipRegion(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE_PTR> {
        self.not_implemented()
    }
    fn SetClipRegion(&self, hcliprgn: windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DrawingAttributes(&self) -> windows_core::Result<IInkDrawingAttributes> {
        self.not_implemented()
    }
    fn putref_DrawingAttributes(&self, pida: windows_core::Ref<'_, IInkDrawingAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataCacheEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetDataCacheEnabled(&self, fcachedata: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseCachedData(&self, strokeid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Draw(&self, hdc: windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IGestureRecognizer_Impl for TabletPcContractMock_Impl {
    fn Enabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, fenabled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxStrokeCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxStrokeCount(&self, cstrokes: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableGestures(&self, cgestures: u32, pgestures: *const i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IHandwrittenTextInsertion_Impl for TabletPcContractMock_Impl {
    fn InsertRecognitionResultsArray(&self, psaalternates: *const windows::Win32::System::Com::SAFEARRAY, locale: u32, falternatecontainsautospacinginformation: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertInkRecognitionResult(&self, piinkrecoresult: windows_core::Ref<'_, IInkRecognitionResult>, locale: u32, falternatecontainsautospacinginformation: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkCollector_Impl for TabletPcContractMock_Impl {
    fn hWnd(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn SethWnd(&self, newwindow: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, collecting: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefaultDrawingAttributes(&self) -> windows_core::Result<IInkDrawingAttributes> {
        self.not_implemented()
    }
    fn putref_DefaultDrawingAttributes(&self, newattributes: windows_core::Ref<'_, IInkDrawingAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Renderer(&self) -> windows_core::Result<IInkRenderer> {
        self.not_implemented()
    }
    fn putref_Renderer(&self, newinkrenderer: windows_core::Ref<'_, IInkRenderer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ink(&self) -> windows_core::Result<IInkDisp> {
        self.not_implemented()
    }
    fn putref_Ink(&self, newink: windows_core::Ref<'_, IInkDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoRedraw(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoRedraw(&self, autoredraw: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CollectingInk(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CollectionMode(&self) -> windows_core::Result<InkCollectionMode> {
        self.not_implemented()
    }
    fn SetCollectionMode(&self, mode: InkCollectionMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DynamicRendering(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDynamicRendering(&self, enabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DesiredPacketDescription(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDesiredPacketDescription(&self, packetguids: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MouseIcon(&self) -> windows_core::Result<windows::Win32::System::Ole::IPictureDisp> {
        self.not_implemented()
    }
    fn SetMouseIcon(&self, mouseicon: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn putref_MouseIcon(&self, mouseicon: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MousePointer(&self) -> windows_core::Result<InkMousePointer> {
        self.not_implemented()
    }
    fn SetMousePointer(&self, mousepointer: InkMousePointer) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cursors(&self) -> windows_core::Result<IInkCursors> {
        self.not_implemented()
    }
    fn MarginX(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMarginX(&self, marginx: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MarginY(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMarginY(&self, marginy: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Tablet(&self) -> windows_core::Result<IInkTablet> {
        self.not_implemented()
    }
    fn SupportHighContrastInk(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSupportHighContrastInk(&self, support: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGestureStatus(&self, gesture: InkApplicationGesture, listen: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGestureStatus(&self, gesture: InkApplicationGesture) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetWindowInputRectangle(&self, windowinputrectangle: windows_core::OutRef<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWindowInputRectangle(&self, windowinputrectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllTabletsMode(&self, usemouseforinput: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSingleTabletIntegratedMode(&self, tablet: windows_core::Ref<'_, IInkTablet>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventInterest(&self, eventid: InkCollectorEventInterest) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEventInterest(&self, eventid: InkCollectorEventInterest, listen: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkCursor_Impl for TabletPcContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Inverted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DrawingAttributes(&self) -> windows_core::Result<IInkDrawingAttributes> {
        self.not_implemented()
    }
    fn putref_DrawingAttributes(&self, attributes: windows_core::Ref<'_, IInkDrawingAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Tablet(&self) -> windows_core::Result<IInkTablet> {
        self.not_implemented()
    }
    fn Buttons(&self) -> windows_core::Result<IInkCursorButtons> {
        self.not_implemented()
    }
}

impl IInkCursorButton_Impl for TabletPcContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn State(&self) -> windows_core::Result<InkCursorButtonState> {
        self.not_implemented()
    }
}

impl IInkCursorButtons_Impl for TabletPcContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, identifier: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IInkCursorButton> {
        self.not_implemented()
    }
}

impl IInkCursors_Impl for TabletPcContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<IInkCursor> {
        self.not_implemented()
    }
}

impl IInkCustomStrokes_Impl for TabletPcContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, identifier: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn Add(&self, name: &windows_core::BSTR, strokes: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, identifier: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkDisp_Impl for TabletPcContractMock_Impl {
    fn Strokes(&self) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn ExtendedProperties(&self) -> windows_core::Result<IInkExtendedProperties> {
        self.not_implemented()
    }
    fn Dirty(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDirty(&self, dirty: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CustomStrokes(&self) -> windows_core::Result<IInkCustomStrokes> {
        self.not_implemented()
    }
    fn GetBoundingBox(&self, boundingboxmode: InkBoundingBoxMode) -> windows_core::Result<IInkRectangle> {
        self.not_implemented()
    }
    fn DeleteStrokes(&self, strokes: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteStroke(&self, stroke: windows_core::Ref<'_, IInkStrokeDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExtractStrokes(&self, strokes: windows_core::Ref<'_, IInkStrokes>, extractflags: InkExtractFlags) -> windows_core::Result<IInkDisp> {
        self.not_implemented()
    }
    fn ExtractWithRectangle(&self, rectangle: windows_core::Ref<'_, IInkRectangle>, extractflags: InkExtractFlags) -> windows_core::Result<IInkDisp> {
        self.not_implemented()
    }
    fn Clip(&self, rectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IInkDisp> {
        self.not_implemented()
    }
    fn HitTestCircle(&self, x: i32, y: i32, radius: f32) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn HitTestWithRectangle(&self, selectionrectangle: windows_core::Ref<'_, IInkRectangle>, intersectpercent: f32) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn HitTestWithLasso(&self, points: &windows::Win32::System::Variant::VARIANT, intersectpercent: f32, lassopoints: *mut windows::Win32::System::Variant::VARIANT, strokes: windows_core::OutRef<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NearestPoint(&self, x: i32, y: i32, pointonstroke: *mut f32, distancefrompacket: *mut f32, stroke: windows_core::OutRef<'_, IInkStrokeDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStrokes(&self, strokeids: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn AddStrokesAtRectangle(&self, sourcestrokes: windows_core::Ref<'_, IInkStrokes>, targetrectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self, persistenceformat: InkPersistenceFormat, compressionmode: InkPersistenceCompressionMode) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Load(&self, data: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStroke(&self, packetdata: &windows::Win32::System::Variant::VARIANT, packetdescription: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IInkStrokeDisp> {
        self.not_implemented()
    }
    fn ClipboardCopyWithRectangle(&self, rectangle: windows_core::Ref<'_, IInkRectangle>, clipboardformats: InkClipboardFormats, clipboardmodes: InkClipboardModes) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
    fn ClipboardCopy(&self, strokes: windows_core::Ref<'_, IInkStrokes>, clipboardformats: InkClipboardFormats, clipboardmodes: InkClipboardModes) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
    fn CanPaste(&self, dataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ClipboardPaste(&self, x: i32, y: i32, dataobject: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
}

impl IInkDivider_Impl for TabletPcContractMock_Impl {
    fn Strokes(&self) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn putref_Strokes(&self, strokes: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecognizerContext(&self) -> windows_core::Result<IInkRecognizerContext> {
        self.not_implemented()
    }
    fn putref_RecognizerContext(&self, recognizercontext: windows_core::Ref<'_, IInkRecognizerContext>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LineHeight(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLineHeight(&self, lineheight: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Divide(&self) -> windows_core::Result<IInkDivisionResult> {
        self.not_implemented()
    }
}

impl IInkDivisionResult_Impl for TabletPcContractMock_Impl {
    fn Strokes(&self) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn ResultByType(&self, divisiontype: InkDivisionType) -> windows_core::Result<IInkDivisionUnits> {
        self.not_implemented()
    }
}

impl IInkDivisionUnit_Impl for TabletPcContractMock_Impl {
    fn Strokes(&self) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn DivisionType(&self) -> windows_core::Result<InkDivisionType> {
        self.not_implemented()
    }
    fn RecognizedString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RotationTransform(&self) -> windows_core::Result<IInkTransform> {
        self.not_implemented()
    }
}

impl IInkDivisionUnits_Impl for TabletPcContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<IInkDivisionUnit> {
        self.not_implemented()
    }
}

impl IInkDrawingAttributes_Impl for TabletPcContractMock_Impl {
    fn Color(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetColor(&self, newcolor: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetWidth(&self, newwidth: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Height(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetHeight(&self, newheight: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FitToCurve(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetFitToCurve(&self, flag: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IgnorePressure(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIgnorePressure(&self, flag: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AntiAliased(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAntiAliased(&self, flag: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Transparency(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTransparency(&self, newtransparency: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RasterOperation(&self) -> windows_core::Result<InkRasterOperation> {
        self.not_implemented()
    }
    fn SetRasterOperation(&self, newrasteroperation: InkRasterOperation) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PenTip(&self) -> windows_core::Result<InkPenTip> {
        self.not_implemented()
    }
    fn SetPenTip(&self, newpentip: InkPenTip) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExtendedProperties(&self) -> windows_core::Result<IInkExtendedProperties> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IInkDrawingAttributes> {
        self.not_implemented()
    }
}

impl IInkEdit_Impl for TabletPcContractMock_Impl {
    fn Status(&self) -> windows_core::Result<InkEditStatus> {
        self.not_implemented()
    }
    fn UseMouseForInput(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetUseMouseForInput(&self, newval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InkMode(&self) -> windows_core::Result<InkMode> {
        self.not_implemented()
    }
    fn SetInkMode(&self, newval: InkMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InkInsertMode(&self) -> windows_core::Result<InkInsertMode> {
        self.not_implemented()
    }
    fn SetInkInsertMode(&self, newval: InkInsertMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DrawingAttributes(&self) -> windows_core::Result<IInkDrawingAttributes> {
        self.not_implemented()
    }
    fn putref_DrawingAttributes(&self, newval: windows_core::Ref<'_, IInkDrawingAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecognitionTimeout(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRecognitionTimeout(&self, newval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recognizer(&self) -> windows_core::Result<IInkRecognizer> {
        self.not_implemented()
    }
    fn putref_Recognizer(&self, newval: windows_core::Ref<'_, IInkRecognizer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Factoid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFactoid(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelInks(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSelInks(&self, selink: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelInksDisplayMode(&self) -> windows_core::Result<InkDisplayMode> {
        self.not_implemented()
    }
    fn SetSelInksDisplayMode(&self, inkdisplaymode: InkDisplayMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recognize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGestureStatus(&self, gesture: InkApplicationGesture) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetGestureStatus(&self, gesture: InkApplicationGesture, listen: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBackColor(&self, clr: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Appearance(&self) -> windows_core::Result<AppearanceConstants> {
        self.not_implemented()
    }
    fn SetAppearance(&self, pappearance: AppearanceConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BorderStyle(&self) -> windows_core::Result<BorderStyleConstants> {
        self.not_implemented()
    }
    fn SetBorderStyle(&self, pborderstyle: BorderStyleConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hwnd(&self) -> windows_core::Result<windows::Win32::System::Ole::OLE_HANDLE> {
        self.not_implemented()
    }
    fn Font(&self) -> windows_core::Result<windows::Win32::System::Ole::IFontDisp> {
        self.not_implemented()
    }
    fn putref_Font(&self, ppfont: windows_core::Ref<'_, windows::Win32::System::Ole::IFontDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Text(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetText(&self, pbstrtext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MouseIcon(&self) -> windows_core::Result<windows::Win32::System::Ole::IPictureDisp> {
        self.not_implemented()
    }
    fn SetMouseIcon(&self, mouseicon: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn putref_MouseIcon(&self, mouseicon: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MousePointer(&self) -> windows_core::Result<InkMousePointer> {
        self.not_implemented()
    }
    fn SetMousePointer(&self, mousepointer: InkMousePointer) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Locked(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetLocked(&self, newval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, newval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxLength(&self, lmaxlength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MultiLine(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMultiLine(&self, newval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScrollBars(&self) -> windows_core::Result<ScrollBarsConstants> {
        self.not_implemented()
    }
    fn SetScrollBars(&self, newval: ScrollBarsConstants) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisableNoScroll(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDisableNoScroll(&self, newval: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelAlignment(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSelAlignment(&self, pvarselalignment: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelBold(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSelBold(&self, pvarselbold: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelItalic(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSelItalic(&self, pvarselitalic: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelUnderline(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSelUnderline(&self, pvarselunderline: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelColor(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSelColor(&self, pvarselcolor: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelFontName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSelFontName(&self, pvarselfontname: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelFontSize(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSelFontSize(&self, pvarselfontsize: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelCharOffset(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSelCharOffset(&self, pvarselcharoffset: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TextRTF(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTextRTF(&self, pbstrtextrtf: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelStart(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSelStart(&self, plselstart: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSelLength(&self, plsellength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSelText(&self, pbstrseltext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SelRTF(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSelRTF(&self, pbstrselrtf: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkExtendedProperties_Impl for TabletPcContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Item(&self, identifier: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IInkExtendedProperty> {
        self.not_implemented()
    }
    fn Add(&self, guid: &windows_core::BSTR, data: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IInkExtendedProperty> {
        self.not_implemented()
    }
    fn Remove(&self, identifier: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DoesPropertyExist(&self, guid: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IInkExtendedProperty_Impl for TabletPcContractMock_Impl {
    fn Guid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Data(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetData(&self, data: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkGesture_Impl for TabletPcContractMock_Impl {
    fn Confidence(&self) -> windows_core::Result<InkRecognitionConfidence> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<InkApplicationGesture> {
        self.not_implemented()
    }
    fn GetHotPoint(&self, x: *mut i32, y: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkLineInfo_Impl for TabletPcContractMock_Impl {
    fn SetFormat(&self, pim: *const INKMETRIC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFormat(&self, pim: *const INKMETRIC) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInkExtent(&self, pim: *const INKMETRIC, pnwidth: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCandidate(&self, ncandidatenum: u32, pwcrecogword: &windows_core::PCWSTR, pcwcrecogword: *const u32, dwflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCandidate(&self, ncandidatenum: u32, strrecogword: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recognize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkOverlay_Impl for TabletPcContractMock_Impl {
    fn hWnd(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn SethWnd(&self, newwindow: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, collecting: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefaultDrawingAttributes(&self) -> windows_core::Result<IInkDrawingAttributes> {
        self.not_implemented()
    }
    fn putref_DefaultDrawingAttributes(&self, newattributes: windows_core::Ref<'_, IInkDrawingAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Renderer(&self) -> windows_core::Result<IInkRenderer> {
        self.not_implemented()
    }
    fn putref_Renderer(&self, newinkrenderer: windows_core::Ref<'_, IInkRenderer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ink(&self) -> windows_core::Result<IInkDisp> {
        self.not_implemented()
    }
    fn putref_Ink(&self, newink: windows_core::Ref<'_, IInkDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoRedraw(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoRedraw(&self, autoredraw: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CollectingInk(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CollectionMode(&self) -> windows_core::Result<InkCollectionMode> {
        self.not_implemented()
    }
    fn SetCollectionMode(&self, mode: InkCollectionMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DynamicRendering(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDynamicRendering(&self, enabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DesiredPacketDescription(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDesiredPacketDescription(&self, packetguids: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MouseIcon(&self) -> windows_core::Result<windows::Win32::System::Ole::IPictureDisp> {
        self.not_implemented()
    }
    fn SetMouseIcon(&self, mouseicon: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn putref_MouseIcon(&self, mouseicon: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MousePointer(&self) -> windows_core::Result<InkMousePointer> {
        self.not_implemented()
    }
    fn SetMousePointer(&self, mousepointer: InkMousePointer) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EditingMode(&self) -> windows_core::Result<InkOverlayEditingMode> {
        self.not_implemented()
    }
    fn SetEditingMode(&self, editingmode: InkOverlayEditingMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Selection(&self) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn SetSelection(&self, selection: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EraserMode(&self) -> windows_core::Result<InkOverlayEraserMode> {
        self.not_implemented()
    }
    fn SetEraserMode(&self, erasermode: InkOverlayEraserMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EraserWidth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEraserWidth(&self, neweraserwidth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachMode(&self) -> windows_core::Result<InkOverlayAttachMode> {
        self.not_implemented()
    }
    fn SetAttachMode(&self, attachmode: InkOverlayAttachMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cursors(&self) -> windows_core::Result<IInkCursors> {
        self.not_implemented()
    }
    fn MarginX(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMarginX(&self, marginx: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MarginY(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMarginY(&self, marginy: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Tablet(&self) -> windows_core::Result<IInkTablet> {
        self.not_implemented()
    }
    fn SupportHighContrastInk(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSupportHighContrastInk(&self, support: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SupportHighContrastSelectionUI(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSupportHighContrastSelectionUI(&self, support: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HitTestSelection(&self, x: i32, y: i32) -> windows_core::Result<SelectionHitResult> {
        self.not_implemented()
    }
    fn Draw(&self, rect: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGestureStatus(&self, gesture: InkApplicationGesture, listen: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGestureStatus(&self, gesture: InkApplicationGesture) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetWindowInputRectangle(&self, windowinputrectangle: windows_core::OutRef<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWindowInputRectangle(&self, windowinputrectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllTabletsMode(&self, usemouseforinput: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSingleTabletIntegratedMode(&self, tablet: windows_core::Ref<'_, IInkTablet>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventInterest(&self, eventid: InkCollectorEventInterest) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEventInterest(&self, eventid: InkCollectorEventInterest, listen: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkPicture_Impl for TabletPcContractMock_Impl {
    fn hWnd(&self) -> windows_core::Result<isize> {
        self.not_implemented()
    }
    fn DefaultDrawingAttributes(&self) -> windows_core::Result<IInkDrawingAttributes> {
        self.not_implemented()
    }
    fn putref_DefaultDrawingAttributes(&self, newattributes: windows_core::Ref<'_, IInkDrawingAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Renderer(&self) -> windows_core::Result<IInkRenderer> {
        self.not_implemented()
    }
    fn putref_Renderer(&self, newinkrenderer: windows_core::Ref<'_, IInkRenderer>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ink(&self) -> windows_core::Result<IInkDisp> {
        self.not_implemented()
    }
    fn putref_Ink(&self, newink: windows_core::Ref<'_, IInkDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoRedraw(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoRedraw(&self, autoredraw: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CollectingInk(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CollectionMode(&self) -> windows_core::Result<InkCollectionMode> {
        self.not_implemented()
    }
    fn SetCollectionMode(&self, mode: InkCollectionMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DynamicRendering(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDynamicRendering(&self, enabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DesiredPacketDescription(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDesiredPacketDescription(&self, packetguids: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MouseIcon(&self) -> windows_core::Result<windows::Win32::System::Ole::IPictureDisp> {
        self.not_implemented()
    }
    fn SetMouseIcon(&self, mouseicon: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn putref_MouseIcon(&self, mouseicon: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MousePointer(&self) -> windows_core::Result<InkMousePointer> {
        self.not_implemented()
    }
    fn SetMousePointer(&self, mousepointer: InkMousePointer) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EditingMode(&self) -> windows_core::Result<InkOverlayEditingMode> {
        self.not_implemented()
    }
    fn SetEditingMode(&self, editingmode: InkOverlayEditingMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Selection(&self) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn SetSelection(&self, selection: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EraserMode(&self) -> windows_core::Result<InkOverlayEraserMode> {
        self.not_implemented()
    }
    fn SetEraserMode(&self, erasermode: InkOverlayEraserMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EraserWidth(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEraserWidth(&self, neweraserwidth: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn putref_Picture(&self, ppicture: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPicture(&self, ppicture: windows_core::Ref<'_, windows::Win32::System::Ole::IPictureDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Picture(&self) -> windows_core::Result<windows::Win32::System::Ole::IPictureDisp> {
        self.not_implemented()
    }
    fn SetSizeMode(&self, smnewsizemode: InkPictureSizeMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SizeMode(&self) -> windows_core::Result<InkPictureSizeMode> {
        self.not_implemented()
    }
    fn SetBackColor(&self, newcolor: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackColor(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Cursors(&self) -> windows_core::Result<IInkCursors> {
        self.not_implemented()
    }
    fn MarginX(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMarginX(&self, marginx: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MarginY(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMarginY(&self, marginy: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Tablet(&self) -> windows_core::Result<IInkTablet> {
        self.not_implemented()
    }
    fn SupportHighContrastInk(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSupportHighContrastInk(&self, support: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SupportHighContrastSelectionUI(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSupportHighContrastSelectionUI(&self, support: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HitTestSelection(&self, x: i32, y: i32) -> windows_core::Result<SelectionHitResult> {
        self.not_implemented()
    }
    fn SetGestureStatus(&self, gesture: InkApplicationGesture, listen: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGestureStatus(&self, gesture: InkApplicationGesture) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetWindowInputRectangle(&self, windowinputrectangle: windows_core::OutRef<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWindowInputRectangle(&self, windowinputrectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllTabletsMode(&self, usemouseforinput: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSingleTabletIntegratedMode(&self, tablet: windows_core::Ref<'_, IInkTablet>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEventInterest(&self, eventid: InkCollectorEventInterest) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEventInterest(&self, eventid: InkCollectorEventInterest, listen: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InkEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetInkEnabled(&self, collecting: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, vbool: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkRecognitionAlternate_Impl for TabletPcContractMock_Impl {
    fn String(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Confidence(&self) -> windows_core::Result<InkRecognitionConfidence> {
        self.not_implemented()
    }
    fn Baseline(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Midline(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Ascender(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Descender(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn LineNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Strokes(&self) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn LineAlternates(&self) -> windows_core::Result<IInkRecognitionAlternates> {
        self.not_implemented()
    }
    fn ConfidenceAlternates(&self) -> windows_core::Result<IInkRecognitionAlternates> {
        self.not_implemented()
    }
    fn GetStrokesFromStrokeRanges(&self, strokes: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn GetStrokesFromTextRange(&self, selectionstart: *mut i32, selectionlength: *mut i32, getstrokesfromtextrange: windows_core::OutRef<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTextRangeFromStrokes(&self, strokes: windows_core::Ref<'_, IInkStrokes>, selectionstart: *mut i32, selectionlength: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AlternatesWithConstantPropertyValues(&self, propertytype: &windows_core::BSTR) -> windows_core::Result<IInkRecognitionAlternates> {
        self.not_implemented()
    }
    fn GetPropertyValue(&self, propertytype: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IInkRecognitionAlternates_Impl for TabletPcContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Strokes(&self) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<IInkRecognitionAlternate> {
        self.not_implemented()
    }
}

impl IInkRecognitionResult_Impl for TabletPcContractMock_Impl {
    fn TopString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TopAlternate(&self) -> windows_core::Result<IInkRecognitionAlternate> {
        self.not_implemented()
    }
    fn TopConfidence(&self) -> windows_core::Result<InkRecognitionConfidence> {
        self.not_implemented()
    }
    fn Strokes(&self) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn AlternatesFromSelection(&self, selectionstart: i32, selectionlength: i32, maximumalternates: i32) -> windows_core::Result<IInkRecognitionAlternates> {
        self.not_implemented()
    }
    fn ModifyTopAlternate(&self, alternate: windows_core::Ref<'_, IInkRecognitionAlternate>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetResultOnStrokes(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkRecognizer_Impl for TabletPcContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Vendor(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Capabilities(&self) -> windows_core::Result<InkRecognizerCapabilities> {
        self.not_implemented()
    }
    fn Languages(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SupportedProperties(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PreferredPacketDescription(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CreateRecognizerContext(&self) -> windows_core::Result<IInkRecognizerContext> {
        self.not_implemented()
    }
}

impl IInkRecognizer2_Impl for TabletPcContractMock_Impl {
    fn Id(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UnicodeRanges(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IInkRecognizerContext_Impl for TabletPcContractMock_Impl {
    fn Strokes(&self) -> windows_core::Result<IInkStrokes> {
        self.not_implemented()
    }
    fn putref_Strokes(&self, strokes: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CharacterAutoCompletionMode(&self) -> windows_core::Result<InkRecognizerCharacterAutoCompletionMode> {
        self.not_implemented()
    }
    fn SetCharacterAutoCompletionMode(&self, mode: InkRecognizerCharacterAutoCompletionMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Factoid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFactoid(&self, factoid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Guide(&self) -> windows_core::Result<IInkRecognizerGuide> {
        self.not_implemented()
    }
    fn putref_Guide(&self, recognizerguide: windows_core::Ref<'_, IInkRecognizerGuide>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrefixText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPrefixText(&self, prefix: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuffixText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSuffixText(&self, suffix: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RecognitionFlags(&self) -> windows_core::Result<InkRecognitionModes> {
        self.not_implemented()
    }
    fn SetRecognitionFlags(&self, modes: InkRecognitionModes) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WordList(&self) -> windows_core::Result<IInkWordList> {
        self.not_implemented()
    }
    fn putref_WordList(&self, wordlist: windows_core::Ref<'_, IInkWordList>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Recognizer(&self) -> windows_core::Result<IInkRecognizer> {
        self.not_implemented()
    }
    fn Recognize(&self, recognitionstatus: *mut InkRecognitionStatus, recognitionresult: windows_core::OutRef<'_, IInkRecognitionResult>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StopBackgroundRecognition(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndInkInput(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackgroundRecognize(&self, customdata: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackgroundRecognizeWithAlternates(&self, customdata: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IInkRecognizerContext> {
        self.not_implemented()
    }
    fn IsStringSupported(&self, string: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IInkRecognizerContext2_Impl for TabletPcContractMock_Impl {
    fn EnabledUnicodeRanges(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetEnabledUnicodeRanges(&self, unicoderanges: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkRecognizerGuide_Impl for TabletPcContractMock_Impl {
    fn WritingBox(&self) -> windows_core::Result<IInkRectangle> {
        self.not_implemented()
    }
    fn SetWritingBox(&self, rectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DrawnBox(&self) -> windows_core::Result<IInkRectangle> {
        self.not_implemented()
    }
    fn SetDrawnBox(&self, rectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rows(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRows(&self, units: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Columns(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetColumns(&self, units: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Midline(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMidline(&self, units: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GuideData(&self, precoguide: *mut InkRecoGuide) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGuideData(&self, recoguide: &InkRecoGuide) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkRecognizers_Impl for TabletPcContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetDefaultRecognizer(&self, lcid: i32) -> windows_core::Result<IInkRecognizer> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<IInkRecognizer> {
        self.not_implemented()
    }
}

impl IInkRectangle_Impl for TabletPcContractMock_Impl {
    fn Top(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTop(&self, units: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Left(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLeft(&self, units: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Bottom(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBottom(&self, units: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Right(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRight(&self, units: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Data(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn SetData(&self, rect: &windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRectangle(&self, top: *mut i32, left: *mut i32, bottom: *mut i32, right: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRectangle(&self, top: i32, left: i32, bottom: i32, right: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkRenderer_Impl for TabletPcContractMock_Impl {
    fn GetViewTransform(&self, viewtransform: windows_core::Ref<'_, IInkTransform>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetViewTransform(&self, viewtransform: windows_core::Ref<'_, IInkTransform>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObjectTransform(&self, objecttransform: windows_core::Ref<'_, IInkTransform>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetObjectTransform(&self, objecttransform: windows_core::Ref<'_, IInkTransform>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Draw(&self, hdc: isize, strokes: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DrawStroke(&self, hdc: isize, stroke: windows_core::Ref<'_, IInkStrokeDisp>, drawingattributes: windows_core::Ref<'_, IInkDrawingAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PixelToInkSpace(&self, hdc: isize, x: *mut i32, y: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InkSpaceToPixel(&self, hdcdisplay: isize, x: *mut i32, y: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PixelToInkSpaceFromPoints(&self, hdc: isize, points: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InkSpaceToPixelFromPoints(&self, hdc: isize, points: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Measure(&self, strokes: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<IInkRectangle> {
        self.not_implemented()
    }
    fn MeasureStroke(&self, stroke: windows_core::Ref<'_, IInkStrokeDisp>, drawingattributes: windows_core::Ref<'_, IInkDrawingAttributes>) -> windows_core::Result<IInkRectangle> {
        self.not_implemented()
    }
    fn Move(&self, horizontalcomponent: f32, verticalcomponent: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rotate(&self, degrees: f32, x: f32, y: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScaleTransform(&self, horizontalmultiplier: f32, verticalmultiplier: f32, applyonpenwidth: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkStrokeDisp_Impl for TabletPcContractMock_Impl {
    fn ID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn BezierPoints(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn DrawingAttributes(&self) -> windows_core::Result<IInkDrawingAttributes> {
        self.not_implemented()
    }
    fn putref_DrawingAttributes(&self, drawattrs: windows_core::Ref<'_, IInkDrawingAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ink(&self) -> windows_core::Result<IInkDisp> {
        self.not_implemented()
    }
    fn ExtendedProperties(&self) -> windows_core::Result<IInkExtendedProperties> {
        self.not_implemented()
    }
    fn PolylineCusps(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn BezierCusps(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SelfIntersections(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PacketCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PacketSize(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PacketDescription(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Deleted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetBoundingBox(&self, boundingboxmode: InkBoundingBoxMode) -> windows_core::Result<IInkRectangle> {
        self.not_implemented()
    }
    fn FindIntersections(&self, strokes: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetRectangleIntersections(&self, rectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Clip(&self, rectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HitTestCircle(&self, x: i32, y: i32, radius: f32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn NearestPoint(&self, x: i32, y: i32, distance: *mut f32, point: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Split(&self, splitat: f32) -> windows_core::Result<IInkStrokeDisp> {
        self.not_implemented()
    }
    fn GetPacketDescriptionPropertyMetrics(&self, propertyname: &windows_core::BSTR, minimum: *mut i32, maximum: *mut i32, units: *mut TabletPropertyMetricUnit, resolution: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPoints(&self, index: i32, count: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPoints(&self, points: &windows::Win32::System::Variant::VARIANT, index: i32, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetPacketData(&self, index: i32, count: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetPacketValuesByProperty(&self, propertyname: &windows_core::BSTR, index: i32, count: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPacketValuesByProperty(&self, bstrpropertyname: &windows_core::BSTR, packetvalues: &windows::Win32::System::Variant::VARIANT, index: i32, count: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetFlattenedBezierPoints(&self, fittingerror: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Transform(&self, transform: windows_core::Ref<'_, IInkTransform>, applyonpenwidth: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScaleToRectangle(&self, rectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Move(&self, horizontalcomponent: f32, verticalcomponent: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rotate(&self, degrees: f32, x: f32, y: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shear(&self, horizontalmultiplier: f32, verticalmultiplier: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScaleTransform(&self, horizontalmultiplier: f32, verticalmultiplier: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkStrokes_Impl for TabletPcContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Ink(&self) -> windows_core::Result<IInkDisp> {
        self.not_implemented()
    }
    fn RecognitionResult(&self) -> windows_core::Result<IInkRecognitionResult> {
        self.not_implemented()
    }
    fn ToString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<IInkStrokeDisp> {
        self.not_implemented()
    }
    fn Add(&self, inkstroke: windows_core::Ref<'_, IInkStrokeDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStrokes(&self, inkstrokes: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, inkstroke: windows_core::Ref<'_, IInkStrokeDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStrokes(&self, inkstrokes: windows_core::Ref<'_, IInkStrokes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ModifyDrawingAttributes(&self, drawattrs: windows_core::Ref<'_, IInkDrawingAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBoundingBox(&self, boundingboxmode: InkBoundingBoxMode) -> windows_core::Result<IInkRectangle> {
        self.not_implemented()
    }
    fn Transform(&self, transform: windows_core::Ref<'_, IInkTransform>, applyonpenwidth: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScaleToRectangle(&self, rectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Move(&self, horizontalcomponent: f32, verticalcomponent: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rotate(&self, degrees: f32, x: f32, y: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shear(&self, horizontalmultiplier: f32, verticalmultiplier: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScaleTransform(&self, horizontalmultiplier: f32, verticalmultiplier: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clip(&self, rectangle: windows_core::Ref<'_, IInkRectangle>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveRecognitionResult(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkTablet_Impl for TabletPcContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PlugAndPlayId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn MaximumInputRectangle(&self) -> windows_core::Result<IInkRectangle> {
        self.not_implemented()
    }
    fn HardwareCapabilities(&self) -> windows_core::Result<TabletHardwareCapabilities> {
        self.not_implemented()
    }
    fn IsPacketPropertySupported(&self, packetpropertyname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetPropertyMetrics(&self, propertyname: &windows_core::BSTR, minimum: *mut i32, maximum: *mut i32, units: *mut TabletPropertyMetricUnit, resolution: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkTablet2_Impl for TabletPcContractMock_Impl {
    fn DeviceKind(&self) -> windows_core::Result<TabletDeviceKind> {
        self.not_implemented()
    }
}

impl IInkTablet3_Impl for TabletPcContractMock_Impl {
    fn IsMultiTouch(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MaximumCursors(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IInkTablets_Impl for TabletPcContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn DefaultTablet(&self) -> windows_core::Result<IInkTablet> {
        self.not_implemented()
    }
    fn Item(&self, index: i32) -> windows_core::Result<IInkTablet> {
        self.not_implemented()
    }
    fn IsPacketPropertySupported(&self, packetpropertyname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IInkTransform_Impl for TabletPcContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Translate(&self, horizontalcomponent: f32, verticalcomponent: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Rotate(&self, degrees: f32, x: f32, y: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reflect(&self, horizontally: windows::Win32::Foundation::VARIANT_BOOL, vertically: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shear(&self, horizontalcomponent: f32, verticalcomponent: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScaleTransform(&self, horizontalmultiplier: f32, verticalmultiplier: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransform(&self, em11: *mut f32, em12: *mut f32, em21: *mut f32, em22: *mut f32, edx: *mut f32, edy: *mut f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTransform(&self, em11: f32, em12: f32, em21: f32, em22: f32, edx: f32, edy: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn eM11(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SeteM11(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn eM12(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SeteM12(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn eM21(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SeteM21(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn eM22(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SeteM22(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn eDx(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SeteDx(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn eDy(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SeteDy(&self, value: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Data(&self, xform: *mut windows::Win32::Graphics::Gdi::XFORM) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetData(&self, xform: &windows::Win32::Graphics::Gdi::XFORM) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkWordList_Impl for TabletPcContractMock_Impl {
    fn AddWord(&self, newword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveWord(&self, removeword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Merge(&self, mergewordlist: windows_core::Ref<'_, IInkWordList>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInkWordList2_Impl for TabletPcContractMock_Impl {
    fn AddWords(&self, newwords: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IInputPanelWindowHandle_Impl for TabletPcContractMock_Impl {
    fn AttachedEditWindow32(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAttachedEditWindow32(&self, attachededitwindow: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachedEditWindow64(&self) -> windows_core::Result<i64> {
        self.not_implemented()
    }
    fn SetAttachedEditWindow64(&self, attachededitwindow: i64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMathInputControl_Impl for TabletPcContractMock_Impl {
    fn Show(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hide(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsVisible(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetPosition(&self, left: *mut i32, top: *mut i32, right: *mut i32, bottom: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPosition(&self, left: i32, top: i32, right: i32, bottom: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCustomPaint(&self, element: i32, paint: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCaptionText(&self, captiontext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadInk(&self, ink: windows_core::Ref<'_, IInkDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetOwnerWindow(&self, ownerwindow: isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableExtendedButtons(&self, extended: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPreviewHeight(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPreviewHeight(&self, height: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableAutoGrow(&self, autogrow: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFunctionName(&self, functionname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFunctionName(&self, functionname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHoverIcon(&self) -> windows_core::Result<windows::Win32::System::Ole::IPictureDisp> {
        self.not_implemented()
    }
}

impl IPenInputPanel_Impl for TabletPcContractMock_Impl {
    fn Busy(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Factoid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFactoid(&self, factoid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttachedEditWindow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAttachedEditWindow(&self, attachededitwindow: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentPanel(&self) -> windows_core::Result<PanelType> {
        self.not_implemented()
    }
    fn SetCurrentPanel(&self, currentpanel: PanelType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefaultPanel(&self) -> windows_core::Result<PanelType> {
        self.not_implemented()
    }
    fn SetDefaultPanel(&self, defaultpanel: PanelType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Visible(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetVisible(&self, visible: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Top(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Left(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Width(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Height(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn VerticalOffset(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetVerticalOffset(&self, verticaloffset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HorizontalOffset(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHorizontalOffset(&self, horizontaloffset: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoShow(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAutoShow(&self, autoshow: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveTo(&self, left: i32, top: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitPendingInput(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Refresh(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableTsf(&self, enable: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRealTimeStylus_Impl for TabletPcContractMock_Impl {
    fn Enabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnabled(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HWND(&self) -> windows_core::Result<windows::Win32::Foundation::HANDLE_PTR> {
        self.not_implemented()
    }
    fn SetHWND(&self, hwnd: windows::Win32::Foundation::HANDLE_PTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WindowInputRectangle(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn SetWindowInputRectangle(&self, prcwndinputrect: *const windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStylusSyncPlugin(&self, iindex: u32, piplugin: windows_core::Ref<'_, IStylusSyncPlugin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStylusSyncPlugin(&self, iindex: u32, ppiplugin: windows_core::OutRef<'_, IStylusSyncPlugin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllStylusSyncPlugins(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStylusSyncPlugin(&self, iindex: u32) -> windows_core::Result<IStylusSyncPlugin> {
        self.not_implemented()
    }
    fn GetStylusSyncPluginCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn AddStylusAsyncPlugin(&self, iindex: u32, piplugin: windows_core::Ref<'_, IStylusAsyncPlugin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveStylusAsyncPlugin(&self, iindex: u32, ppiplugin: windows_core::OutRef<'_, IStylusAsyncPlugin>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAllStylusAsyncPlugins(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStylusAsyncPlugin(&self, iindex: u32) -> windows_core::Result<IStylusAsyncPlugin> {
        self.not_implemented()
    }
    fn GetStylusAsyncPluginCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ChildRealTimeStylusPlugin(&self) -> windows_core::Result<IRealTimeStylus> {
        self.not_implemented()
    }
    fn putref_ChildRealTimeStylusPlugin(&self, pirts: windows_core::Ref<'_, IRealTimeStylus>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddCustomStylusDataToQueue(&self, sq: StylusQueue, pguidid: *const windows_core::GUID, cbdata: u32, pbdata: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearStylusQueues(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAllTabletsMode(&self, fusemouseforinput: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSingleTabletMode(&self, pitablet: windows_core::Ref<'_, IInkTablet>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTablet(&self) -> windows_core::Result<IInkTablet> {
        self.not_implemented()
    }
    fn GetTabletContextIdFromTablet(&self, pitablet: windows_core::Ref<'_, IInkTablet>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetTabletFromTabletContextId(&self, tcid: u32) -> windows_core::Result<IInkTablet> {
        self.not_implemented()
    }
    fn GetAllTabletContextIds(&self, pctcidcount: *mut u32, pptcids: *mut *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStyluses(&self) -> windows_core::Result<IInkCursors> {
        self.not_implemented()
    }
    fn GetStylusForId(&self, sid: u32) -> windows_core::Result<IInkCursor> {
        self.not_implemented()
    }
    fn SetDesiredPacketDescription(&self, cproperties: u32, ppropertyguids: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDesiredPacketDescription(&self, pcproperties: *mut u32, pppropertyguids: *mut *mut windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPacketDescriptionData(&self, tcid: u32, pfinktodevicescalex: *mut f32, pfinktodevicescaley: *mut f32, pcpacketproperties: *mut u32, pppacketproperties: *mut *mut PACKET_PROPERTY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRealTimeStylus2_Impl for TabletPcContractMock_Impl {
    fn FlicksEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetFlicksEnabled(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRealTimeStylus3_Impl for TabletPcContractMock_Impl {
    fn MultiTouchEnabled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetMultiTouchEnabled(&self, fenable: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IRealTimeStylusSynchronization_Impl for TabletPcContractMock_Impl {
    fn AcquireLock(&self, lock: RealTimeStylusLockType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReleaseLock(&self, lock: RealTimeStylusLockType) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStrokeBuilder_Impl for TabletPcContractMock_Impl {
    fn CreateStroke(&self, cpktbufflength: u32, ppackets: *const i32, cpacketproperties: u32, ppacketproperties: *const PACKET_PROPERTY, finktodevicescalex: f32, finktodevicescaley: f32, ppiinkstroke: windows_core::OutRef<'_, IInkStrokeDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BeginStroke(&self, tcid: u32, sid: u32, ppacket: *const i32, cpacketproperties: u32, ppacketproperties: *const PACKET_PROPERTY, finktodevicescalex: f32, finktodevicescaley: f32, ppiinkstroke: windows_core::OutRef<'_, IInkStrokeDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppendPackets(&self, tcid: u32, sid: u32, cpktbufflength: u32, ppackets: *const i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EndStroke(&self, tcid: u32, sid: u32, ppiinkstroke: windows_core::OutRef<'_, IInkStrokeDisp>, pdirtyrect: *mut windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ink(&self) -> windows_core::Result<IInkDisp> {
        self.not_implemented()
    }
    fn putref_Ink(&self, piinkobj: windows_core::Ref<'_, IInkDisp>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IStylusPlugin_Impl for TabletPcContractMock_Impl {
    fn RealTimeStylusEnabled(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, ctcidcount: u32, ptcids: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RealTimeStylusDisabled(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, ctcidcount: u32, ptcids: *const u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StylusInRange(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, tcid: u32, sid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StylusOutOfRange(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, tcid: u32, sid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StylusDown(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, pstylusinfo: *const StylusInfo, cpropcountperpkt: u32, ppacket: *const i32, ppinoutpkt: *mut *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StylusUp(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, pstylusinfo: *const StylusInfo, cpropcountperpkt: u32, ppacket: *const i32, ppinoutpkt: *mut *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StylusButtonDown(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, sid: u32, pguidstylusbutton: *const windows_core::GUID, pstyluspos: *mut windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StylusButtonUp(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, sid: u32, pguidstylusbutton: *const windows_core::GUID, pstyluspos: *mut windows::Win32::Foundation::POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InAirPackets(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, pstylusinfo: *const StylusInfo, cpktcount: u32, cpktbufflength: u32, ppackets: *const i32, pcinoutpkts: *mut u32, ppinoutpkts: *mut *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Packets(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, pstylusinfo: *const StylusInfo, cpktcount: u32, cpktbufflength: u32, ppackets: *const i32, pcinoutpkts: *mut u32, ppinoutpkts: *mut *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CustomStylusDataAdded(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, pguidid: *const windows_core::GUID, cbdata: u32, pbdata: *const u8) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SystemEvent(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, tcid: u32, sid: u32, event: u16, eventdata: &SYSTEM_EVENT_DATA) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TabletAdded(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, pitablet: windows_core::Ref<'_, IInkTablet>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TabletRemoved(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, itabletindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Error(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>, piplugin: windows_core::Ref<'_, IStylusPlugin>, datainterest: RealTimeStylusDataInterest, hrerrorcode: windows_core::HRESULT, lptrkey: *mut isize) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateMapping(&self, pirtssrc: windows_core::Ref<'_, IRealTimeStylus>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DataInterest(&self) -> windows_core::Result<RealTimeStylusDataInterest> {
        self.not_implemented()
    }
}

impl ITextInputPanel_Impl for TabletPcContractMock_Impl {
    fn AttachedEditWindow(&self) -> windows_core::Result<windows::Win32::Foundation::HWND> {
        self.not_implemented()
    }
    fn SetAttachedEditWindow(&self, attachededitwindow: windows::Win32::Foundation::HWND) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentInteractionMode(&self) -> windows_core::Result<InteractionMode> {
        self.not_implemented()
    }
    fn DefaultInPlaceState(&self) -> windows_core::Result<InPlaceState> {
        self.not_implemented()
    }
    fn SetDefaultInPlaceState(&self, state: InPlaceState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentInPlaceState(&self) -> windows_core::Result<InPlaceState> {
        self.not_implemented()
    }
    fn DefaultInputArea(&self) -> windows_core::Result<PanelInputArea> {
        self.not_implemented()
    }
    fn SetDefaultInputArea(&self, area: PanelInputArea) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CurrentInputArea(&self) -> windows_core::Result<PanelInputArea> {
        self.not_implemented()
    }
    fn CurrentCorrectionMode(&self) -> windows_core::Result<CorrectionMode> {
        self.not_implemented()
    }
    fn PreferredInPlaceDirection(&self) -> windows_core::Result<InPlaceDirection> {
        self.not_implemented()
    }
    fn SetPreferredInPlaceDirection(&self, direction: InPlaceDirection) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExpandPostInsertionCorrection(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetExpandPostInsertionCorrection(&self, expand: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InPlaceVisibleOnFocus(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetInPlaceVisibleOnFocus(&self, visible: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InPlaceBoundingRectangle(&self) -> windows_core::Result<windows::Win32::Foundation::RECT> {
        self.not_implemented()
    }
    fn PopUpCorrectionHeight(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PopDownCorrectionHeight(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CommitPendingInput(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInPlaceVisibility(&self, visible: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInPlacePosition(&self, xposition: i32, yposition: i32, position: CorrectionPosition) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInPlaceHoverTargetPosition(&self, xposition: i32, yposition: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Advise(&self, eventsink: windows_core::Ref<'_, ITextInputPanelEventSink>, eventmask: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unadvise(&self, eventsink: windows_core::Ref<'_, ITextInputPanelEventSink>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextInputPanelEventSink_Impl for TabletPcContractMock_Impl {
    fn InPlaceStateChanging(&self, oldinplacestate: InPlaceState, newinplacestate: InPlaceState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InPlaceStateChanged(&self, oldinplacestate: InPlaceState, newinplacestate: InPlaceState) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InPlaceSizeChanging(&self, oldboundingrectangle: &windows::Win32::Foundation::RECT, newboundingrectangle: &windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InPlaceSizeChanged(&self, oldboundingrectangle: &windows::Win32::Foundation::RECT, newboundingrectangle: &windows::Win32::Foundation::RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InputAreaChanging(&self, oldinputarea: PanelInputArea, newinputarea: PanelInputArea) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InputAreaChanged(&self, oldinputarea: PanelInputArea, newinputarea: PanelInputArea) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CorrectionModeChanging(&self, oldcorrectionmode: CorrectionMode, newcorrectionmode: CorrectionMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CorrectionModeChanged(&self, oldcorrectionmode: CorrectionMode, newcorrectionmode: CorrectionMode) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InPlaceVisibilityChanging(&self, oldvisible: windows_core::BOOL, newvisible: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InPlaceVisibilityChanged(&self, oldvisible: windows_core::BOOL, newvisible: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TextInserting(&self, ink: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TextInserted(&self, ink: *const windows::Win32::System::Com::SAFEARRAY) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ITextInputPanelRunInfo_Impl for TabletPcContractMock_Impl {
    fn IsTipRunning(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITipAutoCompleteClient_Impl for TabletPcContractMock_Impl {
    fn AdviseProvider(&self, hwndfield: windows::Win32::Foundation::HWND, piprovider: windows_core::Ref<'_, ITipAutoCompleteProvider>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UnadviseProvider(&self, hwndfield: windows::Win32::Foundation::HWND, piprovider: windows_core::Ref<'_, ITipAutoCompleteProvider>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UserSelection(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PreferredRects(&self, prcaclist: *const windows::Win32::Foundation::RECT, prcfield: *const windows::Win32::Foundation::RECT, prcmodifiedaclist: *mut windows::Win32::Foundation::RECT, pfshownabovetip: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestShowUI(&self, hwndlist: windows::Win32::Foundation::HWND) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ITipAutoCompleteProvider_Impl for TabletPcContractMock_Impl {
    fn UpdatePendingText(&self, bstrpendingtext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Show(&self, fshow: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn tabletpc_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(TabletPcContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IDynamicRenderer>();
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HWND)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHWND)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClipRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClipRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClipRegion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClipRegion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_DrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataCacheEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDataCacheEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseCachedData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().Draw)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IGestureRecognizer>();
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxStrokeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxStrokeCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableGestures)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IHandwrittenTextInsertion>();
            let _ = (interface.vtable().InsertRecognitionResultsArray)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InsertInkRecognitionResult)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkCollector>();
            let _ = (interface.vtable().hWnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SethWnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultDrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_DefaultDrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Renderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Renderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Ink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoRedraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoRedraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CollectingInk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CollectionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCollectionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DynamicRendering)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDynamicRendering)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DesiredPacketDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesiredPacketDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_MouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MousePointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMousePointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cursors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MarginX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMarginX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MarginY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMarginY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Tablet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportHighContrastInk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSupportHighContrastInk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGestureStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGestureStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindowInputRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWindowInputRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllTabletsMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSingleTabletIntegratedMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventInterest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventInterest)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkCursor>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Inverted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_DrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Tablet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Buttons)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkCursorButton>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().State)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkCursorButtons>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkCursors>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkCustomStrokes>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInkDisp>();
            let _ = (interface.vtable().Strokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Dirty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDirty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CustomStrokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBoundingBox)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteStrokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteStroke)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtractStrokes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ExtractWithRectangle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HitTestCircle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HitTestWithRectangle)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().HitTestWithLasso)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NearestPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateStrokes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddStrokesAtRectangle)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Save)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Load)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateStroke)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClipboardCopyWithRectangle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClipboardCopy)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CanPaste)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ClipboardPaste)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkDivider>();
            let _ = (interface.vtable().Strokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Strokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecognizerContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_RecognizerContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LineHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLineHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Divide)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkDivisionResult>();
            let _ = (interface.vtable().Strokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResultByType)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkDivisionUnit>();
            let _ = (interface.vtable().Strokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DivisionType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecognizedString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RotationTransform)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkDivisionUnits>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkDrawingAttributes>();
            let _ = (interface.vtable().Color)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FitToCurve)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFitToCurve)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IgnorePressure)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIgnorePressure)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AntiAliased)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAntiAliased)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Transparency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransparency)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RasterOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRasterOperation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PenTip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPenTip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkEdit>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseMouseForInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUseMouseForInput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InkMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInkMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InkInsertMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInkInsertMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_DrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecognitionTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRecognitionTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recognizer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Recognizer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Factoid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFactoid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelInks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelInks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelInksDisplayMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelInksDisplayMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recognize)(interface.as_raw());
            let _ = (interface.vtable().GetGestureStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGestureStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetBackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Appearance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAppearance)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BorderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBorderStyle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Hwnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Font)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Font)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_MouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MousePointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMousePointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Locked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MultiLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMultiLine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScrollBars)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScrollBars)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisableNoScroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisableNoScroll)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelAlignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelBold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelBold)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelItalic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelItalic)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelUnderline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelUnderline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelFontName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelFontName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelFontSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelFontSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelCharOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelCharOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TextRTF)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTextRTF)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelStart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelRTF)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelRTF)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInkExtendedProperties>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().DoesPropertyExist)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkExtendedProperty>();
            let _ = (interface.vtable().Guid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkGesture>();
            let _ = (interface.vtable().Confidence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHotPoint)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkLineInfo>();
            let _ = (interface.vtable().SetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInkExtent)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetCandidate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCandidate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Recognize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInkOverlay>();
            let _ = (interface.vtable().hWnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SethWnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultDrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_DefaultDrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Renderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Renderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Ink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoRedraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoRedraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CollectingInk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CollectionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCollectionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DynamicRendering)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDynamicRendering)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DesiredPacketDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesiredPacketDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_MouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MousePointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMousePointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EditingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEditingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Selection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EraserMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEraserMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EraserWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEraserWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AttachMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAttachMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cursors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MarginX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMarginX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MarginY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMarginY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Tablet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportHighContrastInk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSupportHighContrastInk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportHighContrastSelectionUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSupportHighContrastSelectionUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HitTestSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Draw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGestureStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGestureStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindowInputRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWindowInputRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllTabletsMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSingleTabletIntegratedMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventInterest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventInterest)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkPicture>();
            let _ = (interface.vtable().hWnd)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultDrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_DefaultDrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Renderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Renderer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Ink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoRedraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoRedraw)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CollectingInk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CollectionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCollectionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DynamicRendering)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDynamicRendering)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DesiredPacketDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDesiredPacketDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_MouseIcon)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MousePointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMousePointer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EditingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEditingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Selection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EraserMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEraserMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EraserWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEraserWidth)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Picture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPicture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Picture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSizeMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SizeMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackColor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cursors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MarginX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMarginX)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MarginY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMarginY)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Tablet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportHighContrastInk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSupportHighContrastInk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportHighContrastSelectionUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSupportHighContrastSelectionUI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HitTestSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetGestureStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetGestureStatus)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetWindowInputRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWindowInputRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAllTabletsMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSingleTabletIntegratedMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEventInterest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetEventInterest)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InkEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInkEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkRecognitionAlternate>();
            let _ = (interface.vtable().String)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Confidence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Baseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Midline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ascender)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Descender)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LineNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Strokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LineAlternates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConfidenceAlternates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStrokesFromStrokeRanges)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStrokesFromTextRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTextRangeFromStrokes)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AlternatesWithConstantPropertyValues)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkRecognitionAlternates>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Strokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkRecognitionResult>();
            let _ = (interface.vtable().TopString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TopAlternate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TopConfidence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Strokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AlternatesFromSelection)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ModifyTopAlternate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetResultOnStrokes)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInkRecognizer>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Vendor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Capabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Languages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SupportedProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreferredPacketDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRecognizerContext)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkRecognizer2>();
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UnicodeRanges)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkRecognizerContext>();
            let _ = (interface.vtable().Strokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Strokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CharacterAutoCompletionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCharacterAutoCompletionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Factoid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFactoid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Guide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Guide)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrefixText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrefixText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SuffixText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSuffixText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecognitionFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRecognitionFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WordList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_WordList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recognizer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Recognize)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().StopBackgroundRecognition)(interface.as_raw());
            let _ = (interface.vtable().EndInkInput)(interface.as_raw());
            let _ = (interface.vtable().BackgroundRecognize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackgroundRecognizeWithAlternates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsStringSupported)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkRecognizerContext2>();
            let _ = (interface.vtable().EnabledUnicodeRanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabledUnicodeRanges)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkRecognizerGuide>();
            let _ = (interface.vtable().WritingBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWritingBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DrawnBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDrawnBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Rows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRows)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Columns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetColumns)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Midline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMidline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GuideData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGuideData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkRecognizers>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultRecognizer)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkRectangle>();
            let _ = (interface.vtable().Top)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTop)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Left)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLeft)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Bottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBottom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Right)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRectangle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRectangle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkRenderer>();
            let _ = (interface.vtable().GetViewTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetViewTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetObjectTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Draw)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DrawStroke)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PixelToInkSpace)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InkSpaceToPixel)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PixelToInkSpaceFromPoints)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InkSpaceToPixelFromPoints)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Measure)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MeasureStroke)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Rotate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ScaleTransform)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkStrokeDisp>();
            let _ = (interface.vtable().ID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BezierPoints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_DrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExtendedProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolylineCusps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BezierCusps)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SelfIntersections)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PacketCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PacketSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PacketDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Deleted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBoundingBox)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().FindIntersections)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRectangleIntersections)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HitTestCircle)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NearestPoint)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Split)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPacketDescriptionPropertyMetrics)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPoints)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPoints)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPacketData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPacketValuesByProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPacketValuesByProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetFlattenedBezierPoints)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Transform)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ScaleToRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Rotate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Shear)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ScaleTransform)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkStrokes>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Ink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RecognitionResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ToString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStrokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveStrokes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ModifyDrawingAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBoundingBox)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Transform)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ScaleToRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Move)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Rotate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Shear)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ScaleTransform)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Clip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveRecognitionResult)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IInkTablet>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PlugAndPlayId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaximumInputRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HardwareCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsPacketPropertySupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPropertyMetrics)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkTablet2>();
            let _ = (interface.vtable().DeviceKind)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkTablet3>();
            let _ = (interface.vtable().IsMultiTouch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaximumCursors)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkTablets>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultTablet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().IsPacketPropertySupported)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkTransform>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Translate)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Rotate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Reflect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Shear)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ScaleTransform)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTransform)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetTransform)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().eM11)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeteM11)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().eM12)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeteM12)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().eM21)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeteM21)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().eM22)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeteM22)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().eDx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeteDx)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().eDy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeteDy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetData)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkWordList>();
            let _ = (interface.vtable().AddWord)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveWord)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Merge)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInkWordList2>();
            let _ = (interface.vtable().AddWords)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IInputPanelWindowHandle>();
            let _ = (interface.vtable().AttachedEditWindow32)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAttachedEditWindow32)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AttachedEditWindow64)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAttachedEditWindow64)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMathInputControl>();
            let _ = (interface.vtable().Show)(interface.as_raw());
            let _ = (interface.vtable().Hide)(interface.as_raw());
            let _ = (interface.vtable().IsVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetPosition)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().SetCustomPaint)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCaptionText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadInk)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOwnerWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableExtendedButtons)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreviewHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPreviewHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnableAutoGrow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddFunctionName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFunctionName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHoverIcon)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPenInputPanel>();
            let _ = (interface.vtable().Busy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Factoid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFactoid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AttachedEditWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAttachedEditWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentPanel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCurrentPanel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultPanel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultPanel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Visible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVisible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Top)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Left)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Width)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Height)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VerticalOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVerticalOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HorizontalOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHorizontalOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoShow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAutoShow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MoveTo)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CommitPendingInput)(interface.as_raw());
            let _ = (interface.vtable().Refresh)(interface.as_raw());
            let _ = (interface.vtable().EnableTsf)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRealTimeStylus>();
            let _ = (interface.vtable().Enabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HWND)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHWND)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WindowInputRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWindowInputRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStylusSyncPlugin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveStylusSyncPlugin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAllStylusSyncPlugins)(interface.as_raw());
            let _ = (interface.vtable().GetStylusSyncPlugin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStylusSyncPluginCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStylusAsyncPlugin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveStylusAsyncPlugin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RemoveAllStylusAsyncPlugins)(interface.as_raw());
            let _ = (interface.vtable().GetStylusAsyncPlugin)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStylusAsyncPluginCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChildRealTimeStylusPlugin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_ChildRealTimeStylusPlugin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddCustomStylusDataToQueue)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ClearStylusQueues)(interface.as_raw());
            let _ = (interface.vtable().SetAllTabletsMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSingleTabletMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTablet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTabletContextIdFromTablet)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTabletFromTabletContextId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllTabletContextIds)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetStyluses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStylusForId)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetDesiredPacketDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetDesiredPacketDescription)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetPacketDescriptionData)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IRealTimeStylus2>();
            let _ = (interface.vtable().FlicksEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlicksEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRealTimeStylus3>();
            let _ = (interface.vtable().MultiTouchEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMultiTouchEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IRealTimeStylusSynchronization>();
            let _ = (interface.vtable().AcquireLock)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReleaseLock)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStrokeBuilder>();
            let _ = (interface.vtable().CreateStroke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().BeginStroke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AppendPackets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().EndStroke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Ink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_Ink)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IStylusPlugin>();
            let _ = (interface.vtable().RealTimeStylusEnabled)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RealTimeStylusDisabled)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StylusInRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StylusOutOfRange)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StylusDown)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StylusUp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StylusButtonDown)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().StylusButtonUp)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InAirPackets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Packets)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CustomStylusDataAdded)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SystemEvent)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().TabletAdded)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TabletRemoved)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateMapping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DataInterest)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextInputPanel>();
            let _ = (interface.vtable().AttachedEditWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAttachedEditWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentInteractionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultInPlaceState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultInPlaceState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentInPlaceState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultInputArea)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefaultInputArea)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentInputArea)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CurrentCorrectionMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PreferredInPlaceDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPreferredInPlaceDirection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExpandPostInsertionCorrection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExpandPostInsertionCorrection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InPlaceVisibleOnFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInPlaceVisibleOnFocus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InPlaceBoundingRectangle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PopUpCorrectionHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PopDownCorrectionHeight)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CommitPendingInput)(interface.as_raw());
            let _ = (interface.vtable().SetInPlaceVisibility)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInPlacePosition)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetInPlaceHoverTargetPosition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Advise)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Unadvise)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextInputPanelEventSink>();
            let _ = (interface.vtable().InPlaceStateChanging)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InPlaceStateChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InPlaceSizeChanging)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InPlaceSizeChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InputAreaChanging)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InputAreaChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CorrectionModeChanging)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CorrectionModeChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InPlaceVisibilityChanging)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InPlaceVisibilityChanged)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TextInserting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TextInserted)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITextInputPanelRunInfo>();
            let _ = (interface.vtable().IsTipRunning)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ITipAutoCompleteClient>();
            let _ = (interface.vtable().AdviseProvider)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UnadviseProvider)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().UserSelection)(interface.as_raw());
            let _ = (interface.vtable().PreferredRects)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().RequestShowUI)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ITipAutoCompleteProvider>();
            let _ = (interface.vtable().UpdatePendingText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Show)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        707,
        "every cataloged Windows.Win32.UI.TabletPC COM method and required base vtable slot was dispatched"
    );
}
