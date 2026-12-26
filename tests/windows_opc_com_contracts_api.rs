#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Storage::Packaging::Opc::*;
use windows::Win32::System::Com::{IUri, IUri_Impl, Uri_PROPERTY};
use windows_core::{ComObject, Interface, implement};

#[implement(
    IUri,
    IOpcCertificateEnumerator,
    IOpcCertificateSet,
    IOpcDigitalSignature,
    IOpcDigitalSignatureEnumerator,
    IOpcDigitalSignatureManager,
    IOpcFactory,
    IOpcPackage,
    IOpcPart,
    IOpcPartEnumerator,
    IOpcPartSet,
    IOpcPartUri,
    IOpcRelationship,
    IOpcRelationshipEnumerator,
    IOpcRelationshipSelector,
    IOpcRelationshipSelectorEnumerator,
    IOpcRelationshipSelectorSet,
    IOpcRelationshipSet,
    IOpcSignatureCustomObject,
    IOpcSignatureCustomObjectEnumerator,
    IOpcSignatureCustomObjectSet,
    IOpcSignaturePartReference,
    IOpcSignaturePartReferenceEnumerator,
    IOpcSignaturePartReferenceSet,
    IOpcSignatureReference,
    IOpcSignatureReferenceEnumerator,
    IOpcSignatureReferenceSet,
    IOpcSignatureRelationshipReference,
    IOpcSignatureRelationshipReferenceEnumerator,
    IOpcSignatureRelationshipReferenceSet,
    IOpcSigningOptions,
    IOpcUri
)]
#[derive(Default)]
struct OpcContractMock {
    invocations: AtomicUsize,
}

impl OpcContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IUri_Impl for OpcContractMock_Impl {
    fn GetPropertyBSTR(
        &self,
        uriprop: Uri_PROPERTY,
        pbstrproperty: *mut windows_core::BSTR,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyLength(
        &self,
        uriprop: Uri_PROPERTY,
        pcchproperty: *mut u32,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyDWORD(
        &self,
        uriprop: Uri_PROPERTY,
        pdwproperty: *mut u32,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HasProperty(&self, uriprop: Uri_PROPERTY) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetAbsoluteUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetAuthority(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDisplayUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDomain(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetExtension(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetFragment(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetHost(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPassword(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPathAndQuery(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetQuery(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRawUri(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSchemeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetUserInfo(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetUserName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetHostType(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetPort(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetScheme(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetZone(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetProperties(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsEqual(
        &self,
        puri: windows_core::Ref<'_, IUri>,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IOpcCertificateEnumerator_Impl for OpcContractMock_Impl {
    fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn MovePrevious(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCurrent(
        &self,
    ) -> windows_core::Result<*mut windows::Win32::Security::Cryptography::CERT_CONTEXT> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IOpcCertificateEnumerator> {
        self.not_implemented()
    }
}

impl IOpcCertificateSet_Impl for OpcContractMock_Impl {
    fn Add(
        &self,
        certificate: *const windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(
        &self,
        certificate: *const windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumerator(&self) -> windows_core::Result<IOpcCertificateEnumerator> {
        self.not_implemented()
    }
}

impl IOpcDigitalSignature_Impl for OpcContractMock_Impl {
    fn GetNamespaces(
        &self,
        prefixes: *mut *mut windows_core::PWSTR,
        namespaces: *mut *mut windows_core::PWSTR,
        count: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignatureId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetSignaturePartName(&self) -> windows_core::Result<IOpcPartUri> {
        self.not_implemented()
    }
    fn GetSignatureMethod(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetCanonicalizationMethod(&self) -> windows_core::Result<OPC_CANONICALIZATION_METHOD> {
        self.not_implemented()
    }
    fn GetSignatureValue(
        &self,
        signaturevalue: *mut *mut u8,
        count: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignaturePartReferenceEnumerator(
        &self,
    ) -> windows_core::Result<IOpcSignaturePartReferenceEnumerator> {
        self.not_implemented()
    }
    fn GetSignatureRelationshipReferenceEnumerator(
        &self,
    ) -> windows_core::Result<IOpcSignatureRelationshipReferenceEnumerator> {
        self.not_implemented()
    }
    fn GetSigningTime(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetTimeFormat(&self) -> windows_core::Result<OPC_SIGNATURE_TIME_FORMAT> {
        self.not_implemented()
    }
    fn GetPackageObjectReference(&self) -> windows_core::Result<IOpcSignatureReference> {
        self.not_implemented()
    }
    fn GetCertificateEnumerator(&self) -> windows_core::Result<IOpcCertificateEnumerator> {
        self.not_implemented()
    }
    fn GetCustomReferenceEnumerator(
        &self,
    ) -> windows_core::Result<IOpcSignatureReferenceEnumerator> {
        self.not_implemented()
    }
    fn GetCustomObjectEnumerator(
        &self,
    ) -> windows_core::Result<IOpcSignatureCustomObjectEnumerator> {
        self.not_implemented()
    }
    fn GetSignatureXml(
        &self,
        signaturexml: *mut *mut u8,
        count: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOpcDigitalSignatureEnumerator_Impl for OpcContractMock_Impl {
    fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn MovePrevious(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCurrent(&self) -> windows_core::Result<IOpcDigitalSignature> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IOpcDigitalSignatureEnumerator> {
        self.not_implemented()
    }
}

impl IOpcDigitalSignatureManager_Impl for OpcContractMock_Impl {
    fn GetSignatureOriginPartName(&self) -> windows_core::Result<IOpcPartUri> {
        self.not_implemented()
    }
    fn SetSignatureOriginPartName(
        &self,
        signatureoriginpartname: windows_core::Ref<'_, IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignatureEnumerator(&self) -> windows_core::Result<IOpcDigitalSignatureEnumerator> {
        self.not_implemented()
    }
    fn RemoveSignature(
        &self,
        signaturepartname: windows_core::Ref<'_, IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateSigningOptions(&self) -> windows_core::Result<IOpcSigningOptions> {
        self.not_implemented()
    }
    fn Validate(
        &self,
        signature: windows_core::Ref<'_, IOpcDigitalSignature>,
        certificate: *const windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<OPC_SIGNATURE_VALIDATION_RESULT> {
        self.not_implemented()
    }
    fn Sign(
        &self,
        certificate: *const windows::Win32::Security::Cryptography::CERT_CONTEXT,
        signingoptions: windows_core::Ref<'_, IOpcSigningOptions>,
    ) -> windows_core::Result<IOpcDigitalSignature> {
        self.not_implemented()
    }
    fn ReplaceSignatureXml(
        &self,
        signaturepartname: windows_core::Ref<'_, IOpcPartUri>,
        newsignaturexml: *const u8,
        count: u32,
    ) -> windows_core::Result<IOpcDigitalSignature> {
        self.not_implemented()
    }
}

impl IOpcFactory_Impl for OpcContractMock_Impl {
    fn CreatePackageRootUri(&self) -> windows_core::Result<IOpcUri> {
        self.not_implemented()
    }
    fn CreatePartUri(&self, pwzuri: &windows_core::PCWSTR) -> windows_core::Result<IOpcPartUri> {
        self.not_implemented()
    }
    fn CreateStreamOnFile(
        &self,
        filename: &windows_core::PCWSTR,
        iomode: OPC_STREAM_IO_MODE,
        securityattributes: *const windows::Win32::Security::SECURITY_ATTRIBUTES,
        dwflagsandattributes: u32,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn CreatePackage(&self) -> windows_core::Result<IOpcPackage> {
        self.not_implemented()
    }
    fn ReadPackageFromStream(
        &self,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
        flags: OPC_READ_FLAGS,
    ) -> windows_core::Result<IOpcPackage> {
        self.not_implemented()
    }
    fn WritePackageToStream(
        &self,
        package: windows_core::Ref<'_, IOpcPackage>,
        flags: OPC_WRITE_FLAGS,
        stream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateDigitalSignatureManager(
        &self,
        package: windows_core::Ref<'_, IOpcPackage>,
    ) -> windows_core::Result<IOpcDigitalSignatureManager> {
        self.not_implemented()
    }
}

impl IOpcPackage_Impl for OpcContractMock_Impl {
    fn GetPartSet(&self) -> windows_core::Result<IOpcPartSet> {
        self.not_implemented()
    }
    fn GetRelationshipSet(&self) -> windows_core::Result<IOpcRelationshipSet> {
        self.not_implemented()
    }
}

impl IOpcPart_Impl for OpcContractMock_Impl {
    fn GetRelationshipSet(&self) -> windows_core::Result<IOpcRelationshipSet> {
        self.not_implemented()
    }
    fn GetContentStream(&self) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
    fn GetName(&self) -> windows_core::Result<IOpcPartUri> {
        self.not_implemented()
    }
    fn GetContentType(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetCompressionOptions(&self) -> windows_core::Result<OPC_COMPRESSION_OPTIONS> {
        self.not_implemented()
    }
}

impl IOpcPartEnumerator_Impl for OpcContractMock_Impl {
    fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn MovePrevious(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCurrent(&self) -> windows_core::Result<IOpcPart> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IOpcPartEnumerator> {
        self.not_implemented()
    }
}

impl IOpcPartSet_Impl for OpcContractMock_Impl {
    fn GetPart(&self, name: windows_core::Ref<'_, IOpcPartUri>) -> windows_core::Result<IOpcPart> {
        self.not_implemented()
    }
    fn CreatePart(
        &self,
        name: windows_core::Ref<'_, IOpcPartUri>,
        contenttype: &windows_core::PCWSTR,
        compressionoptions: OPC_COMPRESSION_OPTIONS,
    ) -> windows_core::Result<IOpcPart> {
        self.not_implemented()
    }
    fn DeletePart(&self, name: windows_core::Ref<'_, IOpcPartUri>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PartExists(
        &self,
        name: windows_core::Ref<'_, IOpcPartUri>,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetEnumerator(&self) -> windows_core::Result<IOpcPartEnumerator> {
        self.not_implemented()
    }
}

impl IOpcPartUri_Impl for OpcContractMock_Impl {
    fn ComparePartUri(
        &self,
        parturi: windows_core::Ref<'_, IOpcPartUri>,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetSourceUri(&self) -> windows_core::Result<IOpcUri> {
        self.not_implemented()
    }
    fn IsRelationshipsPartUri(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl IOpcRelationship_Impl for OpcContractMock_Impl {
    fn GetId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetRelationshipType(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetSourceUri(&self) -> windows_core::Result<IOpcUri> {
        self.not_implemented()
    }
    fn GetTargetUri(&self) -> windows_core::Result<windows::Win32::System::Com::IUri> {
        self.not_implemented()
    }
    fn GetTargetMode(&self) -> windows_core::Result<OPC_URI_TARGET_MODE> {
        self.not_implemented()
    }
}

impl IOpcRelationshipEnumerator_Impl for OpcContractMock_Impl {
    fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn MovePrevious(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCurrent(&self) -> windows_core::Result<IOpcRelationship> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IOpcRelationshipEnumerator> {
        self.not_implemented()
    }
}

impl IOpcRelationshipSelector_Impl for OpcContractMock_Impl {
    fn GetSelectorType(&self) -> windows_core::Result<OPC_RELATIONSHIP_SELECTOR> {
        self.not_implemented()
    }
    fn GetSelectionCriterion(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IOpcRelationshipSelectorEnumerator_Impl for OpcContractMock_Impl {
    fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn MovePrevious(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCurrent(&self) -> windows_core::Result<IOpcRelationshipSelector> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IOpcRelationshipSelectorEnumerator> {
        self.not_implemented()
    }
}

impl IOpcRelationshipSelectorSet_Impl for OpcContractMock_Impl {
    fn Create(
        &self,
        selector: OPC_RELATIONSHIP_SELECTOR,
        selectioncriterion: &windows_core::PCWSTR,
    ) -> windows_core::Result<IOpcRelationshipSelector> {
        self.not_implemented()
    }
    fn Delete(
        &self,
        relationshipselector: windows_core::Ref<'_, IOpcRelationshipSelector>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumerator(&self) -> windows_core::Result<IOpcRelationshipSelectorEnumerator> {
        self.not_implemented()
    }
}

impl IOpcRelationshipSet_Impl for OpcContractMock_Impl {
    fn GetRelationship(
        &self,
        relationshipidentifier: &windows_core::PCWSTR,
    ) -> windows_core::Result<IOpcRelationship> {
        self.not_implemented()
    }
    fn CreateRelationship(
        &self,
        relationshipidentifier: &windows_core::PCWSTR,
        relationshiptype: &windows_core::PCWSTR,
        targeturi: windows_core::Ref<'_, windows::Win32::System::Com::IUri>,
        targetmode: OPC_URI_TARGET_MODE,
    ) -> windows_core::Result<IOpcRelationship> {
        self.not_implemented()
    }
    fn DeleteRelationship(
        &self,
        relationshipidentifier: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RelationshipExists(
        &self,
        relationshipidentifier: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetEnumerator(&self) -> windows_core::Result<IOpcRelationshipEnumerator> {
        self.not_implemented()
    }
    fn GetEnumeratorForType(
        &self,
        relationshiptype: &windows_core::PCWSTR,
    ) -> windows_core::Result<IOpcRelationshipEnumerator> {
        self.not_implemented()
    }
    fn GetRelationshipsContentStream(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Com::IStream> {
        self.not_implemented()
    }
}

impl IOpcSignatureCustomObject_Impl for OpcContractMock_Impl {
    fn GetXml(&self, xmlmarkup: *mut *mut u8, count: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOpcSignatureCustomObjectEnumerator_Impl for OpcContractMock_Impl {
    fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn MovePrevious(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCurrent(&self) -> windows_core::Result<IOpcSignatureCustomObject> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IOpcSignatureCustomObjectEnumerator> {
        self.not_implemented()
    }
}

impl IOpcSignatureCustomObjectSet_Impl for OpcContractMock_Impl {
    fn Create(
        &self,
        xmlmarkup: *const u8,
        count: u32,
    ) -> windows_core::Result<IOpcSignatureCustomObject> {
        self.not_implemented()
    }
    fn Delete(
        &self,
        customobject: windows_core::Ref<'_, IOpcSignatureCustomObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumerator(&self) -> windows_core::Result<IOpcSignatureCustomObjectEnumerator> {
        self.not_implemented()
    }
}

impl IOpcSignaturePartReference_Impl for OpcContractMock_Impl {
    fn GetPartName(&self) -> windows_core::Result<IOpcPartUri> {
        self.not_implemented()
    }
    fn GetContentType(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetDigestMethod(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetDigestValue(
        &self,
        digestvalue: *mut *mut u8,
        count: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransformMethod(&self) -> windows_core::Result<OPC_CANONICALIZATION_METHOD> {
        self.not_implemented()
    }
}

impl IOpcSignaturePartReferenceEnumerator_Impl for OpcContractMock_Impl {
    fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn MovePrevious(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCurrent(&self) -> windows_core::Result<IOpcSignaturePartReference> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IOpcSignaturePartReferenceEnumerator> {
        self.not_implemented()
    }
}

impl IOpcSignaturePartReferenceSet_Impl for OpcContractMock_Impl {
    fn Create(
        &self,
        parturi: windows_core::Ref<'_, IOpcPartUri>,
        digestmethod: &windows_core::PCWSTR,
        transformmethod: OPC_CANONICALIZATION_METHOD,
    ) -> windows_core::Result<IOpcSignaturePartReference> {
        self.not_implemented()
    }
    fn Delete(
        &self,
        partreference: windows_core::Ref<'_, IOpcSignaturePartReference>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumerator(&self) -> windows_core::Result<IOpcSignaturePartReferenceEnumerator> {
        self.not_implemented()
    }
}

impl IOpcSignatureReference_Impl for OpcContractMock_Impl {
    fn GetId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetUri(&self) -> windows_core::Result<windows::Win32::System::Com::IUri> {
        self.not_implemented()
    }
    fn GetType(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetTransformMethod(&self) -> windows_core::Result<OPC_CANONICALIZATION_METHOD> {
        self.not_implemented()
    }
    fn GetDigestMethod(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetDigestValue(
        &self,
        digestvalue: *mut *mut u8,
        count: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOpcSignatureReferenceEnumerator_Impl for OpcContractMock_Impl {
    fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn MovePrevious(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCurrent(&self) -> windows_core::Result<IOpcSignatureReference> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IOpcSignatureReferenceEnumerator> {
        self.not_implemented()
    }
}

impl IOpcSignatureReferenceSet_Impl for OpcContractMock_Impl {
    fn Create(
        &self,
        referenceuri: windows_core::Ref<'_, windows::Win32::System::Com::IUri>,
        referenceid: &windows_core::PCWSTR,
        r#type: &windows_core::PCWSTR,
        digestmethod: &windows_core::PCWSTR,
        transformmethod: OPC_CANONICALIZATION_METHOD,
    ) -> windows_core::Result<IOpcSignatureReference> {
        self.not_implemented()
    }
    fn Delete(
        &self,
        reference: windows_core::Ref<'_, IOpcSignatureReference>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumerator(&self) -> windows_core::Result<IOpcSignatureReferenceEnumerator> {
        self.not_implemented()
    }
}

impl IOpcSignatureRelationshipReference_Impl for OpcContractMock_Impl {
    fn GetSourceUri(&self) -> windows_core::Result<IOpcUri> {
        self.not_implemented()
    }
    fn GetDigestMethod(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn GetDigestValue(
        &self,
        digestvalue: *mut *mut u8,
        count: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTransformMethod(&self) -> windows_core::Result<OPC_CANONICALIZATION_METHOD> {
        self.not_implemented()
    }
    fn GetRelationshipSigningOption(
        &self,
    ) -> windows_core::Result<OPC_RELATIONSHIPS_SIGNING_OPTION> {
        self.not_implemented()
    }
    fn GetRelationshipSelectorEnumerator(
        &self,
    ) -> windows_core::Result<IOpcRelationshipSelectorEnumerator> {
        self.not_implemented()
    }
}

impl IOpcSignatureRelationshipReferenceEnumerator_Impl for OpcContractMock_Impl {
    fn MoveNext(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn MovePrevious(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetCurrent(&self) -> windows_core::Result<IOpcSignatureRelationshipReference> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IOpcSignatureRelationshipReferenceEnumerator> {
        self.not_implemented()
    }
}

impl IOpcSignatureRelationshipReferenceSet_Impl for OpcContractMock_Impl {
    fn Create(
        &self,
        sourceuri: windows_core::Ref<'_, IOpcUri>,
        digestmethod: &windows_core::PCWSTR,
        relationshipsigningoption: OPC_RELATIONSHIPS_SIGNING_OPTION,
        selectorset: windows_core::Ref<'_, IOpcRelationshipSelectorSet>,
        transformmethod: OPC_CANONICALIZATION_METHOD,
    ) -> windows_core::Result<IOpcSignatureRelationshipReference> {
        self.not_implemented()
    }
    fn CreateRelationshipSelectorSet(&self) -> windows_core::Result<IOpcRelationshipSelectorSet> {
        self.not_implemented()
    }
    fn Delete(
        &self,
        relationshipreference: windows_core::Ref<'_, IOpcSignatureRelationshipReference>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEnumerator(&self) -> windows_core::Result<IOpcSignatureRelationshipReferenceEnumerator> {
        self.not_implemented()
    }
}

impl IOpcSigningOptions_Impl for OpcContractMock_Impl {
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
    fn GetDefaultDigestMethod(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetDefaultDigestMethod(
        &self,
        digestmethod: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCertificateEmbeddingOption(
        &self,
    ) -> windows_core::Result<OPC_CERTIFICATE_EMBEDDING_OPTION> {
        self.not_implemented()
    }
    fn SetCertificateEmbeddingOption(
        &self,
        embeddingoption: OPC_CERTIFICATE_EMBEDDING_OPTION,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTimeFormat(&self) -> windows_core::Result<OPC_SIGNATURE_TIME_FORMAT> {
        self.not_implemented()
    }
    fn SetTimeFormat(&self, timeformat: OPC_SIGNATURE_TIME_FORMAT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignaturePartReferenceSet(&self) -> windows_core::Result<IOpcSignaturePartReferenceSet> {
        self.not_implemented()
    }
    fn GetSignatureRelationshipReferenceSet(
        &self,
    ) -> windows_core::Result<IOpcSignatureRelationshipReferenceSet> {
        self.not_implemented()
    }
    fn GetCustomObjectSet(&self) -> windows_core::Result<IOpcSignatureCustomObjectSet> {
        self.not_implemented()
    }
    fn GetCustomReferenceSet(&self) -> windows_core::Result<IOpcSignatureReferenceSet> {
        self.not_implemented()
    }
    fn GetCertificateSet(&self) -> windows_core::Result<IOpcCertificateSet> {
        self.not_implemented()
    }
    fn GetSignaturePartName(&self) -> windows_core::Result<IOpcPartUri> {
        self.not_implemented()
    }
    fn SetSignaturePartName(
        &self,
        signaturepartname: windows_core::Ref<'_, IOpcPartUri>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOpcUri_Impl for OpcContractMock_Impl {
    fn GetRelationshipsPartUri(&self) -> windows_core::Result<IOpcPartUri> {
        self.not_implemented()
    }
    fn GetRelativeUri(
        &self,
        targetparturi: windows_core::Ref<'_, IOpcPartUri>,
    ) -> windows_core::Result<windows::Win32::System::Com::IUri> {
        self.not_implemented()
    }
    fn CombinePartUri(
        &self,
        relativeuri: windows_core::Ref<'_, windows::Win32::System::Com::IUri>,
    ) -> windows_core::Result<IOpcPartUri> {
        self.not_implemented()
    }
}

#[test]
fn opc_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(OpcContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IUri>();
            let _ = (interface.vtable().GetPropertyBSTR)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyLength)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyDWORD)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HasProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAbsoluteUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAuthority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDomain)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetExtension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFragment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPathAndQuery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetQuery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRawUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSchemeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetHostType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPort)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetScheme)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetZone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsEqual)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IOpcCertificateEnumerator>();
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MovePrevious)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcCertificateSet>();
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnumerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcDigitalSignature>();
            let _ = (interface.vtable().GetNamespaces)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSignatureId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSignaturePartName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignatureMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCanonicalizationMethod)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSignatureValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSignaturePartReferenceEnumerator)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface
                .vtable()
                .GetSignatureRelationshipReferenceEnumerator)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSigningTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTimeFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPackageObjectReference)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificateEnumerator)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCustomReferenceEnumerator)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCustomObjectEnumerator)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSignatureXml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IOpcDigitalSignatureEnumerator>();
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MovePrevious)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcDigitalSignatureManager>();
            let _ = (interface.vtable().GetSignatureOriginPartName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSignatureOriginPartName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetSignatureEnumerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveSignature)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CreateSigningOptions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Validate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Sign)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReplaceSignatureXml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IOpcFactory>();
            let _ =
                (interface.vtable().CreatePackageRootUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreatePartUri)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateStreamOnFile)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePackage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReadPackageFromStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WritePackageToStream)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDigitalSignatureManager)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IOpcPackage>();
            let _ = (interface.vtable().GetPartSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRelationshipSet)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcPart>();
            let _ = (interface.vtable().GetRelationshipSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentStream)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetCompressionOptions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcPartEnumerator>();
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MovePrevious)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcPartSet>();
            let _ = (interface.vtable().GetPart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePart)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeletePart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PartExists)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEnumerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcPartUri>();
            let _ = (interface.vtable().ComparePartUri)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSourceUri)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IsRelationshipsPartUri)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcRelationship>();
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetRelationshipType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSourceUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTargetUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTargetMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcRelationshipEnumerator>();
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MovePrevious)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcRelationshipSelector>();
            let _ = (interface.vtable().GetSelectorType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSelectionCriterion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcRelationshipSelectorEnumerator>();
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MovePrevious)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcRelationshipSelectorSet>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnumerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcRelationshipSet>();
            let _ = (interface.vtable().GetRelationship)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRelationship)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteRelationship)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RelationshipExists)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEnumerator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnumeratorForType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRelationshipsContentStream)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IOpcSignatureCustomObject>();
            let _ = (interface.vtable().GetXml)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IOpcSignatureCustomObjectEnumerator>();
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MovePrevious)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcSignatureCustomObjectSet>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnumerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcSignaturePartReference>();
            let _ = (interface.vtable().GetPartName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetContentType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDigestMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDigestValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTransformMethod)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcSignaturePartReferenceEnumerator>();
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MovePrevious)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcSignaturePartReferenceSet>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnumerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcSignatureReference>();
            let _ = (interface.vtable().GetId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTransformMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDigestMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDigestValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IOpcSignatureReferenceEnumerator>();
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MovePrevious)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcSignatureReferenceSet>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnumerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcSignatureRelationshipReference>();
            let _ = (interface.vtable().GetSourceUri)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDigestMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDigestValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTransformMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRelationshipSigningOption)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRelationshipSelectorEnumerator)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IOpcSignatureRelationshipReferenceEnumerator>();
            let _ = (interface.vtable().MoveNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MovePrevious)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcSignatureRelationshipReferenceSet>();
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRelationshipSelectorSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnumerator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcSigningOptions>();
            let _ = (interface.vtable().GetSignatureId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignatureId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignatureMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSignatureMethod)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetDefaultDigestMethod)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDefaultDigestMethod)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCertificateEmbeddingOption)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCertificateEmbeddingOption)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTimeFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTimeFormat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignaturePartReferenceSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSignatureRelationshipReferenceSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCustomObjectSet)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetCustomReferenceSet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCertificateSet)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetSignaturePartName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSignaturePartName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOpcUri>();
            let _ = (interface.vtable().GetRelationshipsPartUri)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRelativeUri)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CombinePartUri)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        177,
        "every cataloged OPC COM method and required IUri base vtable slot was dispatched"
    );
}
