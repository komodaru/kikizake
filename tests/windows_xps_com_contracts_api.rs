#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Storage::Xps::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IXpsDocumentPackageTarget,
    IXpsDocumentPackageTarget3D,
    IXpsOMBrush,
    IXpsOMCanvas,
    IXpsOMColorProfileResource,
    IXpsOMColorProfileResourceCollection,
    IXpsOMCoreProperties,
    IXpsOMDashCollection,
    IXpsOMDictionary,
    IXpsOMDocument,
    IXpsOMDocumentCollection,
    IXpsOMDocumentSequence,
    IXpsOMDocumentStructureResource,
    IXpsOMFontResource,
    IXpsOMFontResourceCollection,
    IXpsOMGeometry,
    IXpsOMGeometryFigure,
    IXpsOMGeometryFigureCollection,
    IXpsOMGlyphs,
    IXpsOMGlyphsEditor,
    IXpsOMGradientBrush,
    IXpsOMGradientStop,
    IXpsOMGradientStopCollection,
    IXpsOMImageBrush,
    IXpsOMImageResource,
    IXpsOMImageResourceCollection,
    IXpsOMLinearGradientBrush,
    IXpsOMMatrixTransform,
    IXpsOMNameCollection,
    IXpsOMObjectFactory,
    IXpsOMObjectFactory1,
    IXpsOMPackage,
    IXpsOMPackage1,
    IXpsOMPackageTarget,
    IXpsOMPackageWriter,
    IXpsOMPackageWriter3D,
    IXpsOMPage,
    IXpsOMPage1,
    IXpsOMPageReference,
    IXpsOMPageReferenceCollection,
    IXpsOMPart,
    IXpsOMPartResources,
    IXpsOMPartUriCollection,
    IXpsOMPath,
    IXpsOMPrintTicketResource,
    IXpsOMRadialGradientBrush,
    IXpsOMRemoteDictionaryResource,
    IXpsOMRemoteDictionaryResource1,
    IXpsOMRemoteDictionaryResourceCollection,
    IXpsOMResource,
    IXpsOMShareable,
    IXpsOMSignatureBlockResource,
    IXpsOMSignatureBlockResourceCollection,
    IXpsOMSolidColorBrush,
    IXpsOMStoryFragmentsResource,
    IXpsOMThumbnailGenerator,
    IXpsOMTileBrush,
    IXpsOMVisual,
    IXpsOMVisualBrush,
    IXpsOMVisualCollection,
    IXpsSignature,
    IXpsSignatureBlock,
    IXpsSignatureBlockCollection,
    IXpsSignatureCollection,
    IXpsSignatureManager,
    IXpsSignatureRequest,
    IXpsSignatureRequestCollection,
    IXpsSigningOptions
)]
#[derive(Default)]
struct XpsContractMock {
    invocations: AtomicUsize,
}

impl XpsContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IXpsDocumentPackageTarget_Impl for XpsContractMock_Impl {
    fn GetXpsOMPackageWriter(
        &self,
        documentsequencepartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        discardcontrolpartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
    ) -> windows_core::Result<IXpsOMPackageWriter> {
        self.not_implemented()
    }
    fn GetXpsOMFactory(&self) -> windows_core::Result<IXpsOMObjectFactory> {
        self.not_implemented()
    }
    fn GetXpsType(&self) -> windows_core::Result<XPS_DOCUMENT_TYPE> {
        self.not_implemented()
    }
}

impl IXpsDocumentPackageTarget3D_Impl for XpsContractMock_Impl {
    fn GetXpsOMPackageWriter3D(
        &self,
        documentsequencepartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        discardcontrolpartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        modelpartname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
        modeldata: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<IXpsOMPackageWriter3D> {
        self.not_implemented()
    }
    fn GetXpsOMFactory(&self) -> windows_core::Result<IXpsOMObjectFactory> {
        self.not_implemented()
    }
}

impl IXpsOMBrush_Impl for XpsContractMock_Impl {
    fn GetOpacity(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetOpacity(&self, opacity: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMCanvas_Impl for XpsContractMock_Impl {
    fn GetVisuals(&self) -> windows_core::Result<IXpsOMVisualCollection> {
        self.not_implemented()
    }
    fn GetUseAliasedEdgeMode(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetUseAliasedEdgeMode(
        &self,
        usealiasededgemode: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAccessibilityShortDescription(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetAccessibilityShortDescription(
        &self,
        shortdescription: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAccessibilityLongDescription(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetAccessibilityLongDescription(
        &self,
        longdescription: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDictionary(&self) -> windows_core::Result<IXpsOMDictionary> {
        self.not_implemented()
    }
    fn GetDictionaryLocal(&self) -> windows_core::Result<IXpsOMDictionary> {
        self.not_implemented()
    }
    fn SetDictionaryLocal(
        &self,
        resourcedictionary: windows_core::Ref<'_, IXpsOMDictionary>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDictionaryResource(&self) -> windows_core::Result<IXpsOMRemoteDictionaryResource> {
        self.not_implemented()
    }
    fn SetDictionaryResource(
        &self,
        remotedictionaryresource: windows_core::Ref<'_, IXpsOMRemoteDictionaryResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMCanvas> {
        self.not_implemented()
    }
}

impl IXpsOMColorProfileResource_Impl for XpsContractMock_Impl {
    fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SetContent(
        &self,
        sourcestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMColorProfileResourceCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsOMColorProfileResource> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        object: windows_core::Ref<'_, IXpsOMColorProfileResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        object: windows_core::Ref<'_, IXpsOMColorProfileResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(
        &self,
        object: windows_core::Ref<'_, IXpsOMColorProfileResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetByPartName(
        &self,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMColorProfileResource> {
        self.not_implemented()
    }
}

impl IXpsOMCoreProperties_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<IXpsOMPackage> {
        self.not_implemented()
    }
    fn GetCategory(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetCategory(&self, category: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContentStatus(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetContentStatus(&self, contentstatus: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContentType(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetContentType(&self, contenttype: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCreated(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn SetCreated(
        &self,
        created: *const windows::Win32::Foundation::SYSTEMTIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCreator(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetCreator(&self, creator: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, description: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIdentifier(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetIdentifier(&self, identifier: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeywords(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetKeywords(&self, keywords: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLanguage(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetLanguage(&self, language: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastModifiedBy(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetLastModifiedBy(&self, lastmodifiedby: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLastPrinted(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn SetLastPrinted(
        &self,
        lastprinted: *const windows::Win32::Foundation::SYSTEMTIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetModified(&self) -> windows_core::Result<windows::Win32::Foundation::SYSTEMTIME> {
        self.not_implemented()
    }
    fn SetModified(
        &self,
        modified: *const windows::Win32::Foundation::SYSTEMTIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRevision(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetRevision(&self, revision: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSubject(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetSubject(&self, subject: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTitle(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetTitle(&self, title: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVersion(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetVersion(&self, version: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMCoreProperties> {
        self.not_implemented()
    }
}

impl IXpsOMDashCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<XPS_DASH> {
        self.not_implemented()
    }
    fn InsertAt(&self, index: u32, dash: *const XPS_DASH) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(&self, index: u32, dash: *const XPS_DASH) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(&self, dash: *const XPS_DASH) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMDictionary_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(
        &self,
        index: u32,
        key: *mut windows_core::PWSTR,
    ) -> windows_core::Result<IXpsOMShareable> {
        self.not_implemented()
    }
    fn GetByKey(
        &self,
        key: &windows_core::PCWSTR,
        beforeentry: windows_core::Ref<'_, IXpsOMShareable>,
    ) -> windows_core::Result<IXpsOMShareable> {
        self.not_implemented()
    }
    fn GetIndex(&self, entry: windows_core::Ref<'_, IXpsOMShareable>) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn Append(
        &self,
        key: &windows_core::PCWSTR,
        entry: windows_core::Ref<'_, IXpsOMShareable>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        key: &windows_core::PCWSTR,
        entry: windows_core::Ref<'_, IXpsOMShareable>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        key: &windows_core::PCWSTR,
        entry: windows_core::Ref<'_, IXpsOMShareable>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMDictionary> {
        self.not_implemented()
    }
}

impl IXpsOMDocument_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<IXpsOMDocumentSequence> {
        self.not_implemented()
    }
    fn GetPageReferences(&self) -> windows_core::Result<IXpsOMPageReferenceCollection> {
        self.not_implemented()
    }
    fn GetPrintTicketResource(&self) -> windows_core::Result<IXpsOMPrintTicketResource> {
        self.not_implemented()
    }
    fn SetPrintTicketResource(
        &self,
        printticketresource: windows_core::Ref<'_, IXpsOMPrintTicketResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDocumentStructureResource(
        &self,
    ) -> windows_core::Result<IXpsOMDocumentStructureResource> {
        self.not_implemented()
    }
    fn SetDocumentStructureResource(
        &self,
        documentstructureresource: windows_core::Ref<'_, IXpsOMDocumentStructureResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignatureBlockResources(
        &self,
    ) -> windows_core::Result<IXpsOMSignatureBlockResourceCollection> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMDocument> {
        self.not_implemented()
    }
}

impl IXpsOMDocumentCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsOMDocument> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        document: windows_core::Ref<'_, IXpsOMDocument>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        document: windows_core::Ref<'_, IXpsOMDocument>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(&self, document: windows_core::Ref<'_, IXpsOMDocument>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMDocumentSequence_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<IXpsOMPackage> {
        self.not_implemented()
    }
    fn GetDocuments(&self) -> windows_core::Result<IXpsOMDocumentCollection> {
        self.not_implemented()
    }
    fn GetPrintTicketResource(&self) -> windows_core::Result<IXpsOMPrintTicketResource> {
        self.not_implemented()
    }
    fn SetPrintTicketResource(
        &self,
        printticketresource: windows_core::Ref<'_, IXpsOMPrintTicketResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMDocumentStructureResource_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<IXpsOMDocument> {
        self.not_implemented()
    }
    fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SetContent(
        &self,
        sourcestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMFontResource_Impl for XpsContractMock_Impl {
    fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SetContent(
        &self,
        sourcestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        embeddingoption: XPS_FONT_EMBEDDING,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEmbeddingOption(&self) -> windows_core::Result<XPS_FONT_EMBEDDING> {
        self.not_implemented()
    }
}

impl IXpsOMFontResourceCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsOMFontResource> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        value: windows_core::Ref<'_, IXpsOMFontResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        value: windows_core::Ref<'_, IXpsOMFontResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(&self, value: windows_core::Ref<'_, IXpsOMFontResource>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetByPartName(
        &self,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMFontResource> {
        self.not_implemented()
    }
}

impl IXpsOMGeometry_Impl for XpsContractMock_Impl {
    fn GetFigures(&self) -> windows_core::Result<IXpsOMGeometryFigureCollection> {
        self.not_implemented()
    }
    fn GetFillRule(&self) -> windows_core::Result<XPS_FILL_RULE> {
        self.not_implemented()
    }
    fn SetFillRule(&self, fillrule: XPS_FILL_RULE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransform(&self) -> windows_core::Result<IXpsOMMatrixTransform> {
        self.not_implemented()
    }
    fn GetTransformLocal(&self) -> windows_core::Result<IXpsOMMatrixTransform> {
        self.not_implemented()
    }
    fn SetTransformLocal(
        &self,
        transform: windows_core::Ref<'_, IXpsOMMatrixTransform>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransformLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetTransformLookup(&self, lookup: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMGeometry> {
        self.not_implemented()
    }
}

impl IXpsOMGeometryFigure_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<IXpsOMGeometry> {
        self.not_implemented()
    }
    fn GetSegmentData(
        &self,
        datacount: *mut u32,
        segmentdata: *mut f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSegmentTypes(
        &self,
        segmentcount: *mut u32,
        segmenttypes: *mut XPS_SEGMENT_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSegmentStrokes(
        &self,
        segmentcount: *mut u32,
        segmentstrokes: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSegments(
        &self,
        segmentcount: u32,
        segmentdatacount: u32,
        segmenttypes: *const XPS_SEGMENT_TYPE,
        segmentdata: *const f32,
        segmentstrokes: *const windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStartPoint(&self) -> windows_core::Result<XPS_POINT> {
        self.not_implemented()
    }
    fn SetStartPoint(&self, startpoint: *const XPS_POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIsClosed(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetIsClosed(&self, isclosed: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIsFilled(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetIsFilled(&self, isfilled: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSegmentCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSegmentDataCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetSegmentStrokePattern(&self) -> windows_core::Result<XPS_SEGMENT_STROKE_PATTERN> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMGeometryFigure> {
        self.not_implemented()
    }
}

impl IXpsOMGeometryFigureCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsOMGeometryFigure> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        geometryfigure: windows_core::Ref<'_, IXpsOMGeometryFigure>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        geometryfigure: windows_core::Ref<'_, IXpsOMGeometryFigure>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(
        &self,
        geometryfigure: windows_core::Ref<'_, IXpsOMGeometryFigure>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMGlyphs_Impl for XpsContractMock_Impl {
    fn GetUnicodeString(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetGlyphIndexCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetGlyphIndices(
        &self,
        indexcount: *mut u32,
        glyphindices: *mut XPS_GLYPH_INDEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGlyphMappingCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetGlyphMappings(
        &self,
        glyphmappingcount: *mut u32,
        glyphmappings: *mut XPS_GLYPH_MAPPING,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProhibitedCaretStopCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProhibitedCaretStops(
        &self,
        prohibitedcaretstopcount: *mut u32,
        prohibitedcaretstops: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBidiLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetIsSideways(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetDeviceFontName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetStyleSimulations(&self) -> windows_core::Result<XPS_STYLE_SIMULATION> {
        self.not_implemented()
    }
    fn SetStyleSimulations(
        &self,
        stylesimulations: XPS_STYLE_SIMULATION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOrigin(&self) -> windows_core::Result<XPS_POINT> {
        self.not_implemented()
    }
    fn SetOrigin(&self, origin: *const XPS_POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFontRenderingEmSize(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetFontRenderingEmSize(&self, fontrenderingemsize: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFontResource(&self) -> windows_core::Result<IXpsOMFontResource> {
        self.not_implemented()
    }
    fn SetFontResource(
        &self,
        fontresource: windows_core::Ref<'_, IXpsOMFontResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFontFaceIndex(&self) -> windows_core::Result<i16> {
        self.not_implemented()
    }
    fn SetFontFaceIndex(&self, fontfaceindex: i16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFillBrush(&self) -> windows_core::Result<IXpsOMBrush> {
        self.not_implemented()
    }
    fn GetFillBrushLocal(&self) -> windows_core::Result<IXpsOMBrush> {
        self.not_implemented()
    }
    fn SetFillBrushLocal(
        &self,
        fillbrush: windows_core::Ref<'_, IXpsOMBrush>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFillBrushLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetFillBrushLookup(&self, key: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGlyphsEditor(&self) -> windows_core::Result<IXpsOMGlyphsEditor> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMGlyphs> {
        self.not_implemented()
    }
}

impl IXpsOMGlyphsEditor_Impl for XpsContractMock_Impl {
    fn ApplyEdits(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetUnicodeString(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetUnicodeString(&self, unicodestring: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGlyphIndexCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetGlyphIndices(
        &self,
        indexcount: *mut u32,
        glyphindices: *mut XPS_GLYPH_INDEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGlyphIndices(
        &self,
        indexcount: u32,
        glyphindices: *const XPS_GLYPH_INDEX,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGlyphMappingCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetGlyphMappings(
        &self,
        glyphmappingcount: *mut u32,
        glyphmappings: *mut XPS_GLYPH_MAPPING,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGlyphMappings(
        &self,
        glyphmappingcount: u32,
        glyphmappings: *const XPS_GLYPH_MAPPING,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetProhibitedCaretStopCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProhibitedCaretStops(
        &self,
        count: *mut u32,
        prohibitedcaretstops: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProhibitedCaretStops(
        &self,
        count: u32,
        prohibitedcaretstops: *const u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBidiLevel(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetBidiLevel(&self, bidilevel: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIsSideways(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetIsSideways(&self, issideways: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDeviceFontName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetDeviceFontName(&self, devicefontname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMGradientBrush_Impl for XpsContractMock_Impl {
    fn GetGradientStops(&self) -> windows_core::Result<IXpsOMGradientStopCollection> {
        self.not_implemented()
    }
    fn GetTransform(&self) -> windows_core::Result<IXpsOMMatrixTransform> {
        self.not_implemented()
    }
    fn GetTransformLocal(&self) -> windows_core::Result<IXpsOMMatrixTransform> {
        self.not_implemented()
    }
    fn SetTransformLocal(
        &self,
        transform: windows_core::Ref<'_, IXpsOMMatrixTransform>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransformLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetTransformLookup(&self, key: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpreadMethod(&self) -> windows_core::Result<XPS_SPREAD_METHOD> {
        self.not_implemented()
    }
    fn SetSpreadMethod(&self, spreadmethod: XPS_SPREAD_METHOD) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColorInterpolationMode(&self) -> windows_core::Result<XPS_COLOR_INTERPOLATION> {
        self.not_implemented()
    }
    fn SetColorInterpolationMode(
        &self,
        colorinterpolationmode: XPS_COLOR_INTERPOLATION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMGradientStop_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<IXpsOMGradientBrush> {
        self.not_implemented()
    }
    fn GetOffset(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetOffset(&self, offset: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColor(&self, color: *mut XPS_COLOR) -> windows_core::Result<IXpsOMColorProfileResource> {
        self.not_implemented()
    }
    fn SetColor(
        &self,
        color: *const XPS_COLOR,
        colorprofile: windows_core::Ref<'_, IXpsOMColorProfileResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMGradientStop> {
        self.not_implemented()
    }
}

impl IXpsOMGradientStopCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsOMGradientStop> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        stop: windows_core::Ref<'_, IXpsOMGradientStop>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        stop: windows_core::Ref<'_, IXpsOMGradientStop>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(&self, stop: windows_core::Ref<'_, IXpsOMGradientStop>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMImageBrush_Impl for XpsContractMock_Impl {
    fn GetImageResource(&self) -> windows_core::Result<IXpsOMImageResource> {
        self.not_implemented()
    }
    fn SetImageResource(
        &self,
        imageresource: windows_core::Ref<'_, IXpsOMImageResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColorProfileResource(&self) -> windows_core::Result<IXpsOMColorProfileResource> {
        self.not_implemented()
    }
    fn SetColorProfileResource(
        &self,
        colorprofileresource: windows_core::Ref<'_, IXpsOMColorProfileResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMImageBrush> {
        self.not_implemented()
    }
}

impl IXpsOMImageResource_Impl for XpsContractMock_Impl {
    fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SetContent(
        &self,
        sourcestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        imagetype: XPS_IMAGE_TYPE,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetImageType(&self) -> windows_core::Result<XPS_IMAGE_TYPE> {
        self.not_implemented()
    }
}

impl IXpsOMImageResourceCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsOMImageResource> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        object: windows_core::Ref<'_, IXpsOMImageResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        object: windows_core::Ref<'_, IXpsOMImageResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(
        &self,
        object: windows_core::Ref<'_, IXpsOMImageResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetByPartName(
        &self,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMImageResource> {
        self.not_implemented()
    }
}

impl IXpsOMLinearGradientBrush_Impl for XpsContractMock_Impl {
    fn GetStartPoint(&self) -> windows_core::Result<XPS_POINT> {
        self.not_implemented()
    }
    fn SetStartPoint(&self, startpoint: *const XPS_POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEndPoint(&self) -> windows_core::Result<XPS_POINT> {
        self.not_implemented()
    }
    fn SetEndPoint(&self, endpoint: *const XPS_POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMLinearGradientBrush> {
        self.not_implemented()
    }
}

impl IXpsOMMatrixTransform_Impl for XpsContractMock_Impl {
    fn GetMatrix(&self) -> windows_core::Result<XPS_MATRIX> {
        self.not_implemented()
    }
    fn SetMatrix(&self, matrix: *const XPS_MATRIX) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMMatrixTransform> {
        self.not_implemented()
    }
}

impl IXpsOMNameCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IXpsOMObjectFactory_Impl for XpsContractMock_Impl {
    fn CreatePackage(&self) -> windows_core::Result<IXpsOMPackage> {
        self.not_implemented()
    }
    fn CreatePackageFromFile(
        &self,
        filename: &windows_core::PCWSTR,
        reuseobjects: windows_core::BOOL,
    ) -> windows_core::Result<IXpsOMPackage> {
        self.not_implemented()
    }
    fn CreatePackageFromStream(
        &self,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        reuseobjects: windows_core::BOOL,
    ) -> windows_core::Result<IXpsOMPackage> {
        self.not_implemented()
    }
    fn CreateStoryFragmentsResource(
        &self,
        acquiredstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMStoryFragmentsResource> {
        self.not_implemented()
    }
    fn CreateDocumentStructureResource(
        &self,
        acquiredstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMDocumentStructureResource> {
        self.not_implemented()
    }
    fn CreateSignatureBlockResource(
        &self,
        acquiredstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMSignatureBlockResource> {
        self.not_implemented()
    }
    fn CreateRemoteDictionaryResource(
        &self,
        dictionary: windows_core::Ref<'_, IXpsOMDictionary>,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMRemoteDictionaryResource> {
        self.not_implemented()
    }
    fn CreateRemoteDictionaryResourceFromStream(
        &self,
        dictionarymarkupstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        dictionaryparturi: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        resources: windows_core::Ref<'_, IXpsOMPartResources>,
    ) -> windows_core::Result<IXpsOMRemoteDictionaryResource> {
        self.not_implemented()
    }
    fn CreatePartResources(&self) -> windows_core::Result<IXpsOMPartResources> {
        self.not_implemented()
    }
    fn CreateDocumentSequence(
        &self,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMDocumentSequence> {
        self.not_implemented()
    }
    fn CreateDocument(
        &self,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMDocument> {
        self.not_implemented()
    }
    fn CreatePageReference(
        &self,
        advisorypagedimensions: *const XPS_SIZE,
    ) -> windows_core::Result<IXpsOMPageReference> {
        self.not_implemented()
    }
    fn CreatePage(
        &self,
        pagedimensions: *const XPS_SIZE,
        language: &windows_core::PCWSTR,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMPage> {
        self.not_implemented()
    }
    fn CreatePageFromStream(
        &self,
        pagemarkupstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
        resources: windows_core::Ref<'_, IXpsOMPartResources>,
        reuseobjects: windows_core::BOOL,
    ) -> windows_core::Result<IXpsOMPage> {
        self.not_implemented()
    }
    fn CreateCanvas(&self) -> windows_core::Result<IXpsOMCanvas> {
        self.not_implemented()
    }
    fn CreateGlyphs(
        &self,
        fontresource: windows_core::Ref<'_, IXpsOMFontResource>,
    ) -> windows_core::Result<IXpsOMGlyphs> {
        self.not_implemented()
    }
    fn CreatePath(&self) -> windows_core::Result<IXpsOMPath> {
        self.not_implemented()
    }
    fn CreateGeometry(&self) -> windows_core::Result<IXpsOMGeometry> {
        self.not_implemented()
    }
    fn CreateGeometryFigure(
        &self,
        startpoint: *const XPS_POINT,
    ) -> windows_core::Result<IXpsOMGeometryFigure> {
        self.not_implemented()
    }
    fn CreateMatrixTransform(
        &self,
        matrix: *const XPS_MATRIX,
    ) -> windows_core::Result<IXpsOMMatrixTransform> {
        self.not_implemented()
    }
    fn CreateSolidColorBrush(
        &self,
        color: *const XPS_COLOR,
        colorprofile: windows_core::Ref<'_, IXpsOMColorProfileResource>,
    ) -> windows_core::Result<IXpsOMSolidColorBrush> {
        self.not_implemented()
    }
    fn CreateColorProfileResource(
        &self,
        acquiredstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMColorProfileResource> {
        self.not_implemented()
    }
    fn CreateImageBrush(
        &self,
        image: windows_core::Ref<'_, IXpsOMImageResource>,
        viewbox: *const XPS_RECT,
        viewport: *const XPS_RECT,
    ) -> windows_core::Result<IXpsOMImageBrush> {
        self.not_implemented()
    }
    fn CreateVisualBrush(
        &self,
        viewbox: *const XPS_RECT,
        viewport: *const XPS_RECT,
    ) -> windows_core::Result<IXpsOMVisualBrush> {
        self.not_implemented()
    }
    fn CreateImageResource(
        &self,
        acquiredstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        contenttype: XPS_IMAGE_TYPE,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMImageResource> {
        self.not_implemented()
    }
    fn CreatePrintTicketResource(
        &self,
        acquiredstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMPrintTicketResource> {
        self.not_implemented()
    }
    fn CreateFontResource(
        &self,
        acquiredstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        fontembedding: XPS_FONT_EMBEDDING,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
        isobfsourcestream: windows_core::BOOL,
    ) -> windows_core::Result<IXpsOMFontResource> {
        self.not_implemented()
    }
    fn CreateGradientStop(
        &self,
        color: *const XPS_COLOR,
        colorprofile: windows_core::Ref<'_, IXpsOMColorProfileResource>,
        offset: f32,
    ) -> windows_core::Result<IXpsOMGradientStop> {
        self.not_implemented()
    }
    fn CreateLinearGradientBrush(
        &self,
        gradstop1: windows_core::Ref<'_, IXpsOMGradientStop>,
        gradstop2: windows_core::Ref<'_, IXpsOMGradientStop>,
        startpoint: *const XPS_POINT,
        endpoint: *const XPS_POINT,
    ) -> windows_core::Result<IXpsOMLinearGradientBrush> {
        self.not_implemented()
    }
    fn CreateRadialGradientBrush(
        &self,
        gradstop1: windows_core::Ref<'_, IXpsOMGradientStop>,
        gradstop2: windows_core::Ref<'_, IXpsOMGradientStop>,
        centerpoint: *const XPS_POINT,
        gradientorigin: *const XPS_POINT,
        radiisizes: *const XPS_SIZE,
    ) -> windows_core::Result<IXpsOMRadialGradientBrush> {
        self.not_implemented()
    }
    fn CreateCoreProperties(
        &self,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMCoreProperties> {
        self.not_implemented()
    }
    fn CreateDictionary(&self) -> windows_core::Result<IXpsOMDictionary> {
        self.not_implemented()
    }
    fn CreatePartUriCollection(&self) -> windows_core::Result<IXpsOMPartUriCollection> {
        self.not_implemented()
    }
    fn CreatePackageWriterOnFile(
        &self,
        filename: &windows_core::PCWSTR,
        securityattributes: *const windows::Win32::Security::SECURITY_ATTRIBUTES,
        flagsandattributes: u32,
        optimizemarkupsize: windows_core::BOOL,
        interleaving: XPS_INTERLEAVING,
        documentsequencepartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        coreproperties: windows_core::Ref<'_, IXpsOMCoreProperties>,
        packagethumbnail: windows_core::Ref<'_, IXpsOMImageResource>,
        documentsequenceprintticket: windows_core::Ref<'_, IXpsOMPrintTicketResource>,
        discardcontrolpartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
    ) -> windows_core::Result<IXpsOMPackageWriter> {
        self.not_implemented()
    }
    fn CreatePackageWriterOnStream(
        &self,
        outputstream: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>,
        optimizemarkupsize: windows_core::BOOL,
        interleaving: XPS_INTERLEAVING,
        documentsequencepartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        coreproperties: windows_core::Ref<'_, IXpsOMCoreProperties>,
        packagethumbnail: windows_core::Ref<'_, IXpsOMImageResource>,
        documentsequenceprintticket: windows_core::Ref<'_, IXpsOMPrintTicketResource>,
        discardcontrolpartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
    ) -> windows_core::Result<IXpsOMPackageWriter> {
        self.not_implemented()
    }
    fn CreatePartUri(
        &self,
        uri: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcPartUri> {
        self.not_implemented()
    }
    fn CreateReadOnlyStreamOnFile(
        &self,
        filename: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
}

impl IXpsOMObjectFactory1_Impl for XpsContractMock_Impl {
    fn GetDocumentTypeFromFile(
        &self,
        filename: &windows_core::PCWSTR,
    ) -> windows_core::Result<XPS_DOCUMENT_TYPE> {
        self.not_implemented()
    }
    fn GetDocumentTypeFromStream(
        &self,
        xpsdocumentstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<XPS_DOCUMENT_TYPE> {
        self.not_implemented()
    }
    fn ConvertHDPhotoToJpegXR(
        &self,
        imageresource: windows_core::Ref<'_, IXpsOMImageResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertJpegXRToHDPhoto(
        &self,
        imageresource: windows_core::Ref<'_, IXpsOMImageResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreatePackageWriterOnFile1(
        &self,
        filename: &windows_core::PCWSTR,
        securityattributes: *const windows::Win32::Security::SECURITY_ATTRIBUTES,
        flagsandattributes: u32,
        optimizemarkupsize: windows_core::BOOL,
        interleaving: XPS_INTERLEAVING,
        documentsequencepartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        coreproperties: windows_core::Ref<'_, IXpsOMCoreProperties>,
        packagethumbnail: windows_core::Ref<'_, IXpsOMImageResource>,
        documentsequenceprintticket: windows_core::Ref<'_, IXpsOMPrintTicketResource>,
        discardcontrolpartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        documenttype: XPS_DOCUMENT_TYPE,
    ) -> windows_core::Result<IXpsOMPackageWriter> {
        self.not_implemented()
    }
    fn CreatePackageWriterOnStream1(
        &self,
        outputstream: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>,
        optimizemarkupsize: windows_core::BOOL,
        interleaving: XPS_INTERLEAVING,
        documentsequencepartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        coreproperties: windows_core::Ref<'_, IXpsOMCoreProperties>,
        packagethumbnail: windows_core::Ref<'_, IXpsOMImageResource>,
        documentsequenceprintticket: windows_core::Ref<'_, IXpsOMPrintTicketResource>,
        discardcontrolpartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        documenttype: XPS_DOCUMENT_TYPE,
    ) -> windows_core::Result<IXpsOMPackageWriter> {
        self.not_implemented()
    }
    fn CreatePackage1(&self) -> windows_core::Result<IXpsOMPackage1> {
        self.not_implemented()
    }
    fn CreatePackageFromStream1(
        &self,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        reuseobjects: windows_core::BOOL,
    ) -> windows_core::Result<IXpsOMPackage1> {
        self.not_implemented()
    }
    fn CreatePackageFromFile1(
        &self,
        filename: &windows_core::PCWSTR,
        reuseobjects: windows_core::BOOL,
    ) -> windows_core::Result<IXpsOMPackage1> {
        self.not_implemented()
    }
    fn CreatePage1(
        &self,
        pagedimensions: *const XPS_SIZE,
        language: &windows_core::PCWSTR,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMPage1> {
        self.not_implemented()
    }
    fn CreatePageFromStream1(
        &self,
        pagemarkupstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
        resources: windows_core::Ref<'_, IXpsOMPartResources>,
        reuseobjects: windows_core::BOOL,
    ) -> windows_core::Result<IXpsOMPage1> {
        self.not_implemented()
    }
    fn CreateRemoteDictionaryResourceFromStream1(
        &self,
        dictionarymarkupstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
        resources: windows_core::Ref<'_, IXpsOMPartResources>,
    ) -> windows_core::Result<IXpsOMRemoteDictionaryResource> {
        self.not_implemented()
    }
}

impl IXpsOMPackage_Impl for XpsContractMock_Impl {
    fn GetDocumentSequence(&self) -> windows_core::Result<IXpsOMDocumentSequence> {
        self.not_implemented()
    }
    fn SetDocumentSequence(
        &self,
        documentsequence: windows_core::Ref<'_, IXpsOMDocumentSequence>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCoreProperties(&self) -> windows_core::Result<IXpsOMCoreProperties> {
        self.not_implemented()
    }
    fn SetCoreProperties(
        &self,
        coreproperties: windows_core::Ref<'_, IXpsOMCoreProperties>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDiscardControlPartName(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcPartUri> {
        self.not_implemented()
    }
    fn SetDiscardControlPartName(
        &self,
        discardcontrolparturi: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThumbnailResource(&self) -> windows_core::Result<IXpsOMImageResource> {
        self.not_implemented()
    }
    fn SetThumbnailResource(
        &self,
        imageresource: windows_core::Ref<'_, IXpsOMImageResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteToFile(
        &self,
        filename: &windows_core::PCWSTR,
        securityattributes: *const windows::Win32::Security::SECURITY_ATTRIBUTES,
        flagsandattributes: u32,
        optimizemarkupsize: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteToStream(
        &self,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>,
        optimizemarkupsize: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMPackage1_Impl for XpsContractMock_Impl {
    fn GetDocumentType(&self) -> windows_core::Result<XPS_DOCUMENT_TYPE> {
        self.not_implemented()
    }
    fn WriteToFile1(
        &self,
        filename: &windows_core::PCWSTR,
        securityattributes: *const windows::Win32::Security::SECURITY_ATTRIBUTES,
        flagsandattributes: u32,
        optimizemarkupsize: windows_core::BOOL,
        documenttype: XPS_DOCUMENT_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteToStream1(
        &self,
        outputstream: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>,
        optimizemarkupsize: windows_core::BOOL,
        documenttype: XPS_DOCUMENT_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMPackageTarget_Impl for XpsContractMock_Impl {
    fn CreateXpsOMPackageWriter(
        &self,
        documentsequencepartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        documentsequenceprintticket: windows_core::Ref<'_, IXpsOMPrintTicketResource>,
        discardcontrolpartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
    ) -> windows_core::Result<IXpsOMPackageWriter> {
        self.not_implemented()
    }
}

impl IXpsOMPackageWriter_Impl for XpsContractMock_Impl {
    fn StartNewDocument(
        &self,
        documentpartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        documentprintticket: windows_core::Ref<'_, IXpsOMPrintTicketResource>,
        documentstructure: windows_core::Ref<'_, IXpsOMDocumentStructureResource>,
        signatureblockresources: windows_core::Ref<'_, IXpsOMSignatureBlockResourceCollection>,
        restrictedfonts: windows_core::Ref<'_, IXpsOMPartUriCollection>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPage(
        &self,
        page: windows_core::Ref<'_, IXpsOMPage>,
        advisorypagedimensions: *const XPS_SIZE,
        discardableresourceparts: windows_core::Ref<'_, IXpsOMPartUriCollection>,
        storyfragments: windows_core::Ref<'_, IXpsOMStoryFragmentsResource>,
        pageprintticket: windows_core::Ref<'_, IXpsOMPrintTicketResource>,
        pagethumbnail: windows_core::Ref<'_, IXpsOMImageResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddResource(
        &self,
        resource: windows_core::Ref<'_, IXpsOMResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsClosed(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IXpsOMPackageWriter3D_Impl for XpsContractMock_Impl {
    fn AddModelTexture(
        &self,
        texturepartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        texturedata: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetModelPrintTicket(
        &self,
        printticketpartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        printticketdata: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMPage_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<IXpsOMPageReference> {
        self.not_implemented()
    }
    fn GetVisuals(&self) -> windows_core::Result<IXpsOMVisualCollection> {
        self.not_implemented()
    }
    fn GetPageDimensions(&self) -> windows_core::Result<XPS_SIZE> {
        self.not_implemented()
    }
    fn SetPageDimensions(&self, pagedimensions: *const XPS_SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContentBox(&self) -> windows_core::Result<XPS_RECT> {
        self.not_implemented()
    }
    fn SetContentBox(&self, contentbox: *const XPS_RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBleedBox(&self) -> windows_core::Result<XPS_RECT> {
        self.not_implemented()
    }
    fn SetBleedBox(&self, bleedbox: *const XPS_RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLanguage(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetLanguage(&self, language: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIsHyperlinkTarget(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetIsHyperlinkTarget(
        &self,
        ishyperlinktarget: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDictionary(&self) -> windows_core::Result<IXpsOMDictionary> {
        self.not_implemented()
    }
    fn GetDictionaryLocal(&self) -> windows_core::Result<IXpsOMDictionary> {
        self.not_implemented()
    }
    fn SetDictionaryLocal(
        &self,
        resourcedictionary: windows_core::Ref<'_, IXpsOMDictionary>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDictionaryResource(&self) -> windows_core::Result<IXpsOMRemoteDictionaryResource> {
        self.not_implemented()
    }
    fn SetDictionaryResource(
        &self,
        remotedictionaryresource: windows_core::Ref<'_, IXpsOMRemoteDictionaryResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Write(
        &self,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>,
        optimizemarkupsize: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateUnusedLookupKey(
        &self,
        r#type: XPS_OBJECT_TYPE,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMPage> {
        self.not_implemented()
    }
}

impl IXpsOMPage1_Impl for XpsContractMock_Impl {
    fn GetDocumentType(&self) -> windows_core::Result<XPS_DOCUMENT_TYPE> {
        self.not_implemented()
    }
    fn Write1(
        &self,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>,
        optimizemarkupsize: windows_core::BOOL,
        documenttype: XPS_DOCUMENT_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMPageReference_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<IXpsOMDocument> {
        self.not_implemented()
    }
    fn GetPage(&self) -> windows_core::Result<IXpsOMPage> {
        self.not_implemented()
    }
    fn SetPage(&self, page: windows_core::Ref<'_, IXpsOMPage>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiscardPage(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsPageLoaded(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetAdvisoryPageDimensions(&self) -> windows_core::Result<XPS_SIZE> {
        self.not_implemented()
    }
    fn SetAdvisoryPageDimensions(
        &self,
        pagedimensions: *const XPS_SIZE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStoryFragmentsResource(&self) -> windows_core::Result<IXpsOMStoryFragmentsResource> {
        self.not_implemented()
    }
    fn SetStoryFragmentsResource(
        &self,
        storyfragmentsresource: windows_core::Ref<'_, IXpsOMStoryFragmentsResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPrintTicketResource(&self) -> windows_core::Result<IXpsOMPrintTicketResource> {
        self.not_implemented()
    }
    fn SetPrintTicketResource(
        &self,
        printticketresource: windows_core::Ref<'_, IXpsOMPrintTicketResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetThumbnailResource(&self) -> windows_core::Result<IXpsOMImageResource> {
        self.not_implemented()
    }
    fn SetThumbnailResource(
        &self,
        imageresource: windows_core::Ref<'_, IXpsOMImageResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CollectLinkTargets(&self) -> windows_core::Result<IXpsOMNameCollection> {
        self.not_implemented()
    }
    fn CollectPartResources(&self) -> windows_core::Result<IXpsOMPartResources> {
        self.not_implemented()
    }
    fn HasRestrictedFonts(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMPageReference> {
        self.not_implemented()
    }
}

impl IXpsOMPageReferenceCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsOMPageReference> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        pagereference: windows_core::Ref<'_, IXpsOMPageReference>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        pagereference: windows_core::Ref<'_, IXpsOMPageReference>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(
        &self,
        pagereference: windows_core::Ref<'_, IXpsOMPageReference>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMPart_Impl for XpsContractMock_Impl {
    fn GetPartName(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcPartUri> {
        self.not_implemented()
    }
    fn SetPartName(
        &self,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMPartResources_Impl for XpsContractMock_Impl {
    fn GetFontResources(&self) -> windows_core::Result<IXpsOMFontResourceCollection> {
        self.not_implemented()
    }
    fn GetImageResources(&self) -> windows_core::Result<IXpsOMImageResourceCollection> {
        self.not_implemented()
    }
    fn GetColorProfileResources(
        &self,
    ) -> windows_core::Result<IXpsOMColorProfileResourceCollection> {
        self.not_implemented()
    }
    fn GetRemoteDictionaryResources(
        &self,
    ) -> windows_core::Result<IXpsOMRemoteDictionaryResourceCollection> {
        self.not_implemented()
    }
}

impl IXpsOMPartUriCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(
        &self,
        index: u32,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcPartUri> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(
        &self,
        parturi: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMPath_Impl for XpsContractMock_Impl {
    fn GetGeometry(&self) -> windows_core::Result<IXpsOMGeometry> {
        self.not_implemented()
    }
    fn GetGeometryLocal(&self) -> windows_core::Result<IXpsOMGeometry> {
        self.not_implemented()
    }
    fn SetGeometryLocal(
        &self,
        geometry: windows_core::Ref<'_, IXpsOMGeometry>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGeometryLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetGeometryLookup(&self, lookup: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAccessibilityShortDescription(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetAccessibilityShortDescription(
        &self,
        shortdescription: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAccessibilityLongDescription(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetAccessibilityLongDescription(
        &self,
        longdescription: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSnapsToPixels(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetSnapsToPixels(&self, snapstopixels: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStrokeBrush(&self) -> windows_core::Result<IXpsOMBrush> {
        self.not_implemented()
    }
    fn GetStrokeBrushLocal(&self) -> windows_core::Result<IXpsOMBrush> {
        self.not_implemented()
    }
    fn SetStrokeBrushLocal(
        &self,
        brush: windows_core::Ref<'_, IXpsOMBrush>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStrokeBrushLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetStrokeBrushLookup(&self, lookup: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStrokeDashes(&self) -> windows_core::Result<IXpsOMDashCollection> {
        self.not_implemented()
    }
    fn GetStrokeDashCap(&self) -> windows_core::Result<XPS_DASH_CAP> {
        self.not_implemented()
    }
    fn SetStrokeDashCap(&self, strokedashcap: XPS_DASH_CAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStrokeDashOffset(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetStrokeDashOffset(&self, strokedashoffset: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStrokeStartLineCap(&self) -> windows_core::Result<XPS_LINE_CAP> {
        self.not_implemented()
    }
    fn SetStrokeStartLineCap(&self, strokestartlinecap: XPS_LINE_CAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStrokeEndLineCap(&self) -> windows_core::Result<XPS_LINE_CAP> {
        self.not_implemented()
    }
    fn SetStrokeEndLineCap(&self, strokeendlinecap: XPS_LINE_CAP) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStrokeLineJoin(&self) -> windows_core::Result<XPS_LINE_JOIN> {
        self.not_implemented()
    }
    fn SetStrokeLineJoin(&self, strokelinejoin: XPS_LINE_JOIN) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStrokeMiterLimit(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetStrokeMiterLimit(&self, strokemiterlimit: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStrokeThickness(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetStrokeThickness(&self, strokethickness: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFillBrush(&self) -> windows_core::Result<IXpsOMBrush> {
        self.not_implemented()
    }
    fn GetFillBrushLocal(&self) -> windows_core::Result<IXpsOMBrush> {
        self.not_implemented()
    }
    fn SetFillBrushLocal(
        &self,
        brush: windows_core::Ref<'_, IXpsOMBrush>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFillBrushLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetFillBrushLookup(&self, lookup: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMPath> {
        self.not_implemented()
    }
}

impl IXpsOMPrintTicketResource_Impl for XpsContractMock_Impl {
    fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SetContent(
        &self,
        sourcestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMRadialGradientBrush_Impl for XpsContractMock_Impl {
    fn GetCenter(&self) -> windows_core::Result<XPS_POINT> {
        self.not_implemented()
    }
    fn SetCenter(&self, center: *const XPS_POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRadiiSizes(&self) -> windows_core::Result<XPS_SIZE> {
        self.not_implemented()
    }
    fn SetRadiiSizes(&self, radiisizes: *const XPS_SIZE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetGradientOrigin(&self) -> windows_core::Result<XPS_POINT> {
        self.not_implemented()
    }
    fn SetGradientOrigin(&self, origin: *const XPS_POINT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMRadialGradientBrush> {
        self.not_implemented()
    }
}

impl IXpsOMRemoteDictionaryResource_Impl for XpsContractMock_Impl {
    fn GetDictionary(&self) -> windows_core::Result<IXpsOMDictionary> {
        self.not_implemented()
    }
    fn SetDictionary(
        &self,
        dictionary: windows_core::Ref<'_, IXpsOMDictionary>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMRemoteDictionaryResource1_Impl for XpsContractMock_Impl {
    fn GetDocumentType(&self) -> windows_core::Result<XPS_DOCUMENT_TYPE> {
        self.not_implemented()
    }
    fn Write1(
        &self,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>,
        documenttype: XPS_DOCUMENT_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMRemoteDictionaryResourceCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsOMRemoteDictionaryResource> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        object: windows_core::Ref<'_, IXpsOMRemoteDictionaryResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        object: windows_core::Ref<'_, IXpsOMRemoteDictionaryResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(
        &self,
        object: windows_core::Ref<'_, IXpsOMRemoteDictionaryResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetByPartName(
        &self,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMRemoteDictionaryResource> {
        self.not_implemented()
    }
}

impl IXpsOMResource_Impl for XpsContractMock_Impl {}

impl IXpsOMShareable_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<XPS_OBJECT_TYPE> {
        self.not_implemented()
    }
}

impl IXpsOMSignatureBlockResource_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<IXpsOMDocument> {
        self.not_implemented()
    }
    fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SetContent(
        &self,
        sourcestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMSignatureBlockResourceCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsOMSignatureBlockResource> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        signatureblockresource: windows_core::Ref<'_, IXpsOMSignatureBlockResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        signatureblockresource: windows_core::Ref<'_, IXpsOMSignatureBlockResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(
        &self,
        signatureblockresource: windows_core::Ref<'_, IXpsOMSignatureBlockResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetByPartName(
        &self,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<IXpsOMSignatureBlockResource> {
        self.not_implemented()
    }
}

impl IXpsOMSolidColorBrush_Impl for XpsContractMock_Impl {
    fn GetColor(&self, color: *mut XPS_COLOR) -> windows_core::Result<IXpsOMColorProfileResource> {
        self.not_implemented()
    }
    fn SetColor(
        &self,
        color: *const XPS_COLOR,
        colorprofile: windows_core::Ref<'_, IXpsOMColorProfileResource>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMSolidColorBrush> {
        self.not_implemented()
    }
}

impl IXpsOMStoryFragmentsResource_Impl for XpsContractMock_Impl {
    fn GetOwner(&self) -> windows_core::Result<IXpsOMPageReference> {
        self.not_implemented()
    }
    fn GetStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn SetContent(
        &self,
        sourcestream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMThumbnailGenerator_Impl for XpsContractMock_Impl {
    fn GenerateThumbnail(
        &self,
        page: windows_core::Ref<'_, IXpsOMPage>,
        thumbnailtype: XPS_IMAGE_TYPE,
        thumbnailsize: XPS_THUMBNAIL_SIZE,
        imageresourcepartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
    ) -> windows_core::Result<IXpsOMImageResource> {
        self.not_implemented()
    }
}

impl IXpsOMTileBrush_Impl for XpsContractMock_Impl {
    fn GetTransform(&self) -> windows_core::Result<IXpsOMMatrixTransform> {
        self.not_implemented()
    }
    fn GetTransformLocal(&self) -> windows_core::Result<IXpsOMMatrixTransform> {
        self.not_implemented()
    }
    fn SetTransformLocal(
        &self,
        transform: windows_core::Ref<'_, IXpsOMMatrixTransform>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransformLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetTransformLookup(&self, key: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewbox(&self) -> windows_core::Result<XPS_RECT> {
        self.not_implemented()
    }
    fn SetViewbox(&self, viewbox: *const XPS_RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetViewport(&self) -> windows_core::Result<XPS_RECT> {
        self.not_implemented()
    }
    fn SetViewport(&self, viewport: *const XPS_RECT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTileMode(&self) -> windows_core::Result<XPS_TILE_MODE> {
        self.not_implemented()
    }
    fn SetTileMode(&self, tilemode: XPS_TILE_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMVisual_Impl for XpsContractMock_Impl {
    fn GetTransform(&self) -> windows_core::Result<IXpsOMMatrixTransform> {
        self.not_implemented()
    }
    fn GetTransformLocal(&self) -> windows_core::Result<IXpsOMMatrixTransform> {
        self.not_implemented()
    }
    fn SetTransformLocal(
        &self,
        matrixtransform: windows_core::Ref<'_, IXpsOMMatrixTransform>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransformLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetTransformLookup(&self, key: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClipGeometry(&self) -> windows_core::Result<IXpsOMGeometry> {
        self.not_implemented()
    }
    fn GetClipGeometryLocal(&self) -> windows_core::Result<IXpsOMGeometry> {
        self.not_implemented()
    }
    fn SetClipGeometryLocal(
        &self,
        clipgeometry: windows_core::Ref<'_, IXpsOMGeometry>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetClipGeometryLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetClipGeometryLookup(&self, key: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOpacity(&self) -> windows_core::Result<f32> {
        self.not_implemented()
    }
    fn SetOpacity(&self, opacity: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOpacityMaskBrush(&self) -> windows_core::Result<IXpsOMBrush> {
        self.not_implemented()
    }
    fn GetOpacityMaskBrushLocal(&self) -> windows_core::Result<IXpsOMBrush> {
        self.not_implemented()
    }
    fn SetOpacityMaskBrushLocal(
        &self,
        opacitymaskbrush: windows_core::Ref<'_, IXpsOMBrush>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetOpacityMaskBrushLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetOpacityMaskBrushLookup(&self, key: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetName(&self, name: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIsHyperlinkTarget(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetIsHyperlinkTarget(&self, ishyperlink: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetHyperlinkNavigateUri(&self) -> windows_core::Result<windows::Win32::System::Com::IUri> {
        self.not_implemented()
    }
    fn SetHyperlinkNavigateUri(
        &self,
        hyperlinkuri: windows_core::Ref<'_, windows::Win32::System::Com::IUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLanguage(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetLanguage(&self, language: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsOMVisualBrush_Impl for XpsContractMock_Impl {
    fn GetVisual(&self) -> windows_core::Result<IXpsOMVisual> {
        self.not_implemented()
    }
    fn GetVisualLocal(&self) -> windows_core::Result<IXpsOMVisual> {
        self.not_implemented()
    }
    fn SetVisualLocal(
        &self,
        visual: windows_core::Ref<'_, IXpsOMVisual>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVisualLookup(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetVisualLookup(&self, lookup: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IXpsOMVisualBrush> {
        self.not_implemented()
    }
}

impl IXpsOMVisualCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsOMVisual> {
        self.not_implemented()
    }
    fn InsertAt(
        &self,
        index: u32,
        object: windows_core::Ref<'_, IXpsOMVisual>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetAt(
        &self,
        index: u32,
        object: windows_core::Ref<'_, IXpsOMVisual>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Append(&self, object: windows_core::Ref<'_, IXpsOMVisual>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsSignature_Impl for XpsContractMock_Impl {
    fn GetSignatureId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetSignatureValue(
        &self,
        signaturehashvalue: *mut *mut u8,
        count: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCertificateEnumerator(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcCertificateEnumerator>
    {
        self.not_implemented()
    }
    fn GetSigningTime(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetSigningTimeFormat(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::OPC_SIGNATURE_TIME_FORMAT>
    {
        self.not_implemented()
    }
    fn GetSignaturePartName(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcPartUri> {
        self.not_implemented()
    }
    fn Verify(
        &self,
        x509certificate: *const windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<XPS_SIGNATURE_STATUS> {
        self.not_implemented()
    }
    fn GetPolicy(&self) -> windows_core::Result<XPS_SIGN_POLICY> {
        self.not_implemented()
    }
    fn GetCustomObjectEnumerator(
        &self,
    ) -> windows_core::Result<
        windows::Win32::Storage::Packaging::Opc::IOpcSignatureCustomObjectEnumerator,
    > {
        self.not_implemented()
    }
    fn GetCustomReferenceEnumerator(
        &self,
    ) -> windows_core::Result<
        windows::Win32::Storage::Packaging::Opc::IOpcSignatureReferenceEnumerator,
    > {
        self.not_implemented()
    }
    fn GetSignatureXml(
        &self,
        signaturexml: *mut *mut u8,
        count: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSignatureXml(&self, signaturexml: *const u8, count: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsSignatureBlock_Impl for XpsContractMock_Impl {
    fn GetRequests(&self) -> windows_core::Result<IXpsSignatureRequestCollection> {
        self.not_implemented()
    }
    fn GetPartName(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcPartUri> {
        self.not_implemented()
    }
    fn GetDocumentIndex(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetDocumentName(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcPartUri> {
        self.not_implemented()
    }
    fn CreateRequest(
        &self,
        requestid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IXpsSignatureRequest> {
        self.not_implemented()
    }
}

impl IXpsSignatureBlockCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsSignatureBlock> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsSignatureCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsSignature> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsSignatureManager_Impl for XpsContractMock_Impl {
    fn LoadPackageFile(&self, filename: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadPackageStream(
        &self,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Sign(
        &self,
        signoptions: windows_core::Ref<'_, IXpsSigningOptions>,
        x509certificate: *const windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<IXpsSignature> {
        self.not_implemented()
    }
    fn GetSignatureOriginPartName(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcPartUri> {
        self.not_implemented()
    }
    fn SetSignatureOriginPartName(
        &self,
        signatureoriginpartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignatures(&self) -> windows_core::Result<IXpsSignatureCollection> {
        self.not_implemented()
    }
    fn AddSignatureBlock(
        &self,
        partname: windows_core::Ref<'_, windows::Win32::Storage::Packaging::Opc::IOpcPartUri>,
        fixeddocumentindex: u32,
    ) -> windows_core::Result<IXpsSignatureBlock> {
        self.not_implemented()
    }
    fn GetSignatureBlocks(&self) -> windows_core::Result<IXpsSignatureBlockCollection> {
        self.not_implemented()
    }
    fn CreateSigningOptions(&self) -> windows_core::Result<IXpsSigningOptions> {
        self.not_implemented()
    }
    fn SavePackageToFile(
        &self,
        filename: &windows_core::PCWSTR,
        securityattributes: *const windows::Win32::Security::SECURITY_ATTRIBUTES,
        flagsandattributes: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SavePackageToStream(
        &self,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsSignatureRequest_Impl for XpsContractMock_Impl {
    fn GetIntent(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetIntent(&self, intent: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRequestedSigner(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetRequestedSigner(&self, signername: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRequestSignByDate(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetRequestSignByDate(&self, datestring: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSigningLocale(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetSigningLocale(&self, place: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSpotLocation(
        &self,
        pageindex: *mut i32,
        pagepartname: windows_core::OutRef<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
        x: *mut f32,
        y: *mut f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSpotLocation(&self, pageindex: i32, x: f32, y: f32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRequestId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetSignature(&self) -> windows_core::Result<IXpsSignature> {
        self.not_implemented()
    }
}

impl IXpsSignatureRequestCollection_Impl for XpsContractMock_Impl {
    fn GetCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetAt(&self, index: u32) -> windows_core::Result<IXpsSignatureRequest> {
        self.not_implemented()
    }
    fn RemoveAt(&self, index: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXpsSigningOptions_Impl for XpsContractMock_Impl {
    fn GetSignatureId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetSignatureId(&self, signatureid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignatureMethod(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetSignatureMethod(
        &self,
        signaturemethod: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDigestMethod(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetDigestMethod(&self, digestmethod: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignaturePartName(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcPartUri> {
        self.not_implemented()
    }
    fn SetSignaturePartName(
        &self,
        signaturepartname: windows_core::Ref<
            '_,
            windows::Win32::Storage::Packaging::Opc::IOpcPartUri,
        >,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPolicy(&self) -> windows_core::Result<XPS_SIGN_POLICY> {
        self.not_implemented()
    }
    fn SetPolicy(&self, policy: XPS_SIGN_POLICY) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSigningTimeFormat(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::OPC_SIGNATURE_TIME_FORMAT>
    {
        self.not_implemented()
    }
    fn SetSigningTimeFormat(
        &self,
        timeformat: windows::Win32::Storage::Packaging::Opc::OPC_SIGNATURE_TIME_FORMAT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCustomObjects(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcSignatureCustomObjectSet>
    {
        self.not_implemented()
    }
    fn GetCustomReferences(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcSignatureReferenceSet>
    {
        self.not_implemented()
    }
    fn GetCertificateSet(
        &self,
    ) -> windows_core::Result<windows::Win32::Storage::Packaging::Opc::IOpcCertificateSet> {
        self.not_implemented()
    }
    fn GetFlags(&self) -> windows_core::Result<XPS_SIGN_FLAGS> {
        self.not_implemented()
    }
    fn SetFlags(&self, flags: XPS_SIGN_FLAGS) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn xps_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(XpsContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IXpsDocumentPackageTarget>();
            let _ = (interface.vtable().GetXpsOMPackageWriter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetXpsOMFactory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetXpsType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsDocumentPackageTarget3D>();
            let _ = (interface.vtable().GetXpsOMPackageWriter3D)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetXpsOMFactory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMBrush>();
            let _ = (interface.vtable().GetOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOpacity)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMCanvas>();
            let _ = (interface.vtable().GetVisuals)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetUseAliasedEdgeMode)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetUseAliasedEdgeMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAccessibilityShortDescription)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAccessibilityShortDescription)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAccessibilityLongDescription)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAccessibilityLongDescription)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDictionary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDictionaryLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDictionaryLocal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetDictionaryResource)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDictionaryResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMColorProfileResource>();
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMColorProfileResourceCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetByPartName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMCoreProperties>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCategory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContentStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCreated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCreated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCreator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCreator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIdentifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIdentifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeywords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeywords)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastModifiedBy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLastModifiedBy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastPrinted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLastPrinted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetModified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRevision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRevision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSubject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMDashCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMDictionary>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetByKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMDocument>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPageReferences)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetPrintTicketResource)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPrintTicketResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentStructureResource)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDocumentStructureResource)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSignatureBlockResources)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMDocumentCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMDocumentSequence>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocuments)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetPrintTicketResource)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPrintTicketResource)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMDocumentStructureResource>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMFontResource>();
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEmbeddingOption)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMFontResourceCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetByPartName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMGeometry>();
            let _ = (interface.vtable().GetFigures)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFillRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFillRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransformLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransformLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMGeometryFigure>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSegmentData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSegmentTypes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSegmentStrokes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSegments)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStartPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIsClosed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsClosed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIsFilled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsFilled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSegmentCount)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSegmentDataCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSegmentStrokePattern)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMGeometryFigureCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMGlyphs>();
            let _ = (interface.vtable().GetUnicodeString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGlyphIndexCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGlyphIndices)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetGlyphMappingCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGlyphMappings)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProhibitedCaretStopCount)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProhibitedCaretStops)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBidiLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIsSideways)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceFontName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetStyleSimulations)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStyleSimulations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOrigin)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetFontRenderingEmSize)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetFontRenderingEmSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFontResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFontResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFontFaceIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFontFaceIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFillBrush)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFillBrushLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFillBrushLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFillBrushLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFillBrushLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGlyphsEditor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMGlyphsEditor>();
            let _ = (interface.vtable().ApplyEdits)(interface.as_raw());
            let _ = (interface.vtable().GetUnicodeString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUnicodeString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGlyphIndexCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGlyphIndices)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetGlyphIndices)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetGlyphMappingCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGlyphMappings)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetGlyphMappings)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProhibitedCaretStopCount)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetProhibitedCaretStops)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProhibitedCaretStops)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBidiLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBidiLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIsSideways)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsSideways)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDeviceFontName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDeviceFontName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMGradientBrush>();
            let _ = (interface.vtable().GetGradientStops)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransformLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransformLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSpreadMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSpreadMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColorInterpolationMode)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetColorInterpolationMode)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMGradientStop>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOffset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetColor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMGradientStopCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMImageBrush>();
            let _ = (interface.vtable().GetImageResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetImageResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColorProfileResource)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetColorProfileResource)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMImageResource>();
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetImageType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMImageResourceCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetByPartName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMLinearGradientBrush>();
            let _ = (interface.vtable().GetStartPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEndPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEndPoint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMMatrixTransform>();
            let _ = (interface.vtable().GetMatrix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMatrix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMNameCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMObjectFactory>();
            let _ = (interface.vtable().CreatePackage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePackageFromFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePackageFromStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateStoryFragmentsResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDocumentStructureResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSignatureBlockResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRemoteDictionaryResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRemoteDictionaryResourceFromStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().CreatePartResources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateDocumentSequence)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDocument)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePageReference)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePageFromStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateCanvas)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateGlyphs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateGeometry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateGeometryFigure)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateMatrixTransform)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSolidColorBrush)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateColorProfileResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateImageBrush)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateVisualBrush)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateImageResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePrintTicketResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateFontResource)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateGradientStop)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateLinearGradientBrush)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRadialGradientBrush)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateCoreProperties)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDictionary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePartUriCollection)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePackageWriterOnFile)(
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
            );
            let _ = (interface.vtable().CreatePackageWriterOnStream)(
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
            let _ = (interface.vtable().CreatePartUri)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateReadOnlyStreamOnFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMObjectFactory1>();
            let _ = (interface.vtable().GetDocumentTypeFromFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDocumentTypeFromStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ConvertHDPhotoToJpegXR)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ConvertJpegXRToHDPhoto)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePackageWriterOnFile1)(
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
            let _ = (interface.vtable().CreatePackageWriterOnStream1)(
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
            let _ = (interface.vtable().CreatePackage1)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePackageFromStream1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePackageFromFile1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePage1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePageFromStream1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRemoteDictionaryResourceFromStream1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMPackage>();
            let _ =
                (interface.vtable().GetDocumentSequence)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDocumentSequence)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCoreProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCoreProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDiscardControlPartName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDiscardControlPartName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetThumbnailResource)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetThumbnailResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteToFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteToStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMPackage1>();
            let _ = (interface.vtable().GetDocumentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteToFile1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteToStream1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMPackageTarget>();
            let _ = (interface.vtable().CreateXpsOMPackageWriter)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMPackageWriter>();
            let _ = (interface.vtable().StartNewDocument)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddPage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().IsClosed)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMPackageWriter3D>();
            let _ = (interface.vtable().AddModelTexture)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetModelPrintTicket)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMPage>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVisuals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPageDimensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPageDimensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContentBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBleedBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBleedBox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetIsHyperlinkTarget)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetIsHyperlinkTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDictionary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDictionaryLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDictionaryLocal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetDictionaryResource)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDictionaryResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Write)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GenerateUnusedLookupKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMPage1>();
            let _ = (interface.vtable().GetDocumentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Write1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMPageReference>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiscardPage)(interface.as_raw());
            let _ = (interface.vtable().IsPageLoaded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAdvisoryPageDimensions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAdvisoryPageDimensions)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStoryFragmentsResource)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStoryFragmentsResource)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetPrintTicketResource)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPrintTicketResource)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetThumbnailResource)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetThumbnailResource)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CollectLinkTargets)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CollectPartResources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasRestrictedFonts)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMPageReferenceCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMPart>();
            let _ = (interface.vtable().GetPartName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPartName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMPartResources>();
            let _ = (interface.vtable().GetFontResources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetImageResources)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetColorProfileResources)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRemoteDictionaryResources)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMPartUriCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMPath>();
            let _ = (interface.vtable().GetGeometry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGeometryLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGeometryLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGeometryLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGeometryLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAccessibilityShortDescription)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAccessibilityShortDescription)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAccessibilityLongDescription)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAccessibilityLongDescription)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSnapsToPixels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSnapsToPixels)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStrokeBrush)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetStrokeBrushLocal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStrokeBrushLocal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetStrokeBrushLookup)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStrokeBrushLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStrokeDashes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStrokeDashCap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStrokeDashCap)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetStrokeDashOffset)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStrokeDashOffset)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetStrokeStartLineCap)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStrokeStartLineCap)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetStrokeEndLineCap)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStrokeEndLineCap)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStrokeLineJoin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStrokeLineJoin)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetStrokeMiterLimit)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStrokeMiterLimit)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStrokeThickness)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStrokeThickness)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFillBrush)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFillBrushLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFillBrushLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFillBrushLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFillBrushLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMPrintTicketResource>();
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMRadialGradientBrush>();
            let _ = (interface.vtable().GetCenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCenter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRadiiSizes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRadiiSizes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGradientOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGradientOrigin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMRemoteDictionaryResource>();
            let _ = (interface.vtable().GetDictionary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDictionary)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMRemoteDictionaryResource1>();
            let _ = (interface.vtable().GetDocumentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Write1)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMRemoteDictionaryResourceCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetByPartName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMResource>();
        }
        {
            let interface = object.as_interface::<IXpsOMShareable>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMSignatureBlockResource>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMSignatureBlockResourceCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetByPartName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMSolidColorBrush>();
            let _ = (interface.vtable().GetColor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetColor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMStoryFragmentsResource>();
            let _ = (interface.vtable().GetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContent)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMThumbnailGenerator>();
            let _ = (interface.vtable().GenerateThumbnail)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsOMTileBrush>();
            let _ = (interface.vtable().GetTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransformLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransformLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetViewbox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetViewbox)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetViewport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetViewport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTileMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTileMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMVisual>();
            let _ = (interface.vtable().GetTransform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransformLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransformLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetClipGeometry)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetClipGeometryLocal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetClipGeometryLocal)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetClipGeometryLookup)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetClipGeometryLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOpacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOpacity)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetOpacityMaskBrush)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetOpacityMaskBrushLocal)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOpacityMaskBrushLocal)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetOpacityMaskBrushLookup)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOpacityMaskBrushLookup)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetIsHyperlinkTarget)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetIsHyperlinkTarget)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHyperlinkNavigateUri)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetHyperlinkNavigateUri)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLanguage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMVisualBrush>();
            let _ = (interface.vtable().GetVisual)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVisualLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVisualLocal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVisualLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVisualLookup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsOMVisualCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InsertAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Append)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsSignature>();
            let _ = (interface.vtable().GetSignatureId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignatureValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificateEnumerator)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSigningTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSigningTimeFormat)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSignaturePartName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Verify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCustomObjectEnumerator)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCustomReferenceEnumerator)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSignatureXml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSignatureXml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsSignatureBlock>();
            let _ = (interface.vtable().GetRequests)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPartName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentIndex)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDocumentName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IXpsSignatureBlockCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsSignatureCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsSignatureManager>();
            let _ = (interface.vtable().LoadPackageFile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadPackageStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Sign)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSignatureOriginPartName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSignatureOriginPartName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSignatures)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddSignatureBlock)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSignatureBlocks)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CreateSigningOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SavePackageToFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SavePackageToStream)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsSignatureRequest>();
            let _ = (interface.vtable().GetIntent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIntent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRequestedSigner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRequestedSigner)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetRequestSignByDate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRequestSignByDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSigningLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSigningLocale)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSpotLocation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSpotLocation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRequestId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignature)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsSignatureRequestCollection>();
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveAt)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXpsSigningOptions>();
            let _ = (interface.vtable().GetSignatureId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignatureId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignatureMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignatureMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDigestMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDigestMethod)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSignaturePartName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSignaturePartName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPolicy)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSigningTimeFormat)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSigningTimeFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCustomObjects)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetCustomReferences)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCertificateSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        551,
        "every cataloged XPS COM method vtable slot was dispatched"
    );
}
