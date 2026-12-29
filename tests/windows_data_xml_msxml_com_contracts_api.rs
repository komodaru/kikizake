#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Data::Xml::MsXml::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IMXAttributes,
    IDispatch,
    IMXNamespaceManager,
    IMXNamespacePrefixes,
    IMXReaderControl,
    IMXSchemaDeclHandler,
    IMXWriter,
    IMXXMLFilter,
    ISAXAttributes,
    ISAXContentHandler,
    ISAXDTDHandler,
    ISAXDeclHandler,
    ISAXEntityResolver,
    ISAXErrorHandler,
    ISAXLexicalHandler,
    ISAXLocator,
    ISAXXMLFilter,
    ISAXXMLReader,
    ISchema,
    ISchemaItem,
    ISchemaAny,
    ISchemaParticle,
    ISchemaAttribute,
    ISchemaAttributeGroup,
    ISchemaComplexType,
    ISchemaType,
    ISchemaElement,
    ISchemaIdentityConstraint,
    ISchemaItemCollection,
    ISchemaModelGroup,
    ISchemaNotation,
    ISchemaStringCollection,
    IServerXMLHTTPRequest,
    IXMLHTTPRequest,
    IServerXMLHTTPRequest2,
    IVBMXNamespaceManager,
    IVBSAXAttributes,
    IVBSAXContentHandler,
    IVBSAXDTDHandler,
    IVBSAXDeclHandler,
    IVBSAXEntityResolver,
    IVBSAXErrorHandler,
    IVBSAXLexicalHandler,
    IVBSAXLocator,
    IVBSAXXMLFilter,
    IVBSAXXMLReader,
    IXMLAttribute,
    IXMLDOMAttribute,
    IXMLDOMNode,
    IXMLDOMCharacterData,
    IXMLDOMDocument,
    IXMLDOMDocument2,
    IXMLDOMDocument3,
    IXMLDOMDocumentType,
    IXMLDOMElement,
    IXMLDOMEntity,
    IXMLDOMImplementation,
    IXMLDOMNamedNodeMap,
    IXMLDOMNodeList,
    IXMLDOMNotation,
    IXMLDOMParseError,
    IXMLDOMParseError2,
    IXMLDOMParseErrorCollection,
    IXMLDOMProcessingInstruction,
    IXMLDOMSchemaCollection,
    IXMLDOMSchemaCollection2,
    IXMLDOMSelection,
    IXMLDOMText,
    IXMLDSOControl,
    IXMLDocument,
    IXMLDocument2,
    IXMLElement,
    IXMLElement2,
    IXMLElementCollection,
    IXMLError,
    IXMLHTTPRequest2,
    IXMLHTTPRequest2Callback,
    IXMLHTTPRequest3,
    IXMLHTTPRequest3Callback,
    IXSLProcessor,
    IXSLTemplate,
    IXTLRuntime
)]
#[derive(Default)]
struct MsXmlContractMock {
    invocations: AtomicUsize,
}

impl MsXmlContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(MsXmlContractMock_Impl);

impl IMXAttributes_Impl for MsXmlContractMock_Impl {
    fn addAttribute(&self, struri: &windows_core::BSTR, strlocalname: &windows_core::BSTR, strqname: &windows_core::BSTR, strtype: &windows_core::BSTR, strvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addAttributeFromIndex(&self, varatts: &windows::Win32::System::Variant::VARIANT, nindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn removeAttribute(&self, nindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setAttribute(&self, nindex: i32, struri: &windows_core::BSTR, strlocalname: &windows_core::BSTR, strqname: &windows_core::BSTR, strtype: &windows_core::BSTR, strvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setAttributes(&self, varatts: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setLocalName(&self, nindex: i32, strlocalname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setQName(&self, nindex: i32, strqname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setType(&self, nindex: i32, strtype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setURI(&self, nindex: i32, struri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setValue(&self, nindex: i32, strvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMXNamespaceManager_Impl for MsXmlContractMock_Impl {
    fn putAllowOverride(&self, foverride: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getAllowOverride(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn pushContext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn pushNodeContext(&self, contextnode: windows_core::Ref<'_, IXMLDOMNode>, fdeep: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn popContext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn declarePrefix(&self, prefix: &windows_core::PCWSTR, namespaceuri: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getDeclaredPrefix(&self, nindex: i32, pwchprefix: windows_core::PWSTR, pcchprefix: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getPrefix(&self, pwsznamespaceuri: &windows_core::PCWSTR, nindex: i32, pwchprefix: windows_core::PWSTR, pcchprefix: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getURI(&self, pwchprefix: &windows_core::PCWSTR, pcontextnode: windows_core::Ref<'_, IXMLDOMNode>, pwchuri: windows_core::PWSTR, pcchuri: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMXNamespacePrefixes_Impl for MsXmlContractMock_Impl {
    fn get_item(&self, index: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IMXReaderControl_Impl for MsXmlContractMock_Impl {
    fn abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn suspend(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMXSchemaDeclHandler_Impl for MsXmlContractMock_Impl {
    fn schemaElementDecl(&self, oschemaelement: windows_core::Ref<'_, ISchemaElement>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMXWriter_Impl for MsXmlContractMock_Impl {
    fn Setoutput(&self, vardestination: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn output(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Setencoding(&self, strencoding: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn encoding(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetbyteOrderMark(&self, fwritebyteordermark: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn byteOrderMark(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Setindent(&self, findentmode: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn indent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Setstandalone(&self, fvalue: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn standalone(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetomitXMLDeclaration(&self, fvalue: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn omitXMLDeclaration(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Setversion(&self, strversion: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn version(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetdisableOutputEscaping(&self, fvalue: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn disableOutputEscaping(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn flush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IMXXMLFilter_Impl for MsXmlContractMock_Impl {
    fn getFeature(&self, strname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn putFeature(&self, strname: &windows_core::BSTR, fvalue: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProperty(&self, strname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn putProperty(&self, strname: &windows_core::BSTR, varvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn entityResolver(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn putref_entityResolver(&self, oresolver: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn contentHandler(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn putref_contentHandler(&self, ohandler: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn dtdHandler(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn putref_dtdHandler(&self, ohandler: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn errorHandler(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn putref_errorHandler(&self, ohandler: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISAXAttributes_Impl for MsXmlContractMock_Impl {
    fn getLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getURI(&self, nindex: i32, ppwchuri: *mut *mut u16, pcchuri: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getLocalName(&self, nindex: i32, ppwchlocalname: *mut *mut u16, pcchlocalname: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getQName(&self, nindex: i32, ppwchqname: *mut *mut u16, pcchqname: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getName(&self, nindex: i32, ppwchuri: *mut *mut u16, pcchuri: *mut i32, ppwchlocalname: *mut *mut u16, pcchlocalname: *mut i32, ppwchqname: *mut *mut u16, pcchqname: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getIndexFromName(&self, pwchuri: &windows_core::PCWSTR, cchuri: i32, pwchlocalname: &windows_core::PCWSTR, cchlocalname: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getIndexFromQName(&self, pwchqname: &windows_core::PCWSTR, cchqname: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getType(&self, nindex: i32, ppwchtype: *mut *mut u16, pcchtype: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getTypeFromName(&self, pwchuri: &windows_core::PCWSTR, cchuri: i32, pwchlocalname: &windows_core::PCWSTR, cchlocalname: i32, ppwchtype: *mut *mut u16, pcchtype: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getTypeFromQName(&self, pwchqname: &windows_core::PCWSTR, cchqname: i32, ppwchtype: *mut *mut u16, pcchtype: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getValue(&self, nindex: i32, ppwchvalue: *mut *mut u16, pcchvalue: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getValueFromName(&self, pwchuri: &windows_core::PCWSTR, cchuri: i32, pwchlocalname: &windows_core::PCWSTR, cchlocalname: i32, ppwchvalue: *mut *mut u16, pcchvalue: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getValueFromQName(&self, pwchqname: &windows_core::PCWSTR, cchqname: i32, ppwchvalue: *mut *mut u16, pcchvalue: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISAXContentHandler_Impl for MsXmlContractMock_Impl {
    fn putDocumentLocator(&self, plocator: windows_core::Ref<'_, ISAXLocator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startDocument(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endDocument(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startPrefixMapping(&self, pwchprefix: &windows_core::PCWSTR, cchprefix: i32, pwchuri: &windows_core::PCWSTR, cchuri: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endPrefixMapping(&self, pwchprefix: &windows_core::PCWSTR, cchprefix: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startElement(&self, pwchnamespaceuri: &windows_core::PCWSTR, cchnamespaceuri: i32, pwchlocalname: &windows_core::PCWSTR, cchlocalname: i32, pwchqname: &windows_core::PCWSTR, cchqname: i32, pattributes: windows_core::Ref<'_, ISAXAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endElement(&self, pwchnamespaceuri: &windows_core::PCWSTR, cchnamespaceuri: i32, pwchlocalname: &windows_core::PCWSTR, cchlocalname: i32, pwchqname: &windows_core::PCWSTR, cchqname: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn characters(&self, pwchchars: &windows_core::PCWSTR, cchchars: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ignorableWhitespace(&self, pwchchars: &windows_core::PCWSTR, cchchars: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn processingInstruction(&self, pwchtarget: &windows_core::PCWSTR, cchtarget: i32, pwchdata: &windows_core::PCWSTR, cchdata: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn skippedEntity(&self, pwchname: &windows_core::PCWSTR, cchname: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISAXDTDHandler_Impl for MsXmlContractMock_Impl {
    fn notationDecl(&self, pwchname: &windows_core::PCWSTR, cchname: i32, pwchpublicid: &windows_core::PCWSTR, cchpublicid: i32, pwchsystemid: &windows_core::PCWSTR, cchsystemid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn unparsedEntityDecl(&self, pwchname: &windows_core::PCWSTR, cchname: i32, pwchpublicid: &windows_core::PCWSTR, cchpublicid: i32, pwchsystemid: &windows_core::PCWSTR, cchsystemid: i32, pwchnotationname: &windows_core::PCWSTR, cchnotationname: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISAXDeclHandler_Impl for MsXmlContractMock_Impl {
    fn elementDecl(&self, pwchname: &windows_core::PCWSTR, cchname: i32, pwchmodel: &windows_core::PCWSTR, cchmodel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn attributeDecl(&self, pwchelementname: &windows_core::PCWSTR, cchelementname: i32, pwchattributename: &windows_core::PCWSTR, cchattributename: i32, pwchtype: &windows_core::PCWSTR, cchtype: i32, pwchvaluedefault: &windows_core::PCWSTR, cchvaluedefault: i32, pwchvalue: &windows_core::PCWSTR, cchvalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn internalEntityDecl(&self, pwchname: &windows_core::PCWSTR, cchname: i32, pwchvalue: &windows_core::PCWSTR, cchvalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn externalEntityDecl(&self, pwchname: &windows_core::PCWSTR, cchname: i32, pwchpublicid: &windows_core::PCWSTR, cchpublicid: i32, pwchsystemid: &windows_core::PCWSTR, cchsystemid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISAXEntityResolver_Impl for MsXmlContractMock_Impl {
    fn resolveEntity(&self, pwchpublicid: &windows_core::PCWSTR, pwchsystemid: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISAXErrorHandler_Impl for MsXmlContractMock_Impl {
    fn error(&self, plocator: windows_core::Ref<'_, ISAXLocator>, pwcherrormessage: &windows_core::PCWSTR, hrerrorcode: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn fatalError(&self, plocator: windows_core::Ref<'_, ISAXLocator>, pwcherrormessage: &windows_core::PCWSTR, hrerrorcode: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ignorableWarning(&self, plocator: windows_core::Ref<'_, ISAXLocator>, pwcherrormessage: &windows_core::PCWSTR, hrerrorcode: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISAXLexicalHandler_Impl for MsXmlContractMock_Impl {
    fn startDTD(&self, pwchname: &windows_core::PCWSTR, cchname: i32, pwchpublicid: &windows_core::PCWSTR, cchpublicid: i32, pwchsystemid: &windows_core::PCWSTR, cchsystemid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endDTD(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startEntity(&self, pwchname: &windows_core::PCWSTR, cchname: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endEntity(&self, pwchname: &windows_core::PCWSTR, cchname: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startCDATA(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endCDATA(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn comment(&self, pwchchars: &windows_core::PCWSTR, cchchars: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISAXLocator_Impl for MsXmlContractMock_Impl {
    fn getColumnNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getLineNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getPublicId(&self) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn getSystemId(&self) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
}

impl ISAXXMLFilter_Impl for MsXmlContractMock_Impl {
    fn getParent(&self) -> windows_core::Result<ISAXXMLReader> {
        self.not_implemented()
    }
    fn putParent(&self, preader: windows_core::Ref<'_, ISAXXMLReader>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISAXXMLReader_Impl for MsXmlContractMock_Impl {
    fn getFeature(&self, pwchname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn putFeature(&self, pwchname: &windows_core::PCWSTR, vfvalue: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProperty(&self, pwchname: &windows_core::PCWSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn putProperty(&self, pwchname: &windows_core::PCWSTR, varvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getEntityResolver(&self) -> windows_core::Result<ISAXEntityResolver> {
        self.not_implemented()
    }
    fn putEntityResolver(&self, presolver: windows_core::Ref<'_, ISAXEntityResolver>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getContentHandler(&self) -> windows_core::Result<ISAXContentHandler> {
        self.not_implemented()
    }
    fn putContentHandler(&self, phandler: windows_core::Ref<'_, ISAXContentHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getDTDHandler(&self) -> windows_core::Result<ISAXDTDHandler> {
        self.not_implemented()
    }
    fn putDTDHandler(&self, phandler: windows_core::Ref<'_, ISAXDTDHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getErrorHandler(&self) -> windows_core::Result<ISAXErrorHandler> {
        self.not_implemented()
    }
    fn putErrorHandler(&self, phandler: windows_core::Ref<'_, ISAXErrorHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getBaseURL(&self) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn putBaseURL(&self, pwchbaseurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getSecureBaseURL(&self) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn putSecureBaseURL(&self, pwchsecurebaseurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn parse(&self, varinput: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn parseURL(&self, pwchurl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISchema_Impl for MsXmlContractMock_Impl {
    fn targetNamespace(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn version(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn types(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
    fn elements(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
    fn attributes(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
    fn attributeGroups(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
    fn modelGroups(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
    fn notations(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
    fn schemaLocations(&self) -> windows_core::Result<ISchemaStringCollection> {
        self.not_implemented()
    }
}

impl ISchemaItem_Impl for MsXmlContractMock_Impl {
    fn name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn namespaceURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn schema(&self) -> windows_core::Result<ISchema> {
        self.not_implemented()
    }
    fn id(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn itemType(&self) -> windows_core::Result<SOMITEMTYPE> {
        self.not_implemented()
    }
    fn unhandledAttributes(&self) -> windows_core::Result<IVBSAXAttributes> {
        self.not_implemented()
    }
    fn writeAnnotation(&self, annotationsink: windows_core::Ref<'_, windows_core::IUnknown>) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ISchemaAny_Impl for MsXmlContractMock_Impl {
    fn namespaces(&self) -> windows_core::Result<ISchemaStringCollection> {
        self.not_implemented()
    }
    fn processContents(&self) -> windows_core::Result<SCHEMAPROCESSCONTENTS> {
        self.not_implemented()
    }
}

impl ISchemaParticle_Impl for MsXmlContractMock_Impl {
    fn minOccurs(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn maxOccurs(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ISchemaAttribute_Impl for MsXmlContractMock_Impl {
    fn r#type(&self) -> windows_core::Result<ISchemaType> {
        self.not_implemented()
    }
    fn scope(&self) -> windows_core::Result<ISchemaComplexType> {
        self.not_implemented()
    }
    fn defaultValue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn fixedValue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn r#use(&self) -> windows_core::Result<SCHEMAUSE> {
        self.not_implemented()
    }
    fn isReference(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ISchemaAttributeGroup_Impl for MsXmlContractMock_Impl {
    fn anyAttribute(&self) -> windows_core::Result<ISchemaAny> {
        self.not_implemented()
    }
    fn attributes(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
}

impl ISchemaComplexType_Impl for MsXmlContractMock_Impl {
    fn isAbstract(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn anyAttribute(&self) -> windows_core::Result<ISchemaAny> {
        self.not_implemented()
    }
    fn attributes(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
    fn contentType(&self) -> windows_core::Result<SCHEMACONTENTTYPE> {
        self.not_implemented()
    }
    fn contentModel(&self) -> windows_core::Result<ISchemaModelGroup> {
        self.not_implemented()
    }
    fn prohibitedSubstitutions(&self) -> windows_core::Result<SCHEMADERIVATIONMETHOD> {
        self.not_implemented()
    }
}

impl ISchemaType_Impl for MsXmlContractMock_Impl {
    fn baseTypes(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
    fn r#final(&self) -> windows_core::Result<SCHEMADERIVATIONMETHOD> {
        self.not_implemented()
    }
    fn variety(&self) -> windows_core::Result<SCHEMATYPEVARIETY> {
        self.not_implemented()
    }
    fn derivedBy(&self) -> windows_core::Result<SCHEMADERIVATIONMETHOD> {
        self.not_implemented()
    }
    fn isValid(&self, data: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn minExclusive(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn minInclusive(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn maxExclusive(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn maxInclusive(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn totalDigits(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn fractionDigits(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn length(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn minLength(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn maxLength(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn enumeration(&self) -> windows_core::Result<ISchemaStringCollection> {
        self.not_implemented()
    }
    fn whitespace(&self) -> windows_core::Result<SCHEMAWHITESPACE> {
        self.not_implemented()
    }
    fn patterns(&self) -> windows_core::Result<ISchemaStringCollection> {
        self.not_implemented()
    }
}

impl ISchemaElement_Impl for MsXmlContractMock_Impl {
    fn r#type(&self) -> windows_core::Result<ISchemaType> {
        self.not_implemented()
    }
    fn scope(&self) -> windows_core::Result<ISchemaComplexType> {
        self.not_implemented()
    }
    fn defaultValue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn fixedValue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn isNillable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn identityConstraints(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
    fn substitutionGroup(&self) -> windows_core::Result<ISchemaElement> {
        self.not_implemented()
    }
    fn substitutionGroupExclusions(&self) -> windows_core::Result<SCHEMADERIVATIONMETHOD> {
        self.not_implemented()
    }
    fn disallowedSubstitutions(&self) -> windows_core::Result<SCHEMADERIVATIONMETHOD> {
        self.not_implemented()
    }
    fn isAbstract(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn isReference(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ISchemaIdentityConstraint_Impl for MsXmlContractMock_Impl {
    fn selector(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn fields(&self) -> windows_core::Result<ISchemaStringCollection> {
        self.not_implemented()
    }
    fn referencedKey(&self) -> windows_core::Result<ISchemaIdentityConstraint> {
        self.not_implemented()
    }
}

impl ISchemaItemCollection_Impl for MsXmlContractMock_Impl {
    fn get_item(&self, index: i32) -> windows_core::Result<ISchemaItem> {
        self.not_implemented()
    }
    fn itemByName(&self, name: &windows_core::BSTR) -> windows_core::Result<ISchemaItem> {
        self.not_implemented()
    }
    fn itemByQName(&self, name: &windows_core::BSTR, namespaceuri: &windows_core::BSTR) -> windows_core::Result<ISchemaItem> {
        self.not_implemented()
    }
    fn length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl ISchemaModelGroup_Impl for MsXmlContractMock_Impl {
    fn particles(&self) -> windows_core::Result<ISchemaItemCollection> {
        self.not_implemented()
    }
}

impl ISchemaNotation_Impl for MsXmlContractMock_Impl {
    fn systemIdentifier(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn publicIdentifier(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ISchemaStringCollection_Impl for MsXmlContractMock_Impl {
    fn get_item(&self, index: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IServerXMLHTTPRequest_Impl for MsXmlContractMock_Impl {
    fn setTimeouts(&self, resolvetimeout: i32, connecttimeout: i32, sendtimeout: i32, receivetimeout: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn waitForResponse(&self, timeoutinseconds: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn getOption(&self, option: SERVERXMLHTTP_OPTION) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn setOption(&self, option: SERVERXMLHTTP_OPTION, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLHTTPRequest_Impl for MsXmlContractMock_Impl {
    fn open(&self, bstrmethod: &windows_core::BSTR, bstrurl: &windows_core::BSTR, varasync: &windows::Win32::System::Variant::VARIANT, bstruser: &windows::Win32::System::Variant::VARIANT, bstrpassword: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setRequestHeader(&self, bstrheader: &windows_core::BSTR, bstrvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getResponseHeader(&self, bstrheader: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getAllResponseHeaders(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn send(&self, varbody: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn status(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn statusText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn responseXML(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn responseText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn responseBody(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn responseStream(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn readyState(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Setonreadystatechange(&self, preadystatesink: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IServerXMLHTTPRequest2_Impl for MsXmlContractMock_Impl {
    fn setProxy(&self, proxysetting: SXH_PROXY_SETTING, varproxyserver: &windows::Win32::System::Variant::VARIANT, varbypasslist: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setProxyCredentials(&self, bstrusername: &windows_core::BSTR, bstrpassword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVBMXNamespaceManager_Impl for MsXmlContractMock_Impl {
    fn SetallowOverride(&self, foverride: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn allowOverride(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn pushContext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn pushNodeContext(&self, contextnode: windows_core::Ref<'_, IXMLDOMNode>, fdeep: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn popContext(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn declarePrefix(&self, prefix: &windows_core::BSTR, namespaceuri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getDeclaredPrefixes(&self) -> windows_core::Result<IMXNamespacePrefixes> {
        self.not_implemented()
    }
    fn getPrefixes(&self, namespaceuri: &windows_core::BSTR) -> windows_core::Result<IMXNamespacePrefixes> {
        self.not_implemented()
    }
    fn getURI(&self, prefix: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn getURIFromNode(&self, strprefix: &windows_core::BSTR, contextnode: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IVBSAXAttributes_Impl for MsXmlContractMock_Impl {
    fn length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getURI(&self, nindex: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getLocalName(&self, nindex: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getQName(&self, nindex: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getIndexFromName(&self, struri: &windows_core::BSTR, strlocalname: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getIndexFromQName(&self, strqname: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getType(&self, nindex: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getTypeFromName(&self, struri: &windows_core::BSTR, strlocalname: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getTypeFromQName(&self, strqname: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getValue(&self, nindex: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getValueFromName(&self, struri: &windows_core::BSTR, strlocalname: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getValueFromQName(&self, strqname: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IVBSAXContentHandler_Impl for MsXmlContractMock_Impl {
    fn putref_documentLocator(&self, olocator: windows_core::Ref<'_, IVBSAXLocator>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startDocument(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endDocument(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startPrefixMapping(&self, strprefix: *mut windows_core::BSTR, struri: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endPrefixMapping(&self, strprefix: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startElement(&self, strnamespaceuri: *mut windows_core::BSTR, strlocalname: *mut windows_core::BSTR, strqname: *mut windows_core::BSTR, oattributes: windows_core::Ref<'_, IVBSAXAttributes>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endElement(&self, strnamespaceuri: *mut windows_core::BSTR, strlocalname: *mut windows_core::BSTR, strqname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn characters(&self, strchars: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ignorableWhitespace(&self, strchars: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn processingInstruction(&self, strtarget: *mut windows_core::BSTR, strdata: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn skippedEntity(&self, strname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVBSAXDTDHandler_Impl for MsXmlContractMock_Impl {
    fn notationDecl(&self, strname: *mut windows_core::BSTR, strpublicid: *mut windows_core::BSTR, strsystemid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn unparsedEntityDecl(&self, strname: *mut windows_core::BSTR, strpublicid: *mut windows_core::BSTR, strsystemid: *mut windows_core::BSTR, strnotationname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVBSAXDeclHandler_Impl for MsXmlContractMock_Impl {
    fn elementDecl(&self, strname: *mut windows_core::BSTR, strmodel: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn attributeDecl(&self, strelementname: *mut windows_core::BSTR, strattributename: *mut windows_core::BSTR, strtype: *mut windows_core::BSTR, strvaluedefault: *mut windows_core::BSTR, strvalue: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn internalEntityDecl(&self, strname: *mut windows_core::BSTR, strvalue: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn externalEntityDecl(&self, strname: *mut windows_core::BSTR, strpublicid: *mut windows_core::BSTR, strsystemid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVBSAXEntityResolver_Impl for MsXmlContractMock_Impl {
    fn resolveEntity(&self, strpublicid: *mut windows_core::BSTR, strsystemid: *mut windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IVBSAXErrorHandler_Impl for MsXmlContractMock_Impl {
    fn error(&self, olocator: windows_core::Ref<'_, IVBSAXLocator>, strerrormessage: *mut windows_core::BSTR, nerrorcode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn fatalError(&self, olocator: windows_core::Ref<'_, IVBSAXLocator>, strerrormessage: *mut windows_core::BSTR, nerrorcode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ignorableWarning(&self, olocator: windows_core::Ref<'_, IVBSAXLocator>, strerrormessage: *mut windows_core::BSTR, nerrorcode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVBSAXLexicalHandler_Impl for MsXmlContractMock_Impl {
    fn startDTD(&self, strname: *mut windows_core::BSTR, strpublicid: *mut windows_core::BSTR, strsystemid: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endDTD(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startEntity(&self, strname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endEntity(&self, strname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startCDATA(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn endCDATA(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn comment(&self, strchars: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVBSAXLocator_Impl for MsXmlContractMock_Impl {
    fn columnNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn lineNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn publicId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn systemId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IVBSAXXMLFilter_Impl for MsXmlContractMock_Impl {
    fn parent(&self) -> windows_core::Result<IVBSAXXMLReader> {
        self.not_implemented()
    }
    fn putref_parent(&self, oreader: windows_core::Ref<'_, IVBSAXXMLReader>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IVBSAXXMLReader_Impl for MsXmlContractMock_Impl {
    fn getFeature(&self, strname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn putFeature(&self, strname: &windows_core::BSTR, fvalue: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProperty(&self, strname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn putProperty(&self, strname: &windows_core::BSTR, varvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn entityResolver(&self) -> windows_core::Result<IVBSAXEntityResolver> {
        self.not_implemented()
    }
    fn putref_entityResolver(&self, oresolver: windows_core::Ref<'_, IVBSAXEntityResolver>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn contentHandler(&self) -> windows_core::Result<IVBSAXContentHandler> {
        self.not_implemented()
    }
    fn putref_contentHandler(&self, ohandler: windows_core::Ref<'_, IVBSAXContentHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn dtdHandler(&self) -> windows_core::Result<IVBSAXDTDHandler> {
        self.not_implemented()
    }
    fn putref_dtdHandler(&self, ohandler: windows_core::Ref<'_, IVBSAXDTDHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn errorHandler(&self) -> windows_core::Result<IVBSAXErrorHandler> {
        self.not_implemented()
    }
    fn putref_errorHandler(&self, ohandler: windows_core::Ref<'_, IVBSAXErrorHandler>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn baseURL(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetbaseURL(&self, strbaseurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn secureBaseURL(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetsecureBaseURL(&self, strsecurebaseurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn parse(&self, varinput: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn parseURL(&self, strurl: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLAttribute_Impl for MsXmlContractMock_Impl {
    fn name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn value(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IXMLDOMAttribute_Impl for MsXmlContractMock_Impl {
    fn name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Setvalue(&self, attributevalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLDOMNode_Impl for MsXmlContractMock_Impl {
    fn nodeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn nodeValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetnodeValue(&self, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn nodeType(&self) -> windows_core::Result<DOMNodeType> {
        self.not_implemented()
    }
    fn parentNode(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn childNodes(&self) -> windows_core::Result<IXMLDOMNodeList> {
        self.not_implemented()
    }
    fn firstChild(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn lastChild(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn previousSibling(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn nextSibling(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn attributes(&self) -> windows_core::Result<IXMLDOMNamedNodeMap> {
        self.not_implemented()
    }
    fn insertBefore(&self, newchild: windows_core::Ref<'_, IXMLDOMNode>, refchild: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn replaceChild(&self, newchild: windows_core::Ref<'_, IXMLDOMNode>, oldchild: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn removeChild(&self, childnode: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn appendChild(&self, newchild: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn hasChildNodes(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ownerDocument(&self) -> windows_core::Result<IXMLDOMDocument> {
        self.not_implemented()
    }
    fn cloneNode(&self, deep: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn nodeTypeString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn text(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Settext(&self, text: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn specified(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn definition(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn nodeTypedValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetnodeTypedValue(&self, typedvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn dataType(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetdataType(&self, datatypename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn xml(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn transformNode(&self, stylesheet: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn selectNodes(&self, querystring: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNodeList> {
        self.not_implemented()
    }
    fn selectSingleNode(&self, querystring: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn parsed(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn namespaceURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn prefix(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn baseName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn transformNodeToObject(&self, stylesheet: windows_core::Ref<'_, IXMLDOMNode>, outputobject: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLDOMCharacterData_Impl for MsXmlContractMock_Impl {
    fn data(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Setdata(&self, data: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn substringData(&self, offset: i32, count: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn appendData(&self, data: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn insertData(&self, offset: i32, data: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn deleteData(&self, offset: i32, count: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn replaceData(&self, offset: i32, count: i32, data: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLDOMDocument_Impl for MsXmlContractMock_Impl {
    fn doctype(&self) -> windows_core::Result<IXMLDOMDocumentType> {
        self.not_implemented()
    }
    fn implementation(&self) -> windows_core::Result<IXMLDOMImplementation> {
        self.not_implemented()
    }
    fn documentElement(&self) -> windows_core::Result<IXMLDOMElement> {
        self.not_implemented()
    }
    fn putref_documentElement(&self, domelement: windows_core::Ref<'_, IXMLDOMElement>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn createElement(&self, tagname: &windows_core::BSTR) -> windows_core::Result<IXMLDOMElement> {
        self.not_implemented()
    }
    fn createDocumentFragment(&self) -> windows_core::Result<IXMLDOMDocumentFragment> {
        self.not_implemented()
    }
    fn createTextNode(&self, data: &windows_core::BSTR) -> windows_core::Result<IXMLDOMText> {
        self.not_implemented()
    }
    fn createComment(&self, data: &windows_core::BSTR) -> windows_core::Result<IXMLDOMComment> {
        self.not_implemented()
    }
    fn createCDATASection(&self, data: &windows_core::BSTR) -> windows_core::Result<IXMLDOMCDATASection> {
        self.not_implemented()
    }
    fn createProcessingInstruction(&self, target: &windows_core::BSTR, data: &windows_core::BSTR) -> windows_core::Result<IXMLDOMProcessingInstruction> {
        self.not_implemented()
    }
    fn createAttribute(&self, name: &windows_core::BSTR) -> windows_core::Result<IXMLDOMAttribute> {
        self.not_implemented()
    }
    fn createEntityReference(&self, name: &windows_core::BSTR) -> windows_core::Result<IXMLDOMEntityReference> {
        self.not_implemented()
    }
    fn getElementsByTagName(&self, tagname: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNodeList> {
        self.not_implemented()
    }
    fn createNode(&self, r#type: &windows::Win32::System::Variant::VARIANT, name: &windows_core::BSTR, namespaceuri: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn nodeFromID(&self, idstring: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn load(&self, xmlsource: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn readyState(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn parseError(&self) -> windows_core::Result<IXMLDOMParseError> {
        self.not_implemented()
    }
    fn url(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn r#async(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Setasync(&self, isasync: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn loadXML(&self, bstrxml: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn save(&self, destination: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn validateOnParse(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetvalidateOnParse(&self, isvalidating: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn resolveExternals(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetresolveExternals(&self, isresolving: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn preserveWhiteSpace(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetpreserveWhiteSpace(&self, ispreserving: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setonreadystatechange(&self, readystatechangesink: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setondataavailable(&self, ondataavailablesink: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Setontransformnode(&self, ontransformnodesink: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLDOMDocument2_Impl for MsXmlContractMock_Impl {
    fn namespaces(&self) -> windows_core::Result<IXMLDOMSchemaCollection> {
        self.not_implemented()
    }
    fn schemas(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn putref_schemas(&self, othercollection: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn validate(&self) -> windows_core::Result<IXMLDOMParseError> {
        self.not_implemented()
    }
    fn setProperty(&self, name: &windows_core::BSTR, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProperty(&self, name: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IXMLDOMDocument3_Impl for MsXmlContractMock_Impl {
    fn validateNode(&self, node: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<IXMLDOMParseError> {
        self.not_implemented()
    }
    fn importNode(&self, node: windows_core::Ref<'_, IXMLDOMNode>, deep: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
}

impl IXMLDOMDocumentType_Impl for MsXmlContractMock_Impl {
    fn name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn entities(&self) -> windows_core::Result<IXMLDOMNamedNodeMap> {
        self.not_implemented()
    }
    fn notations(&self) -> windows_core::Result<IXMLDOMNamedNodeMap> {
        self.not_implemented()
    }
}

impl IXMLDOMElement_Impl for MsXmlContractMock_Impl {
    fn tagName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getAttribute(&self, name: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn setAttribute(&self, name: &windows_core::BSTR, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn removeAttribute(&self, name: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getAttributeNode(&self, name: &windows_core::BSTR) -> windows_core::Result<IXMLDOMAttribute> {
        self.not_implemented()
    }
    fn setAttributeNode(&self, domattribute: windows_core::Ref<'_, IXMLDOMAttribute>) -> windows_core::Result<IXMLDOMAttribute> {
        self.not_implemented()
    }
    fn removeAttributeNode(&self, domattribute: windows_core::Ref<'_, IXMLDOMAttribute>) -> windows_core::Result<IXMLDOMAttribute> {
        self.not_implemented()
    }
    fn getElementsByTagName(&self, tagname: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNodeList> {
        self.not_implemented()
    }
    fn normalize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLDOMEntity_Impl for MsXmlContractMock_Impl {
    fn publicId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn systemId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn notationName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IXMLDOMImplementation_Impl for MsXmlContractMock_Impl {
    fn hasFeature(&self, feature: &windows_core::BSTR, version: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IXMLDOMNamedNodeMap_Impl for MsXmlContractMock_Impl {
    fn getNamedItem(&self, name: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn setNamedItem(&self, newitem: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn removeNamedItem(&self, name: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn get_item(&self, index: i32) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn getQualifiedItem(&self, basename: &windows_core::BSTR, namespaceuri: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn removeQualifiedItem(&self, basename: &windows_core::BSTR, namespaceuri: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn nextNode(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IXMLDOMNodeList_Impl for MsXmlContractMock_Impl {
    fn get_item(&self, index: i32) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn nextNode(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IXMLDOMNotation_Impl for MsXmlContractMock_Impl {
    fn publicId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn systemId(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IXMLDOMParseError_Impl for MsXmlContractMock_Impl {
    fn errorCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn url(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn reason(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn srcText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn line(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn linepos(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn filepos(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IXMLDOMParseError2_Impl for MsXmlContractMock_Impl {
    fn errorXPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn allErrors(&self) -> windows_core::Result<IXMLDOMParseErrorCollection> {
        self.not_implemented()
    }
    fn errorParameters(&self, index: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn errorParametersCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IXMLDOMParseErrorCollection_Impl for MsXmlContractMock_Impl {
    fn get_item(&self, index: i32) -> windows_core::Result<IXMLDOMParseError2> {
        self.not_implemented()
    }
    fn length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn next(&self) -> windows_core::Result<IXMLDOMParseError2> {
        self.not_implemented()
    }
    fn reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IXMLDOMProcessingInstruction_Impl for MsXmlContractMock_Impl {
    fn target(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn data(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Setdata(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLDOMSchemaCollection_Impl for MsXmlContractMock_Impl {
    fn add(&self, namespaceuri: &windows_core::BSTR, var: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get(&self, namespaceuri: &windows_core::BSTR) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn remove(&self, namespaceuri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_namespaceURI(&self, index: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn addCollection(&self, othercollection: windows_core::Ref<'_, IXMLDOMSchemaCollection>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IXMLDOMSchemaCollection2_Impl for MsXmlContractMock_Impl {
    fn validate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetvalidateOnLoad(&self, validateonload: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn validateOnLoad(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn getSchema(&self, namespaceuri: &windows_core::BSTR) -> windows_core::Result<ISchema> {
        self.not_implemented()
    }
    fn getDeclaration(&self, node: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<ISchemaItem> {
        self.not_implemented()
    }
}

impl IXMLDOMSelection_Impl for MsXmlContractMock_Impl {
    fn expr(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Setexpr(&self, expression: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn context(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn putref_context(&self, pnode: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn peekNode(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn matches(&self, pnode: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn removeNext(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn removeAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn clone(&self) -> windows_core::Result<IXMLDOMSelection> {
        self.not_implemented()
    }
    fn getProperty(&self, name: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn setProperty(&self, name: &windows_core::BSTR, value: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLDOMText_Impl for MsXmlContractMock_Impl {
    fn splitText(&self, offset: i32) -> windows_core::Result<IXMLDOMText> {
        self.not_implemented()
    }
}

impl IXMLDSOControl_Impl for MsXmlContractMock_Impl {
    fn XMLDocument(&self) -> windows_core::Result<IXMLDOMDocument> {
        self.not_implemented()
    }
    fn SetXMLDocument(&self, ppdoc: windows_core::Ref<'_, IXMLDOMDocument>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn JavaDSOCompatible(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetJavaDSOCompatible(&self, fjavadsocompatible: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn readyState(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IXMLDocument_Impl for MsXmlContractMock_Impl {
    fn root(&self) -> windows_core::Result<IXMLElement> {
        self.not_implemented()
    }
    fn fileSize(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn fileModifiedDate(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn fileUpdatedDate(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn URL(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetURL(&self, p: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn mimeType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn readyState(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn charset(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Setcharset(&self, p: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn version(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn doctype(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn dtdURL(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn createElement(&self, vtype: &windows::Win32::System::Variant::VARIANT, var1: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IXMLElement> {
        self.not_implemented()
    }
}

impl IXMLDocument2_Impl for MsXmlContractMock_Impl {
    fn root(&self) -> windows_core::Result<IXMLElement2> {
        self.not_implemented()
    }
    fn fileSize(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn fileModifiedDate(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn fileUpdatedDate(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn URL(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetURL(&self, p: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn mimeType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn readyState(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn charset(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Setcharset(&self, p: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn version(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn doctype(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn dtdURL(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn createElement(&self, vtype: &windows::Win32::System::Variant::VARIANT, var1: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IXMLElement2> {
        self.not_implemented()
    }
    fn r#async(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Setasync(&self, f: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLElement_Impl for MsXmlContractMock_Impl {
    fn tagName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SettagName(&self, p: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn parent(&self) -> windows_core::Result<IXMLElement> {
        self.not_implemented()
    }
    fn setAttribute(&self, strpropertyname: &windows_core::BSTR, propertyvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getAttribute(&self, strpropertyname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn removeAttribute(&self, strpropertyname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn children(&self) -> windows_core::Result<IXMLElementCollection> {
        self.not_implemented()
    }
    fn r#type(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn text(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Settext(&self, p: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addChild(&self, pchildelem: windows_core::Ref<'_, IXMLElement>, lindex: i32, lreserved: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn removeChild(&self, pchildelem: windows_core::Ref<'_, IXMLElement>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLElement2_Impl for MsXmlContractMock_Impl {
    fn tagName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SettagName(&self, p: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn parent(&self) -> windows_core::Result<IXMLElement2> {
        self.not_implemented()
    }
    fn setAttribute(&self, strpropertyname: &windows_core::BSTR, propertyvalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getAttribute(&self, strpropertyname: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn removeAttribute(&self, strpropertyname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn children(&self) -> windows_core::Result<IXMLElementCollection> {
        self.not_implemented()
    }
    fn r#type(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn text(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Settext(&self, p: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addChild(&self, pchildelem: windows_core::Ref<'_, IXMLElement2>, lindex: i32, lreserved: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn removeChild(&self, pchildelem: windows_core::Ref<'_, IXMLElement2>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn attributes(&self) -> windows_core::Result<IXMLElementCollection> {
        self.not_implemented()
    }
}

impl IXMLElementCollection_Impl for MsXmlContractMock_Impl {
    fn Setlength(&self, v: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _newEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn item(&self, var1: &windows::Win32::System::Variant::VARIANT, var2: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IXMLError_Impl for MsXmlContractMock_Impl {
    fn GetErrorInfo(&self, perrorreturn: *mut XML_ERROR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLHTTPRequest2_Impl for MsXmlContractMock_Impl {
    fn Open(&self, pwszmethod: &windows_core::PCWSTR, pwszurl: &windows_core::PCWSTR, pstatuscallback: windows_core::Ref<'_, IXMLHTTPRequest2Callback>, pwszusername: &windows_core::PCWSTR, pwszpassword: &windows_core::PCWSTR, pwszproxyusername: &windows_core::PCWSTR, pwszproxypassword: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Send(&self, pbody: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>, cbbody: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abort(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCookie(&self, pcookie: *const XHR_COOKIE) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCustomResponseStream(&self, psequentialstream: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProperty(&self, eproperty: XHR_PROPERTY, ullvalue: u64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRequestHeader(&self, pwszheader: &windows_core::PCWSTR, pwszvalue: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllResponseHeaders(&self) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
    fn GetCookie(&self, pwszurl: &windows_core::PCWSTR, pwszname: &windows_core::PCWSTR, dwflags: u32, pccookies: *mut u32, ppcookies: *mut *mut XHR_COOKIE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetResponseHeader(&self, pwszheader: &windows_core::PCWSTR) -> windows_core::Result<*mut u16> {
        self.not_implemented()
    }
}

impl IXMLHTTPRequest2Callback_Impl for MsXmlContractMock_Impl {
    fn OnRedirect(&self, pxhr: windows_core::Ref<'_, IXMLHTTPRequest2>, pwszredirecturl: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnHeadersAvailable(&self, pxhr: windows_core::Ref<'_, IXMLHTTPRequest2>, dwstatus: u32, pwszstatus: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnDataAvailable(&self, pxhr: windows_core::Ref<'_, IXMLHTTPRequest2>, presponsestream: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnResponseReceived(&self, pxhr: windows_core::Ref<'_, IXMLHTTPRequest2>, presponsestream: windows_core::Ref<'_, windows::Win32::System::Com::ISequentialStream>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnError(&self, pxhr: windows_core::Ref<'_, IXMLHTTPRequest2>, hrerror: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLHTTPRequest3_Impl for MsXmlContractMock_Impl {
    fn SetClientCertificate(&self, cbclientcertificatehash: u32, pbclientcertificatehash: *const u8, pwszpin: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXMLHTTPRequest3Callback_Impl for MsXmlContractMock_Impl {
    fn OnServerCertificateReceived(&self, pxhr: windows_core::Ref<'_, IXMLHTTPRequest3>, dwcertificateerrors: u32, cservercertificatechain: u32, rgservercertificatechain: *const XHR_CERT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnClientCertificateRequested(&self, pxhr: windows_core::Ref<'_, IXMLHTTPRequest3>, cissuerlist: u32, rgpwszissuerlist: *const *const u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IXSLProcessor_Impl for MsXmlContractMock_Impl {
    fn Setinput(&self, var: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn input(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn ownerTemplate(&self) -> windows_core::Result<IXSLTemplate> {
        self.not_implemented()
    }
    fn setStartMode(&self, mode: &windows_core::BSTR, namespaceuri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn startMode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn startModeURI(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Setoutput(&self, output: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn output(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn transform(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn readyState(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn addParameter(&self, basename: &windows_core::BSTR, parameter: &windows::Win32::System::Variant::VARIANT, namespaceuri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addObject(&self, obj: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>, namespaceuri: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stylesheet(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
}

impl IXSLTemplate_Impl for MsXmlContractMock_Impl {
    fn putref_stylesheet(&self, stylesheet: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stylesheet(&self) -> windows_core::Result<IXMLDOMNode> {
        self.not_implemented()
    }
    fn createProcessor(&self) -> windows_core::Result<IXSLProcessor> {
        self.not_implemented()
    }
}

impl IXTLRuntime_Impl for MsXmlContractMock_Impl {
    fn uniqueID(&self, pnode: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn depth(&self, pnode: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn childNumber(&self, pnode: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ancestorChildNumber(&self, bstrnodename: &windows_core::BSTR, pnode: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn absoluteChildNumber(&self, pnode: windows_core::Ref<'_, IXMLDOMNode>) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn formatIndex(&self, lindex: i32, bstrformat: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn formatNumber(&self, dblnumber: f64, bstrformat: &windows_core::BSTR) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn formatDate(&self, vardate: &windows::Win32::System::Variant::VARIANT, bstrformat: &windows_core::BSTR, vardestlocale: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn formatTime(&self, vartime: &windows::Win32::System::Variant::VARIANT, bstrformat: &windows_core::BSTR, vardestlocale: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

#[test]
fn msxml_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(MsXmlContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IMXAttributes>();
            let _ = (interface.vtable().addAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().addAttributeFromIndex)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().clear)(interface.as_raw());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setLocalName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setQName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setURI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setValue)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMXNamespaceManager>();
            let _ = (interface.vtable().putAllowOverride)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAllowOverride)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().reset)(interface.as_raw());
            let _ = (interface.vtable().pushContext)(interface.as_raw());
            let _ = (interface.vtable().pushNodeContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().popContext)(interface.as_raw());
            let _ = (interface.vtable().declarePrefix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getDeclaredPrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getPrefix)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getURI)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IMXNamespacePrefixes>();
            let _ = (interface.vtable().get_item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMXReaderControl>();
            let _ = (interface.vtable().abort)(interface.as_raw());
            let _ = (interface.vtable().resume)(interface.as_raw());
            let _ = (interface.vtable().suspend)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMXSchemaDeclHandler>();
            let _ = (interface.vtable().schemaElementDecl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IMXWriter>();
            let _ = (interface.vtable().Setoutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().output)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setencoding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().encoding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbyteOrderMark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().byteOrderMark)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setindent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().indent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setstandalone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().standalone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetomitXMLDeclaration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().omitXMLDeclaration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setversion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdisableOutputEscaping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disableOutputEscaping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().flush)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IMXXMLFilter>();
            let _ = (interface.vtable().getFeature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().putFeature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().putProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().entityResolver)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_entityResolver)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_contentHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dtdHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_dtdHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().errorHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_errorHandler)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISAXAttributes>();
            let _ = (interface.vtable().getLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getURI)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getLocalName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getQName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getIndexFromName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getIndexFromQName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getType)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getTypeFromName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getTypeFromQName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getValueFromName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getValueFromQName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISAXContentHandler>();
            let _ = (interface.vtable().putDocumentLocator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().startDocument)(interface.as_raw());
            let _ = (interface.vtable().endDocument)(interface.as_raw());
            let _ = (interface.vtable().startPrefixMapping)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().endPrefixMapping)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().startElement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().endElement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().characters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ignorableWhitespace)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().processingInstruction)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().skippedEntity)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISAXDTDHandler>();
            let _ = (interface.vtable().notationDecl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().unparsedEntityDecl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISAXDeclHandler>();
            let _ = (interface.vtable().elementDecl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().attributeDecl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().internalEntityDecl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().externalEntityDecl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISAXEntityResolver>();
            let _ = (interface.vtable().resolveEntity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISAXErrorHandler>();
            let _ = (interface.vtable().error)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().fatalError)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ignorableWarning)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISAXLexicalHandler>();
            let _ = (interface.vtable().startDTD)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().endDTD)(interface.as_raw());
            let _ = (interface.vtable().startEntity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().endEntity)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().startCDATA)(interface.as_raw());
            let _ = (interface.vtable().endCDATA)(interface.as_raw());
            let _ = (interface.vtable().comment)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISAXLocator>();
            let _ = (interface.vtable().getColumnNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getLineNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getPublicId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getSystemId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISAXXMLFilter>();
            let _ = (interface.vtable().getParent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putParent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISAXXMLReader>();
            let _ = (interface.vtable().getFeature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().putFeature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().putProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getEntityResolver)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putEntityResolver)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getContentHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putContentHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getDTDHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putDTDHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getErrorHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putErrorHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getBaseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putBaseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getSecureBaseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putSecureBaseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parseURL)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchema>();
            let _ = (interface.vtable().targetNamespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().types)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().elements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attributeGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().modelGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().notations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().schemaLocations)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaItem>();
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().namespaceURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().schema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().itemType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().unhandledAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().writeAnnotation)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaAny>();
            let _ = (interface.vtable().namespaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().processContents)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaParticle>();
            let _ = (interface.vtable().minOccurs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxOccurs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaAttribute>();
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fixedValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#use)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isReference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaAttributeGroup>();
            let _ = (interface.vtable().anyAttribute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attributes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaComplexType>();
            let _ = (interface.vtable().isAbstract)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().anyAttribute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().prohibitedSubstitutions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaType>();
            let _ = (interface.vtable().baseTypes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#final)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().variety)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().derivedBy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isValid)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().minExclusive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().minInclusive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxExclusive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxInclusive)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().totalDigits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fractionDigits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().minLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().maxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().enumeration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().whitespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().patterns)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaElement>();
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().scope)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().defaultValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fixedValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isNillable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().identityConstraints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().substitutionGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().substitutionGroupExclusions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().disallowedSubstitutions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isAbstract)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().isReference)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaIdentityConstraint>();
            let _ = (interface.vtable().selector)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fields)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().referencedKey)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaItemCollection>();
            let _ = (interface.vtable().get_item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().itemByName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().itemByQName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaModelGroup>();
            let _ = (interface.vtable().particles)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaNotation>();
            let _ = (interface.vtable().systemIdentifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().publicIdentifier)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISchemaStringCollection>();
            let _ = (interface.vtable().get_item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServerXMLHTTPRequest>();
            let _ = (interface.vtable().setTimeouts)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().waitForResponse)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getOption)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setOption)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLHTTPRequest>();
            let _ = (interface.vtable().open)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().setRequestHeader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getResponseHeader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getAllResponseHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().send)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().abort)(interface.as_raw());
            let _ = (interface.vtable().status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().statusText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().responseXML)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().responseText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().responseBody)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().responseStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IServerXMLHTTPRequest2>();
            let _ = (interface.vtable().setProxy)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().setProxyCredentials)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBMXNamespaceManager>();
            let _ = (interface.vtable().SetallowOverride)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().allowOverride)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().reset)(interface.as_raw());
            let _ = (interface.vtable().pushContext)(interface.as_raw());
            let _ = (interface.vtable().pushNodeContext)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().popContext)(interface.as_raw());
            let _ = (interface.vtable().declarePrefix)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getDeclaredPrefixes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getPrefixes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getURI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getURIFromNode)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBSAXAttributes>();
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getURI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getLocalName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getQName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getIndexFromName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getIndexFromQName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getType)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getTypeFromName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getTypeFromQName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getValueFromName)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().getValueFromQName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBSAXContentHandler>();
            let _ = (interface.vtable().putref_documentLocator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().startDocument)(interface.as_raw());
            let _ = (interface.vtable().endDocument)(interface.as_raw());
            let _ = (interface.vtable().startPrefixMapping)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().endPrefixMapping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().startElement)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().endElement)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().characters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ignorableWhitespace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().processingInstruction)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().skippedEntity)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBSAXDTDHandler>();
            let _ = (interface.vtable().notationDecl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().unparsedEntityDecl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBSAXDeclHandler>();
            let _ = (interface.vtable().elementDecl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().attributeDecl)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().internalEntityDecl)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().externalEntityDecl)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBSAXEntityResolver>();
            let _ = (interface.vtable().resolveEntity)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBSAXErrorHandler>();
            let _ = (interface.vtable().error)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().fatalError)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().ignorableWarning)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBSAXLexicalHandler>();
            let _ = (interface.vtable().startDTD)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().endDTD)(interface.as_raw());
            let _ = (interface.vtable().startEntity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().endEntity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().startCDATA)(interface.as_raw());
            let _ = (interface.vtable().endCDATA)(interface.as_raw());
            let _ = (interface.vtable().comment)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBSAXLocator>();
            let _ = (interface.vtable().columnNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lineNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().publicId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().systemId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBSAXXMLFilter>();
            let _ = (interface.vtable().parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_parent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IVBSAXXMLReader>();
            let _ = (interface.vtable().getFeature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().putFeature)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().putProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().entityResolver)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_entityResolver)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().contentHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_contentHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dtdHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_dtdHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().errorHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_errorHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetbaseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().secureBaseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetsecureBaseURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parseURL)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLAttribute>();
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMAttribute>();
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setvalue)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMNode>();
            let _ = (interface.vtable().nodeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nodeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnodeValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nodeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parentNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().childNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().firstChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().lastChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().previousSibling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextSibling)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertBefore)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceChild)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().appendChild)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().hasChildNodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ownerDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().cloneNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().nodeTypeString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().specified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().definition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nodeTypedValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetnodeTypedValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dataType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetdataType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().xml)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transformNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().selectNodes)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().selectSingleNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().parsed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().namespaceURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().prefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().baseName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transformNodeToObject)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMCharacterData>();
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdata)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().substringData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().appendData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().insertData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().deleteData)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().replaceData)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMDocument>();
            let _ = (interface.vtable().doctype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().implementation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().documentElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_documentElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createElement)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createDocumentFragment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createTextNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createComment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createCDATASection)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createProcessingInstruction)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().createAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createEntityReference)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getElementsByTagName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().createNode)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().nodeFromID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().load)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parseError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#async)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setasync)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().abort)(interface.as_raw());
            let _ = (interface.vtable().loadXML)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().save)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().validateOnParse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetvalidateOnParse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().resolveExternals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetresolveExternals)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().preserveWhiteSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetpreserveWhiteSpace)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setonreadystatechange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setondataavailable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setontransformnode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMDocument2>();
            let _ = (interface.vtable().namespaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().schemas)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_schemas)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().validate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMDocument3>();
            let _ = (interface.vtable().validateNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().importNode)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMDocumentType>();
            let _ = (interface.vtable().name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().entities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().notations)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMElement>();
            let _ = (interface.vtable().tagName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttributeNode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getElementsByTagName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().normalize)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IXMLDOMEntity>();
            let _ = (interface.vtable().publicId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().systemId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().notationName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMImplementation>();
            let _ = (interface.vtable().hasFeature)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMNamedNodeMap>();
            let _ = (interface.vtable().getNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeNamedItem)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get_item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getQualifiedItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeQualifiedItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().nextNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().reset)(interface.as_raw());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMNodeList>();
            let _ = (interface.vtable().get_item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().nextNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().reset)(interface.as_raw());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMNotation>();
            let _ = (interface.vtable().publicId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().systemId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMParseError>();
            let _ = (interface.vtable().errorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().reason)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().srcText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().line)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().linepos)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().filepos)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMParseError2>();
            let _ = (interface.vtable().errorXPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().allErrors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().errorParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().errorParametersCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMParseErrorCollection>();
            let _ = (interface.vtable().get_item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().reset)(interface.as_raw());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMProcessingInstruction>();
            let _ = (interface.vtable().target)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().data)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setdata)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMSchemaCollection>();
            let _ = (interface.vtable().add)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().get)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_namespaceURI)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().addCollection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMSchemaCollection2>();
            let _ = (interface.vtable().validate)(interface.as_raw());
            let _ = (interface.vtable().SetvalidateOnLoad)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().validateOnLoad)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getSchema)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getDeclaration)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMSelection>();
            let _ = (interface.vtable().expr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setexpr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().context)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().putref_context)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().peekNode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().matches)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().removeAll)(interface.as_raw());
            let _ = (interface.vtable().clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().setProperty)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDOMText>();
            let _ = (interface.vtable().splitText)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDSOControl>();
            let _ = (interface.vtable().XMLDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetXMLDocument)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().JavaDSOCompatible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetJavaDSOCompatible)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDocument>();
            let _ = (interface.vtable().root)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileModifiedDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileUpdatedDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().URL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().charset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().doctype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dtdURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createElement)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLDocument2>();
            let _ = (interface.vtable().root)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileSize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileModifiedDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().fileUpdatedDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().URL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().mimeType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().charset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setcharset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().doctype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().dtdURL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createElement)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().r#async)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setasync)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLElement>();
            let _ = (interface.vtable().tagName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettagName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().children)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addChild)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeChild)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLElement2>();
            let _ = (interface.vtable().tagName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SettagName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().getAttribute)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().removeAttribute)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().children)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().r#type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Settext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addChild)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().removeChild)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().attributes)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLElementCollection>();
            let _ = (interface.vtable().Setlength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._newEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().item)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLError>();
            let _ = (interface.vtable().GetErrorInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLHTTPRequest2>();
            let _ = (interface.vtable().Open)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Send)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Abort)(interface.as_raw());
            let _ = (interface.vtable().SetCookie)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetCustomResponseStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().SetRequestHeader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetAllResponseHeaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCookie)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetResponseHeader)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLHTTPRequest2Callback>();
            let _ = (interface.vtable().OnRedirect)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnHeadersAvailable)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnDataAvailable)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnResponseReceived)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OnError)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLHTTPRequest3>();
            let _ = (interface.vtable().SetClientCertificate)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXMLHTTPRequest3Callback>();
            let _ = (interface.vtable().OnServerCertificateReceived)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OnClientCertificateRequested)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IXSLProcessor>();
            let _ = (interface.vtable().Setinput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().input)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ownerTemplate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().setStartMode)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().startMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().startModeURI)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Setoutput)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().output)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().transform)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().reset)(interface.as_raw());
            let _ = (interface.vtable().readyState)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addParameter)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().addObject)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().stylesheet)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXSLTemplate>();
            let _ = (interface.vtable().putref_stylesheet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().stylesheet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createProcessor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IXTLRuntime>();
            let _ = (interface.vtable().uniqueID)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().depth)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().childNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ancestorChildNumber)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().absoluteChildNumber)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().formatIndex)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().formatNumber)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().formatDate)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().formatTime)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        572,
        "every cataloged Windows.Win32.Data.Xml.MsXml COM method and required base vtable slot was dispatched"
    );
}
