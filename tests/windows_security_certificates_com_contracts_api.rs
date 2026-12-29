#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Security::Cryptography::Certificates::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAlternativeName,
    IDispatch,
    IAlternativeNames,
    IBinaryConverter,
    IBinaryConverter2,
    ICEnroll,
    ICEnroll2,
    ICEnroll3,
    ICEnroll4,
    ICertAdmin,
    ICertAdmin2,
    ICertConfig,
    ICertConfig2,
    ICertEncodeAltName,
    ICertEncodeAltName2,
    ICertEncodeBitString,
    ICertEncodeBitString2,
    ICertEncodeCRLDistInfo,
    ICertEncodeCRLDistInfo2,
    ICertEncodeDateArray,
    ICertEncodeDateArray2,
    ICertEncodeLongArray,
    ICertEncodeLongArray2,
    ICertEncodeStringArray,
    ICertEncodeStringArray2,
    ICertExit,
    ICertExit2,
    ICertGetConfig,
    ICertManageModule,
    ICertPolicy,
    ICertPolicy2,
    ICertProperties,
    ICertProperty,
    ICertPropertyArchived,
    ICertPropertyArchivedKeyHash,
    ICertPropertyAutoEnroll,
    ICertPropertyBackedUp,
    ICertPropertyDescription,
    ICertPropertyEnrollment,
    ICertPropertyEnrollmentPolicyServer,
    ICertPropertyFriendlyName,
    ICertPropertyKeyProvInfo,
    ICertPropertyRenewal,
    ICertPropertyRequestOriginator,
    ICertPropertySHA1Hash,
    ICertRequest,
    ICertRequest2,
    ICertRequest3,
    ICertRequestD,
    ICertRequestD2,
    ICertServerExit,
    ICertServerPolicy,
    ICertView,
    ICertView2,
    ICertificateAttestationChallenge,
    ICertificateAttestationChallenge2,
    ICertificatePolicies,
    ICertificatePolicy,
    ICertificationAuthorities,
    ICertificationAuthority,
    ICryptAttribute,
    ICryptAttributes,
    ICspAlgorithm,
    ICspAlgorithms,
    ICspInformation,
    ICspInformations,
    ICspStatus,
    ICspStatuses,
    IEnroll,
    IEnroll2,
    IEnroll4,
    IEnumCERTVIEWATTRIBUTE,
    IEnumCERTVIEWCOLUMN,
    IEnumCERTVIEWEXTENSION,
    IEnumCERTVIEWROW,
    INDESPolicy,
    IOCSPAdmin,
    IOCSPCAConfiguration,
    IOCSPCAConfigurationCollection,
    IOCSPProperty,
    IOCSPPropertyCollection,
    IObjectId,
    IObjectIds,
    IPolicyQualifier,
    IPolicyQualifiers,
    ISignerCertificate,
    ISignerCertificates,
    ISmimeCapabilities,
    ISmimeCapability,
    IX500DistinguishedName,
    IX509Attribute,
    IX509AttributeArchiveKey,
    IX509AttributeArchiveKeyHash,
    IX509AttributeClientId,
    IX509AttributeCspProvider,
    IX509AttributeExtensions,
    IX509AttributeOSVersion,
    IX509AttributeRenewalCertificate,
    IX509Attributes,
    IX509CertificateRequest,
    IX509CertificateRequestCertificate,
    IX509CertificateRequestPkcs10,
    IX509CertificateRequestCertificate2,
    IX509CertificateRequestCmc,
    IX509CertificateRequestPkcs7,
    IX509CertificateRequestCmc2,
    IX509CertificateRequestPkcs10V2,
    IX509CertificateRequestPkcs10V3,
    IX509CertificateRequestPkcs10V4,
    IX509CertificateRequestPkcs7V2,
    IX509CertificateRevocationList,
    IX509CertificateRevocationListEntries,
    IX509CertificateRevocationListEntry,
    IX509CertificateTemplate,
    IX509CertificateTemplateWritable,
    IX509CertificateTemplates,
    IX509EndorsementKey,
    IX509Enrollment,
    IX509Enrollment2,
    IX509EnrollmentHelper,
    IX509EnrollmentPolicyServer,
    IX509EnrollmentStatus,
    IX509EnrollmentWebClassFactory,
    IX509Extension,
    IX509ExtensionAlternativeNames,
    IX509ExtensionAuthorityKeyIdentifier,
    IX509ExtensionBasicConstraints,
    IX509ExtensionCertificatePolicies,
    IX509ExtensionEnhancedKeyUsage,
    IX509ExtensionKeyUsage,
    IX509ExtensionMSApplicationPolicies,
    IX509ExtensionSmimeCapabilities,
    IX509ExtensionSubjectKeyIdentifier,
    IX509ExtensionTemplate,
    IX509ExtensionTemplateName,
    IX509Extensions,
    IX509MachineEnrollmentFactory,
    IX509NameValuePair,
    IX509NameValuePairs,
    IX509PolicyServerListManager,
    IX509PolicyServerUrl,
    IX509PrivateKey,
    IX509PrivateKey2,
    IX509PublicKey,
    IX509SCEPEnrollment,
    IX509SCEPEnrollment2,
    IX509SCEPEnrollmentHelper,
    IX509SignatureInformation
)]
#[derive(Default)]
struct CertificatesContractMock {
    invocations: AtomicUsize,
}

impl CertificatesContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(CertificatesContractMock_Impl);

impl IAlternativeName_Impl for CertificatesContractMock_Impl {
    fn InitializeFromString(
        &self,
        r#type: AlternativeNameType,
        strvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromRawData(
        &self,
        r#type: AlternativeNameType,
        encoding: EncodingType,
        strrawdata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromOtherName(
        &self,
        pobjectid: windows_core::Ref<'_, IObjectId>,
        encoding: EncodingType,
        strrawdata: &windows_core::BSTR,
        tobewrapped: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<AlternativeNameType> {
        self.not_implemented()
    }
    fn StrValue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ObjectId(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn get_RawData(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IAlternativeNames_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<IAlternativeName> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, IAlternativeName>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IBinaryConverter_Impl for CertificatesContractMock_Impl {
    fn StringToString(
        &self,
        strencodedin: &windows_core::BSTR,
        encodingin: EncodingType,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn VariantByteArrayToString(
        &self,
        pvarbytearray: *const windows::Win32::System::Variant::VARIANT,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn StringToVariantByteArray(
        &self,
        strencoded: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IBinaryConverter2_Impl for CertificatesContractMock_Impl {
    fn StringArrayToVariantArray(
        &self,
        pvarstringarray: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn VariantArrayToStringArray(
        &self,
        pvarvariantarray: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ICEnroll_Impl for CertificatesContractMock_Impl {
    fn createFilePKCS10(
        &self,
        dnname: &windows_core::BSTR,
        usage: &windows_core::BSTR,
        wszpkcs10filename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn acceptFilePKCS7(&self, wszpkcs7filename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn createPKCS10(
        &self,
        dnname: &windows_core::BSTR,
        usage: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn acceptPKCS7(&self, pkcs7: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getCertFromPKCS7(
        &self,
        wszpkcs7: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn enumProviders(
        &self,
        dwindex: i32,
        dwflags: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn enumContainers(&self, dwindex: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn freeRequestInfo(&self, pkcs7orpkcs10: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MyStoreName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMyStoreName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MyStoreType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMyStoreType(&self, bstrtype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MyStoreFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMyStoreFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CAStoreName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCAStoreName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CAStoreType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCAStoreType(&self, bstrtype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CAStoreFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCAStoreFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootStoreName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRootStoreName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootStoreType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRootStoreType(&self, bstrtype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootStoreFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRootStoreFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestStoreName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRequestStoreName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestStoreType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRequestStoreType(&self, bstrtype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestStoreFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRequestStoreFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContainerName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetContainerName(&self, bstrcontainer: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetProviderName(&self, bstrprovider: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProviderType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetProviderType(&self, dwtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeySpec(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetKeySpec(&self, dw: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProviderFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetProviderFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseExistingKeySet(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetUseExistingKeySet(
        &self,
        fuseexistingkeys: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenKeyFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetGenKeyFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteRequestCert(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetDeleteRequestCert(&self, fdelete: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteCertToCSP(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetWriteCertToCSP(&self, fbool: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SPCFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSPCFileName(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PVKFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPVKFileName(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HashAlgorithm(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetHashAlgorithm(&self, bstr: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICEnroll2_Impl for CertificatesContractMock_Impl {
    fn addCertTypeToRequest(&self, certtype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addNameValuePairToSignature(
        &self,
        name: &windows_core::BSTR,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteCertToUserDS(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetWriteCertToUserDS(&self, fbool: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableT61DNEncoding(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnableT61DNEncoding(&self, fbool: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICEnroll3_Impl for CertificatesContractMock_Impl {
    fn InstallPKCS7(&self, pkcs7: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSupportedKeySpec(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetKeyLen(
        &self,
        fmin: windows_core::BOOL,
        fexchange: windows_core::BOOL,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EnumAlgs(&self, dwindex: i32, algclass: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetAlgName(&self, algid: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetReuseHardwareKeyIfUnableToGenNew(
        &self,
        freusehardwarekeyifunabletogennew: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReuseHardwareKeyIfUnableToGenNew(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetHashAlgID(&self, hashalgid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HashAlgID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLimitExchangeKeyToEncipherment(
        &self,
        flimitexchangekeytoencipherment: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LimitExchangeKeyToEncipherment(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetEnableSMIMECapabilities(
        &self,
        fenablesmimecapabilities: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableSMIMECapabilities(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ICEnroll4_Impl for CertificatesContractMock_Impl {
    fn SetPrivateKeyArchiveCertificate(
        &self,
        bstrcert: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrivateKeyArchiveCertificate(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetThumbPrint(&self, bstrthumbprint: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThumbPrint(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn binaryToString(
        &self,
        flags: i32,
        strbinary: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn stringToBinary(
        &self,
        flags: i32,
        strencoded: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn addExtensionToRequest(
        &self,
        flags: i32,
        strname: &windows_core::BSTR,
        strvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addAttributeToRequest(
        &self,
        flags: i32,
        strname: &windows_core::BSTR,
        strvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addNameValuePairToRequest(
        &self,
        flags: i32,
        strname: &windows_core::BSTR,
        strvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn resetExtensions(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn resetAttributes(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn createRequest(
        &self,
        flags: CERT_CREATE_REQUEST_FLAGS,
        strdnname: &windows_core::BSTR,
        usage: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn createFileRequest(
        &self,
        flags: CERT_CREATE_REQUEST_FLAGS,
        strdnname: &windows_core::BSTR,
        strusage: &windows_core::BSTR,
        strrequestfilename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn acceptResponse(&self, strresponse: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn acceptFileResponse(
        &self,
        strresponsefilename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getCertFromResponse(
        &self,
        strresponse: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn getCertFromFileResponse(
        &self,
        strresponsefilename: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn createPFX(
        &self,
        strpassword: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn createFilePFX(
        &self,
        strpassword: &windows_core::BSTR,
        strpfxfilename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setPendingRequestInfo(
        &self,
        lrequestid: i32,
        strcadns: &windows_core::BSTR,
        strcaname: &windows_core::BSTR,
        strfriendlyname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn enumPendingRequest(
        &self,
        lindex: i32,
        ldesiredproperty: PENDING_REQUEST_DESIRED_PROPERTY,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn removePendingRequest(&self, strthumbprint: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeyLenEx(
        &self,
        lsizespec: XEKL_KEYSIZE,
        lkeyspec: XEKL_KEYSPEC,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn InstallPKCS7Ex(&self, pkcs7: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn addCertTypeToRequestEx(
        &self,
        ltype: ADDED_CERT_TYPE,
        bstroidorname: &windows_core::BSTR,
        lmajorversion: i32,
        fminorversion: windows_core::BOOL,
        lminorversion: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProviderType(&self, strprovname: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSignerCertificate(&self, bstrcert: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientId(&self, lclientid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn addBlobPropertyToCertificate(
        &self,
        lpropertyid: i32,
        lreserved: i32,
        bstrproperty: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn resetBlobProperties(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIncludeSubjectKeyID(&self, finclude: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IncludeSubjectKeyID(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
}

impl ICertAdmin_Impl for CertificatesContractMock_Impl {
    fn IsValidCertificate(
        &self,
        strconfig: &windows_core::BSTR,
        strserialnumber: &windows_core::BSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetRevocationReason(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RevokeCertificate(
        &self,
        strconfig: &windows_core::BSTR,
        strserialnumber: &windows_core::BSTR,
        reason: i32,
        date: f64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRequestAttributes(
        &self,
        strconfig: &windows_core::BSTR,
        requestid: i32,
        strattributes: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCertificateExtension(
        &self,
        strconfig: &windows_core::BSTR,
        requestid: i32,
        strextensionname: &windows_core::BSTR,
        r#type: CERT_PROPERTY_TYPE,
        flags: i32,
        pvarvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DenyRequest(
        &self,
        strconfig: &windows_core::BSTR,
        requestid: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResubmitRequest(
        &self,
        strconfig: &windows_core::BSTR,
        requestid: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PublishCRL(&self, strconfig: &windows_core::BSTR, date: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCRL(
        &self,
        strconfig: &windows_core::BSTR,
        flags: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ImportCertificate(
        &self,
        strconfig: &windows_core::BSTR,
        strcertificate: &windows_core::BSTR,
        flags: CERT_IMPORT_FLAGS,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ICertAdmin2_Impl for CertificatesContractMock_Impl {
    fn PublishCRLs(
        &self,
        strconfig: &windows_core::BSTR,
        date: f64,
        crlflags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCAProperty(
        &self,
        strconfig: &windows_core::BSTR,
        propid: i32,
        propindex: i32,
        proptype: i32,
        flags: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetCAProperty(
        &self,
        strconfig: &windows_core::BSTR,
        propid: i32,
        propindex: i32,
        proptype: CERT_PROPERTY_TYPE,
        pvarpropertyvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCAPropertyFlags(
        &self,
        strconfig: &windows_core::BSTR,
        propid: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetCAPropertyDisplayName(
        &self,
        strconfig: &windows_core::BSTR,
        propid: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetArchivedKey(
        &self,
        strconfig: &windows_core::BSTR,
        requestid: i32,
        flags: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetConfigEntry(
        &self,
        strconfig: &windows_core::BSTR,
        strnodepath: &windows_core::BSTR,
        strentryname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetConfigEntry(
        &self,
        strconfig: &windows_core::BSTR,
        strnodepath: &windows_core::BSTR,
        strentryname: &windows_core::BSTR,
        pvarentry: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ImportKey(
        &self,
        strconfig: &windows_core::BSTR,
        requestid: i32,
        strcerthash: &windows_core::BSTR,
        flags: CERT_IMPORT_FLAGS,
        strkey: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMyRoles(
        &self,
        strconfig: &windows_core::BSTR,
    ) -> windows_core::Result<CERTADMIN_GET_ROLES_FLAGS> {
        self.not_implemented()
    }
    fn DeleteRow(
        &self,
        strconfig: &windows_core::BSTR,
        flags: CERT_DELETE_ROW_FLAGS,
        date: f64,
        table: CVRC_TABLE,
        rowid: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ICertConfig_Impl for CertificatesContractMock_Impl {
    fn Reset(&self, index: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Next(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetField(
        &self,
        strfieldname: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetConfig(&self, flags: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertConfig2_Impl for CertificatesContractMock_Impl {
    fn SetSharedFolder(&self, strsharedfolder: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertEncodeAltName_Impl for CertificatesContractMock_Impl {
    fn Decode(&self, strbinary: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetNameCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetNameChoice(&self, nameindex: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetName(&self, nameindex: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Reset(&self, namecount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNameEntry(
        &self,
        nameindex: i32,
        namechoice: CERT_ALT_NAME,
        strname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Encode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertEncodeAltName2_Impl for CertificatesContractMock_Impl {
    fn DecodeBlob(
        &self,
        strencodeddata: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncodeBlob(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetNameBlob(
        &self,
        nameindex: i32,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetNameEntryBlob(
        &self,
        nameindex: i32,
        namechoice: i32,
        strname: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertEncodeBitString_Impl for CertificatesContractMock_Impl {
    fn Decode(&self, strbinary: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBitCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetBitString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Encode(
        &self,
        bitcount: i32,
        strbitstring: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertEncodeBitString2_Impl for CertificatesContractMock_Impl {
    fn DecodeBlob(
        &self,
        strencodeddata: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncodeBlob(
        &self,
        bitcount: i32,
        strbitstring: &windows_core::BSTR,
        encodingin: EncodingType,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetBitStringBlob(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertEncodeCRLDistInfo_Impl for CertificatesContractMock_Impl {
    fn Decode(&self, strbinary: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDistPointCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetNameCount(&self, distpointindex: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetNameChoice(&self, distpointindex: i32, nameindex: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetName(
        &self,
        distpointindex: i32,
        nameindex: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Reset(&self, distpointcount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNameCount(&self, distpointindex: i32, namecount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetNameEntry(
        &self,
        distpointindex: i32,
        nameindex: i32,
        namechoice: CERT_ALT_NAME,
        strname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Encode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertEncodeCRLDistInfo2_Impl for CertificatesContractMock_Impl {
    fn DecodeBlob(
        &self,
        strencodeddata: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncodeBlob(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertEncodeDateArray_Impl for CertificatesContractMock_Impl {
    fn Decode(&self, strbinary: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetValue(&self, index: i32) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Reset(&self, count: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(&self, index: i32, value: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Encode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertEncodeDateArray2_Impl for CertificatesContractMock_Impl {
    fn DecodeBlob(
        &self,
        strencodeddata: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncodeBlob(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertEncodeLongArray_Impl for CertificatesContractMock_Impl {
    fn Decode(&self, strbinary: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetValue(&self, index: i32) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Reset(&self, count: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(&self, index: i32, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Encode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertEncodeLongArray2_Impl for CertificatesContractMock_Impl {
    fn DecodeBlob(
        &self,
        strencodeddata: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncodeBlob(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertEncodeStringArray_Impl for CertificatesContractMock_Impl {
    fn Decode(&self, strbinary: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStringType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetValue(&self, index: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Reset(
        &self,
        count: i32,
        stringtype: windows::Win32::Security::Cryptography::CERT_RDN_ATTR_VALUE_TYPE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValue(&self, index: i32, str: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Encode(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertEncodeStringArray2_Impl for CertificatesContractMock_Impl {
    fn DecodeBlob(
        &self,
        strencodeddata: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncodeBlob(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertExit_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        strconfig: &windows_core::BSTR,
    ) -> windows_core::Result<CERT_EXIT_EVENT_MASK> {
        self.not_implemented()
    }
    fn Notify(&self, exitevent: i32, context: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertExit2_Impl for CertificatesContractMock_Impl {
    fn GetManageModule(&self) -> windows_core::Result<ICertManageModule> {
        self.not_implemented()
    }
}

impl ICertGetConfig_Impl for CertificatesContractMock_Impl {
    fn GetConfig(&self, flags: CERT_GET_CONFIG_FLAGS) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertManageModule_Impl for CertificatesContractMock_Impl {
    fn GetProperty(
        &self,
        strconfig: &windows_core::BSTR,
        strstoragelocation: &windows_core::BSTR,
        strpropertyname: &windows_core::BSTR,
        flags: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProperty(
        &self,
        strconfig: &windows_core::BSTR,
        strstoragelocation: &windows_core::BSTR,
        strpropertyname: &windows_core::BSTR,
        flags: i32,
        pvarproperty: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Configure(
        &self,
        strconfig: &windows_core::BSTR,
        strstoragelocation: &windows_core::BSTR,
        flags: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertPolicy_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self, strconfig: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VerifyRequest(
        &self,
        strconfig: &windows_core::BSTR,
        context: i32,
        bnewrequest: i32,
        flags: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ShutDown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertPolicy2_Impl for CertificatesContractMock_Impl {
    fn GetManageModule(&self) -> windows_core::Result<ICertManageModule> {
        self.not_implemented()
    }
}

impl ICertProperties_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<ICertProperty> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, ICertProperty>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromCertificate(
        &self,
        machinecontext: windows::Win32::Foundation::VARIANT_BOOL,
        encoding: EncodingType,
        strcertificate: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertProperty_Impl for CertificatesContractMock_Impl {
    fn InitializeFromCertificate(
        &self,
        machinecontext: windows::Win32::Foundation::VARIANT_BOOL,
        encoding: EncodingType,
        strcertificate: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PropertyId(&self) -> windows_core::Result<CERTENROLL_PROPERTYID> {
        self.not_implemented()
    }
    fn SetPropertyId(&self, value: CERTENROLL_PROPERTYID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_RawData(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RemoveFromCertificate(
        &self,
        machinecontext: windows::Win32::Foundation::VARIANT_BOOL,
        encoding: EncodingType,
        strcertificate: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetValueOnCertificate(
        &self,
        machinecontext: windows::Win32::Foundation::VARIANT_BOOL,
        encoding: EncodingType,
        strcertificate: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertPropertyArchived_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        archivedvalue: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Archived(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ICertPropertyArchivedKeyHash_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        encoding: EncodingType,
        strarchivedkeyhashvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ArchivedKeyHash(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertPropertyAutoEnroll_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self, strtemplatename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TemplateName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertPropertyBackedUp_Impl for CertificatesContractMock_Impl {
    fn InitializeFromCurrentTime(
        &self,
        backedupvalue: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Initialize(
        &self,
        backedupvalue: windows::Win32::Foundation::VARIANT_BOOL,
        date: f64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BackedUpValue(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn BackedUpTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
}

impl ICertPropertyDescription_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self, strdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertPropertyEnrollment_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        requestid: i32,
        strcadnsname: &windows_core::BSTR,
        strcaname: &windows_core::BSTR,
        strfriendlyname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CADnsName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CAName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn FriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertPropertyEnrollmentPolicyServer_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        propertyflags: EnrollmentPolicyServerPropertyFlags,
        authflags: X509EnrollmentAuthFlags,
        enrollmentserverauthflags: X509EnrollmentAuthFlags,
        urlflags: PolicyServerUrlFlags,
        strrequestid: &windows_core::BSTR,
        strurl: &windows_core::BSTR,
        strid: &windows_core::BSTR,
        strenrollmentserverurl: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPolicyServerUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPolicyServerId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetEnrollmentServerUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetRequestIdString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPropertyFlags(&self) -> windows_core::Result<EnrollmentPolicyServerPropertyFlags> {
        self.not_implemented()
    }
    fn GetUrlFlags(&self) -> windows_core::Result<PolicyServerUrlFlags> {
        self.not_implemented()
    }
    fn GetAuthentication(&self) -> windows_core::Result<X509EnrollmentAuthFlags> {
        self.not_implemented()
    }
    fn GetEnrollmentServerAuthentication(&self) -> windows_core::Result<X509EnrollmentAuthFlags> {
        self.not_implemented()
    }
}

impl ICertPropertyFriendlyName_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self, strfriendlyname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertPropertyKeyProvInfo_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        pvalue: windows_core::Ref<'_, IX509PrivateKey>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrivateKey(&self) -> windows_core::Result<IX509PrivateKey> {
        self.not_implemented()
    }
}

impl ICertPropertyRenewal_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        encoding: EncodingType,
        strrenewalvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromCertificateHash(
        &self,
        machinecontext: windows::Win32::Foundation::VARIANT_BOOL,
        encoding: EncodingType,
        strcertificate: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Renewal(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertPropertyRequestOriginator_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self, strrequestoriginator: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromLocalRequestOriginator(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestOriginator(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertPropertySHA1Hash_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        encoding: EncodingType,
        strrenewalvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SHA1Hash(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertRequest_Impl for CertificatesContractMock_Impl {
    fn Submit(
        &self,
        flags: i32,
        strrequest: &windows_core::BSTR,
        strattributes: &windows_core::BSTR,
        strconfig: &windows_core::BSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn RetrievePending(
        &self,
        requestid: i32,
        strconfig: &windows_core::BSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetLastStatus(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetRequestId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetDispositionMessage(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCACertificate(
        &self,
        fexchangecertificate: i32,
        strconfig: &windows_core::BSTR,
        flags: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCertificate(&self, flags: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertRequest2_Impl for CertificatesContractMock_Impl {
    fn GetIssuedCertificate(
        &self,
        strconfig: &windows_core::BSTR,
        requestid: i32,
        strserialnumber: &windows_core::BSTR,
    ) -> windows_core::Result<CR_DISP> {
        self.not_implemented()
    }
    fn GetErrorMessageText(
        &self,
        hrmessage: i32,
        flags: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCAProperty(
        &self,
        strconfig: &windows_core::BSTR,
        propid: i32,
        propindex: i32,
        proptype: i32,
        flags: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetCAPropertyFlags(
        &self,
        strconfig: &windows_core::BSTR,
        propid: i32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetCAPropertyDisplayName(
        &self,
        strconfig: &windows_core::BSTR,
        propid: i32,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetFullResponseProperty(
        &self,
        propid: FULL_RESPONSE_PROPERTY_ID,
        propindex: i32,
        proptype: CERT_PROPERTY_TYPE,
        flags: CERT_REQUEST_OUT_TYPE,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ICertRequest3_Impl for CertificatesContractMock_Impl {
    fn SetCredential(
        &self,
        hwnd: i32,
        authtype: X509EnrollmentAuthFlags,
        strcredential: &windows_core::BSTR,
        strpassword: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRequestIdString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetIssuedCertificate2(
        &self,
        strconfig: &windows_core::BSTR,
        strrequestid: &windows_core::BSTR,
        strserialnumber: &windows_core::BSTR,
    ) -> windows_core::Result<CR_DISP> {
        self.not_implemented()
    }
    fn GetRefreshPolicy(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl ICertRequestD_Impl for CertificatesContractMock_Impl {
    fn Request(
        &self,
        dwflags: u32,
        pwszauthority: &windows_core::PCWSTR,
        pdwrequestid: *mut u32,
        pdwdisposition: *mut u32,
        pwszattributes: &windows_core::PCWSTR,
        pctbrequest: *const CERTTRANSBLOB,
        pctbcertchain: *mut CERTTRANSBLOB,
        pctbencodedcert: *mut CERTTRANSBLOB,
        pctbdispositionmessage: *mut CERTTRANSBLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCACert(
        &self,
        fchain: u32,
        pwszauthority: &windows_core::PCWSTR,
    ) -> windows_core::Result<CERTTRANSBLOB> {
        self.not_implemented()
    }
    fn Ping(&self, pwszauthority: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertRequestD2_Impl for CertificatesContractMock_Impl {
    fn Request2(
        &self,
        pwszauthority: &windows_core::PCWSTR,
        dwflags: u32,
        pwszserialnumber: &windows_core::PCWSTR,
        pdwrequestid: *mut u32,
        pdwdisposition: *mut u32,
        pwszattributes: &windows_core::PCWSTR,
        pctbrequest: *const CERTTRANSBLOB,
        pctbfullresponse: *mut CERTTRANSBLOB,
        pctbencodedcert: *mut CERTTRANSBLOB,
        pctbdispositionmessage: *mut CERTTRANSBLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCAProperty(
        &self,
        pwszauthority: &windows_core::PCWSTR,
        propid: i32,
        propindex: i32,
        proptype: i32,
    ) -> windows_core::Result<CERTTRANSBLOB> {
        self.not_implemented()
    }
    fn GetCAPropertyInfo(
        &self,
        pwszauthority: &windows_core::PCWSTR,
        pcproperty: *mut i32,
        pctbpropinfo: *mut CERTTRANSBLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ping2(&self, pwszauthority: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertServerExit_Impl for CertificatesContractMock_Impl {
    fn SetContext(&self, context: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRequestProperty(
        &self,
        strpropertyname: &windows_core::BSTR,
        propertytype: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetRequestAttribute(
        &self,
        strattributename: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCertificateProperty(
        &self,
        strpropertyname: &windows_core::BSTR,
        propertytype: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetCertificateExtension(
        &self,
        strextensionname: &windows_core::BSTR,
        r#type: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetCertificateExtensionFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn EnumerateExtensionsSetup(&self, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateExtensions(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EnumerateExtensionsClose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateAttributesSetup(&self, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateAttributes(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EnumerateAttributesClose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertServerPolicy_Impl for CertificatesContractMock_Impl {
    fn SetContext(&self, context: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetRequestProperty(
        &self,
        strpropertyname: &windows_core::BSTR,
        propertytype: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetRequestAttribute(
        &self,
        strattributename: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCertificateProperty(
        &self,
        strpropertyname: &windows_core::BSTR,
        propertytype: CERT_PROPERTY_TYPE,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetCertificateProperty(
        &self,
        strpropertyname: &windows_core::BSTR,
        propertytype: i32,
        pvarpropertyvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCertificateExtension(
        &self,
        strextensionname: &windows_core::BSTR,
        r#type: CERT_PROPERTY_TYPE,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetCertificateExtensionFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCertificateExtension(
        &self,
        strextensionname: &windows_core::BSTR,
        r#type: i32,
        extflags: i32,
        pvarvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateExtensionsSetup(&self, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateExtensions(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EnumerateExtensionsClose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateAttributesSetup(&self, flags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumerateAttributes(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EnumerateAttributesClose(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertView_Impl for CertificatesContractMock_Impl {
    fn OpenConnection(&self, strconfig: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumCertViewColumn(
        &self,
        fresultcolumn: CVRC_COLUMN,
    ) -> windows_core::Result<IEnumCERTVIEWCOLUMN> {
        self.not_implemented()
    }
    fn GetColumnCount(
        &self,
        fresultcolumn: CVRC_COLUMN,
        pccolumn: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetColumnIndex(
        &self,
        fresultcolumn: CVRC_COLUMN,
        strcolumnname: &windows_core::BSTR,
        pcolumnindex: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetResultColumnCount(&self, cresultcolumn: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetResultColumn(&self, columnindex: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRestriction(
        &self,
        columnindex: CERT_VIEW_COLUMN_INDEX,
        seekoperator: CERT_VIEW_SEEK_OPERATOR_FLAGS,
        sortorder: i32,
        pvarvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenView(&self) -> windows_core::Result<IEnumCERTVIEWROW> {
        self.not_implemented()
    }
}

impl ICertView2_Impl for CertificatesContractMock_Impl {
    fn SetTable(&self, table: CVRC_TABLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertificateAttestationChallenge_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        encoding: EncodingType,
        strpendingfullcmcresponsewithchallenge: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DecryptChallenge(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RequestID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICertificateAttestationChallenge2_Impl for CertificatesContractMock_Impl {
    fn SetKeyContainerName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn put_KeyBlob(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertificatePolicies_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<ICertificatePolicy> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, ICertificatePolicy>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICertificatePolicy_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self, pvalue: windows_core::Ref<'_, IObjectId>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectId(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn PolicyQualifiers(&self) -> windows_core::Result<IPolicyQualifiers> {
        self.not_implemented()
    }
}

impl ICertificationAuthorities_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<ICertificationAuthority> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(
        &self,
        pval: windows_core::Ref<'_, ICertificationAuthority>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ComputeSiteCosts(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ItemByName(
        &self,
        strname: &windows_core::BSTR,
    ) -> windows_core::Result<ICertificationAuthority> {
        self.not_implemented()
    }
}

impl ICertificationAuthority_Impl for CertificatesContractMock_Impl {
    fn get_Property(
        &self,
        property: EnrollmentCAProperty,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl ICryptAttribute_Impl for CertificatesContractMock_Impl {
    fn InitializeFromObjectId(
        &self,
        pobjectid: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromValues(
        &self,
        pattributes: windows_core::Ref<'_, IX509Attributes>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectId(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn Values(&self) -> windows_core::Result<IX509Attributes> {
        self.not_implemented()
    }
}

impl ICryptAttributes_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<ICryptAttribute> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, ICryptAttribute>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_IndexByObjectId(
        &self,
        pobjectid: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AddRange(
        &self,
        pvalue: windows_core::Ref<'_, ICryptAttributes>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ICspAlgorithm_Impl for CertificatesContractMock_Impl {
    fn GetAlgorithmOid(
        &self,
        length: i32,
        algflags: AlgorithmFlags,
    ) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn DefaultLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IncrementLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LongName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Valid(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MaxLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MinLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<AlgorithmType> {
        self.not_implemented()
    }
    fn Operations(&self) -> windows_core::Result<AlgorithmOperationFlags> {
        self.not_implemented()
    }
}

impl ICspAlgorithms_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<ICspAlgorithm> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, ICspAlgorithm>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ItemByName(&self, strname: &windows_core::BSTR) -> windows_core::Result<ICspAlgorithm> {
        self.not_implemented()
    }
    fn get_IndexByObjectId(
        &self,
        pobjectid: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ICspInformation_Impl for CertificatesContractMock_Impl {
    fn InitializeFromName(&self, strname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromType(
        &self,
        r#type: X509ProviderType,
        palgorithm: windows_core::Ref<'_, IObjectId>,
        machinecontext: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CspAlgorithms(&self) -> windows_core::Result<ICspAlgorithms> {
        self.not_implemented()
    }
    fn HasHardwareRandomNumberGenerator(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsHardwareDevice(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsRemovable(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn IsSoftwareDevice(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Valid(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MaxKeyContainerNameLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<X509ProviderType> {
        self.not_implemented()
    }
    fn Version(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn KeySpec(&self) -> windows_core::Result<X509KeySpec> {
        self.not_implemented()
    }
    fn IsSmartCard(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetDefaultSecurityDescriptor(
        &self,
        machinecontext: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LegacyCsp(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetCspStatusFromOperations(
        &self,
        palgorithm: windows_core::Ref<'_, IObjectId>,
        operations: AlgorithmOperationFlags,
    ) -> windows_core::Result<ICspStatus> {
        self.not_implemented()
    }
}

impl ICspInformations_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<ICspInformation> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, ICspInformation>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAvailableCsps(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ItemByName(
        &self,
        strname: &windows_core::BSTR,
    ) -> windows_core::Result<ICspInformation> {
        self.not_implemented()
    }
    fn GetCspStatusFromProviderName(
        &self,
        strprovidername: &windows_core::BSTR,
        legacykeyspec: X509KeySpec,
    ) -> windows_core::Result<ICspStatus> {
        self.not_implemented()
    }
    fn GetCspStatusesFromOperations(
        &self,
        operations: AlgorithmOperationFlags,
        pcspinformation: windows_core::Ref<'_, ICspInformation>,
    ) -> windows_core::Result<ICspStatuses> {
        self.not_implemented()
    }
    fn GetEncryptionCspAlgorithms(
        &self,
        pcspinformation: windows_core::Ref<'_, ICspInformation>,
    ) -> windows_core::Result<ICspAlgorithms> {
        self.not_implemented()
    }
    fn GetHashAlgorithms(
        &self,
        pcspinformation: windows_core::Ref<'_, ICspInformation>,
    ) -> windows_core::Result<IObjectIds> {
        self.not_implemented()
    }
}

impl ICspStatus_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        pcsp: windows_core::Ref<'_, ICspInformation>,
        palgorithm: windows_core::Ref<'_, ICspAlgorithm>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Ordinal(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOrdinal(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CspAlgorithm(&self) -> windows_core::Result<ICspAlgorithm> {
        self.not_implemented()
    }
    fn CspInformation(&self) -> windows_core::Result<ICspInformation> {
        self.not_implemented()
    }
    fn EnrollmentStatus(&self) -> windows_core::Result<IX509EnrollmentStatus> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICspStatuses_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<ICspStatus> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, ICspStatus>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ItemByName(
        &self,
        strcspname: &windows_core::BSTR,
        stralgorithmname: &windows_core::BSTR,
    ) -> windows_core::Result<ICspStatus> {
        self.not_implemented()
    }
    fn get_ItemByOrdinal(&self, ordinal: i32) -> windows_core::Result<ICspStatus> {
        self.not_implemented()
    }
    fn get_ItemByOperations(
        &self,
        strcspname: &windows_core::BSTR,
        stralgorithmname: &windows_core::BSTR,
        operations: AlgorithmOperationFlags,
    ) -> windows_core::Result<ICspStatus> {
        self.not_implemented()
    }
    fn get_ItemByProvider(
        &self,
        pcspstatus: windows_core::Ref<'_, ICspStatus>,
    ) -> windows_core::Result<ICspStatus> {
        self.not_implemented()
    }
}

impl IEnroll_Impl for CertificatesContractMock_Impl {
    fn createFilePKCS10WStr(
        &self,
        dnname: &windows_core::PCWSTR,
        usage: &windows_core::PCWSTR,
        wszpkcs10filename: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn acceptFilePKCS7WStr(
        &self,
        wszpkcs7filename: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn createPKCS10WStr(
        &self,
        dnname: &windows_core::PCWSTR,
        usage: &windows_core::PCWSTR,
        ppkcs10blob: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn acceptPKCS7Blob(
        &self,
        pblobpkcs7: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getCertContextFromPKCS7(
        &self,
        pblobpkcs7: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> *mut windows::Win32::Security::Cryptography::CERT_CONTEXT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn getMyStore(&self) -> windows::Win32::Security::Cryptography::HCERTSTORE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn getCAStore(&self) -> windows::Win32::Security::Cryptography::HCERTSTORE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn getROOTHStore(&self) -> windows::Win32::Security::Cryptography::HCERTSTORE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn enumProvidersWStr(
        &self,
        dwindex: i32,
        dwflags: i32,
        pbstrprovname: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn enumContainersWStr(
        &self,
        dwindex: i32,
        pbstr: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn freeRequestInfoBlob(
        &self,
        pkcs7orpkcs10: &windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MyStoreNameWStr(&self, szwname: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMyStoreNameWStr(&self, szwname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MyStoreTypeWStr(&self, szwtype: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMyStoreTypeWStr(&self, szwtype: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MyStoreFlags(&self, pdwflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetMyStoreFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CAStoreNameWStr(&self, szwname: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCAStoreNameWStr(&self, szwname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CAStoreTypeWStr(&self, szwtype: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCAStoreTypeWStr(&self, szwtype: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CAStoreFlags(&self, pdwflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCAStoreFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootStoreNameWStr(&self, szwname: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRootStoreNameWStr(&self, szwname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootStoreTypeWStr(&self, szwtype: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRootStoreTypeWStr(&self, szwtype: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RootStoreFlags(&self, pdwflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRootStoreFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestStoreNameWStr(&self, szwname: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRequestStoreNameWStr(&self, szwname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestStoreTypeWStr(&self, szwtype: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRequestStoreTypeWStr(&self, szwtype: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestStoreFlags(&self, pdwflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRequestStoreFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContainerNameWStr(
        &self,
        szwcontainer: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetContainerNameWStr(
        &self,
        szwcontainer: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProviderNameWStr(&self, szwprovider: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProviderNameWStr(&self, szwprovider: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProviderType(&self, pdwtype: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProviderType(&self, dwtype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeySpec(&self, pdw: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetKeySpec(&self, dw: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProviderFlags(&self, pdwflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetProviderFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UseExistingKeySet(
        &self,
        fuseexistingkeys: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUseExistingKeySet(
        &self,
        fuseexistingkeys: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenKeyFlags(&self, pdwflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetGenKeyFlags(&self, dwflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteRequestCert(&self, fdelete: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDeleteRequestCert(&self, fdelete: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteCertToUserDS(&self, fbool: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWriteCertToUserDS(&self, fbool: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableT61DNEncoding(&self, fbool: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnableT61DNEncoding(&self, fbool: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteCertToCSP(&self, fbool: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetWriteCertToCSP(&self, fbool: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SPCFileNameWStr(&self, szw: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSPCFileNameWStr(&self, szw: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PVKFileNameWStr(&self, szw: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPVKFileNameWStr(&self, szw: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HashAlgorithmWStr(&self, szw: *mut windows_core::PWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHashAlgorithmWStr(&self, szw: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RenewalCertificate(
        &self,
        ppcertcontext: *mut *mut windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRenewalCertificate(
        &self,
        pcertcontext: *const windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddCertTypeToRequestWStr(&self, szw: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddNameValuePairToSignatureWStr(
        &self,
        name: &windows_core::PCWSTR,
        value: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddExtensionsToRequest(
        &self,
        pcertextensions: *mut windows::Win32::Security::Cryptography::CERT_EXTENSIONS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAuthenticatedAttributesToPKCS7Request(
        &self,
        pattributes: *mut windows::Win32::Security::Cryptography::CRYPT_ATTRIBUTES,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreatePKCS7RequestFromRequest(
        &self,
        prequest: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
        psigningcertcontext: *const windows::Win32::Security::Cryptography::CERT_CONTEXT,
        ppkcs7blob: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnroll2_Impl for CertificatesContractMock_Impl {
    fn InstallPKCS7Blob(
        &self,
        pblobpkcs7: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSupportedKeySpec(&self, pdwkeyspec: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeyLen(
        &self,
        fmin: windows_core::BOOL,
        fexchange: windows_core::BOOL,
        pdwkeysize: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumAlgs(
        &self,
        dwindex: i32,
        algclass: i32,
        pdwalgid: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAlgNameWStr(
        &self,
        algid: i32,
        ppwsz: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetReuseHardwareKeyIfUnableToGenNew(
        &self,
        freusehardwarekeyifunabletogennew: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReuseHardwareKeyIfUnableToGenNew(
        &self,
        freusehardwarekeyifunabletogennew: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHashAlgID(&self, hashalgid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HashAlgID(&self, hashalgid: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHStoreMy(
        &self,
        hstore: windows::Win32::Security::Cryptography::HCERTSTORE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHStoreCA(
        &self,
        hstore: windows::Win32::Security::Cryptography::HCERTSTORE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHStoreROOT(
        &self,
        hstore: windows::Win32::Security::Cryptography::HCERTSTORE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetHStoreRequest(
        &self,
        hstore: windows::Win32::Security::Cryptography::HCERTSTORE,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLimitExchangeKeyToEncipherment(
        &self,
        flimitexchangekeytoencipherment: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LimitExchangeKeyToEncipherment(
        &self,
        flimitexchangekeytoencipherment: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetEnableSMIMECapabilities(
        &self,
        fenablesmimecapabilities: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnableSMIMECapabilities(
        &self,
        fenablesmimecapabilities: *mut windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnroll4_Impl for CertificatesContractMock_Impl {
    fn SetThumbPrintWStr(
        &self,
        thumbprintblob: &windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThumbPrintWStr(
        &self,
        thumbprintblob: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPrivateKeyArchiveCertificate(
        &self,
        pprivatekeyarchivecert: *const windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPrivateKeyArchiveCertificate(
        &self,
    ) -> *mut windows::Win32::Security::Cryptography::CERT_CONTEXT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn binaryBlobToString(
        &self,
        flags: i32,
        pblobbinary: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
        ppwszstring: *mut windows_core::PWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn stringToBinaryBlob(
        &self,
        flags: i32,
        pwszstring: &windows_core::PCWSTR,
        pblobbinary: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
        pdwskip: *mut i32,
        pdwflags: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addExtensionToRequestWStr(
        &self,
        flags: i32,
        pwszname: &windows_core::PCWSTR,
        pblobvalue: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addAttributeToRequestWStr(
        &self,
        flags: i32,
        pwszname: &windows_core::PCWSTR,
        pblobvalue: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addNameValuePairToRequestWStr(
        &self,
        flags: i32,
        pwszname: &windows_core::PCWSTR,
        pwszvalue: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn resetExtensions(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn resetAttributes(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn createRequestWStr(
        &self,
        flags: CERT_CREATE_REQUEST_FLAGS,
        pwszdnname: &windows_core::PCWSTR,
        pwszusage: &windows_core::PCWSTR,
        pblobrequest: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn createFileRequestWStr(
        &self,
        flags: CERT_CREATE_REQUEST_FLAGS,
        pwszdnname: &windows_core::PCWSTR,
        pwszusage: &windows_core::PCWSTR,
        pwszrequestfilename: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn acceptResponseBlob(
        &self,
        pblobresponse: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn acceptFileResponseWStr(
        &self,
        pwszresponsefilename: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getCertContextFromResponseBlob(
        &self,
        pblobresponse: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
        ppcertcontext: *mut *mut windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getCertContextFromFileResponseWStr(
        &self,
        pwszresponsefilename: &windows_core::PCWSTR,
        ppcertcontext: *mut *mut windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn createPFXWStr(
        &self,
        pwszpassword: &windows_core::PCWSTR,
        pblobpfx: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn createFilePFXWStr(
        &self,
        pwszpassword: &windows_core::PCWSTR,
        pwszpfxfilename: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn setPendingRequestInfoWStr(
        &self,
        lrequestid: i32,
        pwszcadns: &windows_core::PCWSTR,
        pwszcaname: &windows_core::PCWSTR,
        pwszfriendlyname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn enumPendingRequestWStr(
        &self,
        lindex: i32,
        ldesiredproperty: PENDING_REQUEST_DESIRED_PROPERTY,
        ppproperty: *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn removePendingRequestWStr(
        &self,
        thumbprintblob: &windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetKeyLenEx(
        &self,
        lsizespec: XEKL_KEYSIZE,
        lkeyspec: XEKL_KEYSPEC,
        pdwkeysize: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstallPKCS7BlobEx(
        &self,
        pblobpkcs7: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
        plcertinstalled: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddCertTypeToRequestWStrEx(
        &self,
        ltype: ADDED_CERT_TYPE,
        pwszoidorname: &windows_core::PCWSTR,
        lmajorversion: i32,
        fminorversion: windows_core::BOOL,
        lminorversion: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn getProviderTypeWStr(
        &self,
        pwszprovname: &windows_core::PCWSTR,
        plprovtype: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn addBlobPropertyToCertificateWStr(
        &self,
        lpropertyid: i32,
        lreserved: i32,
        pblobproperty: *mut windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSignerCertificate(
        &self,
        psignercert: *const windows::Win32::Security::Cryptography::CERT_CONTEXT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetClientId(&self, lclientid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientId(&self, plclientid: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetIncludeSubjectKeyID(&self, finclude: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IncludeSubjectKeyID(&self, pfinclude: *mut windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IEnumCERTVIEWATTRIBUTE_Impl for CertificatesContractMock_Impl {
    fn Next(&self, pindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self, pstrout: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValue(&self, pstrout: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumCERTVIEWATTRIBUTE> {
        self.not_implemented()
    }
}

impl IEnumCERTVIEWCOLUMN_Impl for CertificatesContractMock_Impl {
    fn Next(&self, pindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self, pstrout: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplayName(&self, pstrout: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetType(&self, ptype: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsIndexed(&self, pindexed: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMaxLength(&self, pmaxlength: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValue(
        &self,
        flags: ENUM_CERT_COLUMN_VALUE_FLAGS,
        pvarvalue: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumCERTVIEWCOLUMN> {
        self.not_implemented()
    }
}

impl IEnumCERTVIEWEXTENSION_Impl for CertificatesContractMock_Impl {
    fn Next(&self, pindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetName(&self, pstrout: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFlags(&self, pflags: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetValue(
        &self,
        r#type: CERT_PROPERTY_TYPE,
        flags: ENUM_CERT_COLUMN_VALUE_FLAGS,
        pvarvalue: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Skip(&self, celt: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumCERTVIEWEXTENSION> {
        self.not_implemented()
    }
}

impl IEnumCERTVIEWROW_Impl for CertificatesContractMock_Impl {
    fn Next(&self, pindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumCertViewColumn(&self) -> windows_core::Result<IEnumCERTVIEWCOLUMN> {
        self.not_implemented()
    }
    fn EnumCertViewAttribute(&self, flags: i32) -> windows_core::Result<IEnumCERTVIEWATTRIBUTE> {
        self.not_implemented()
    }
    fn EnumCertViewExtension(&self, flags: i32) -> windows_core::Result<IEnumCERTVIEWEXTENSION> {
        self.not_implemented()
    }
    fn Skip(&self, celt: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clone(&self) -> windows_core::Result<IEnumCERTVIEWROW> {
        self.not_implemented()
    }
    fn GetMaxIndex(&self, pindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl INDESPolicy_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Uninitialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateChallenge(
        &self,
        pwsztemplate: &windows_core::PCWSTR,
        pwszparams: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn VerifyRequest(
        &self,
        pctbrequest: *mut CERTTRANSBLOB,
        pctbsigningcertencoded: *mut CERTTRANSBLOB,
        pwsztemplate: &windows_core::PCWSTR,
        pwsztransactionid: &windows_core::PCWSTR,
    ) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn Notify(
        &self,
        pwszchallenge: &windows_core::PCWSTR,
        pwsztransactionid: &windows_core::PCWSTR,
        disposition: X509SCEPDisposition,
        lasthresult: i32,
        pctbissuedcertencoded: *mut CERTTRANSBLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOCSPAdmin_Impl for CertificatesContractMock_Impl {
    fn OCSPServiceProperties(&self) -> windows_core::Result<IOCSPPropertyCollection> {
        self.not_implemented()
    }
    fn OCSPCAConfigurationCollection(
        &self,
    ) -> windows_core::Result<IOCSPCAConfigurationCollection> {
        self.not_implemented()
    }
    fn GetConfiguration(
        &self,
        bstrservername: &windows_core::BSTR,
        bforce: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConfiguration(
        &self,
        bstrservername: &windows_core::BSTR,
        bforce: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMyRoles(&self, bstrservername: &windows_core::BSTR) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Ping(&self, bstrservername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSecurity(
        &self,
        bstrservername: &windows_core::BSTR,
        bstrval: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSecurity(
        &self,
        bstrservername: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetSigningCertificates(
        &self,
        bstrservername: &windows_core::BSTR,
        pcacertvar: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetHashAlgorithms(
        &self,
        bstrservername: &windows_core::BSTR,
        bstrcaid: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IOCSPCAConfiguration_Impl for CertificatesContractMock_Impl {
    fn Identifier(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CACertificate(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn HashAlgorithm(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetHashAlgorithm(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SigningFlags(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetSigningFlags(&self, newval: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SigningCertificate(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSigningCertificate(
        &self,
        newval: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReminderDuration(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetReminderDuration(&self, newval: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ErrorCode(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CSPName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn KeySpec(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ProviderCLSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetProviderCLSID(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProviderProperties(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProviderProperties(
        &self,
        newval: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Modified(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn LocalRevocationInformation(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetLocalRevocationInformation(
        &self,
        newval: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SigningCertificateTemplate(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSigningCertificateTemplate(
        &self,
        newval: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CAConfig(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCAConfig(&self, newval: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOCSPCAConfigurationCollection_Impl for CertificatesContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_ItemByName(
        &self,
        bstridentifier: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CreateCAConfiguration(
        &self,
        bstridentifier: &windows_core::BSTR,
        varcacert: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IOCSPCAConfiguration> {
        self.not_implemented()
    }
    fn DeleteCAConfiguration(
        &self,
        bstridentifier: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IOCSPProperty_Impl for CertificatesContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValue(
        &self,
        newval: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Modified(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
}

impl IOCSPPropertyCollection_Impl for CertificatesContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn get_Item(
        &self,
        index: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_ItemByName(
        &self,
        bstrpropname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn CreateProperty(
        &self,
        bstrpropname: &windows_core::BSTR,
        pvarpropvalue: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<IOCSPProperty> {
        self.not_implemented()
    }
    fn DeleteProperty(&self, bstrpropname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromProperties(
        &self,
        pvarproperties: *const windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAllProperties(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IObjectId_Impl for CertificatesContractMock_Impl {
    fn InitializeFromName(&self, name: CERTENROLL_OBJECTID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromValue(&self, strvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromAlgorithmName(
        &self,
        groupid: ObjectIdGroupId,
        keyflags: ObjectIdPublicKeyFlags,
        algflags: AlgorithmFlags,
        stralgorithmname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<CERTENROLL_OBJECTID> {
        self.not_implemented()
    }
    fn FriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFriendlyName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetAlgorithmName(
        &self,
        groupid: ObjectIdGroupId,
        keyflags: ObjectIdPublicKeyFlags,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IObjectIds_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, IObjectId>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRange(&self, pvalue: windows_core::Ref<'_, IObjectIds>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPolicyQualifier_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        strqualifier: &windows_core::BSTR,
        r#type: PolicyQualifierType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectId(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn Qualifier(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<PolicyQualifierType> {
        self.not_implemented()
    }
    fn get_RawData(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IPolicyQualifiers_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<IPolicyQualifier> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, IPolicyQualifier>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISignerCertificate_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        machinecontext: windows::Win32::Foundation::VARIANT_BOOL,
        verifytype: X509PrivateKeyVerify,
        encoding: EncodingType,
        strcertificate: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Certificate(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PrivateKey(&self) -> windows_core::Result<IX509PrivateKey> {
        self.not_implemented()
    }
    fn Silent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSilent(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParentWindow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetParentWindow(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UIContextMessage(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetUIContextMessage(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPin(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignatureInformation(&self) -> windows_core::Result<IX509SignatureInformation> {
        self.not_implemented()
    }
}

impl ISignerCertificates_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<ISignerCertificate> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, ISignerCertificate>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Find(
        &self,
        psignercert: windows_core::Ref<'_, ISignerCertificate>,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl ISmimeCapabilities_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<ISmimeCapability> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, ISmimeCapability>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddFromCsp(
        &self,
        pvalue: windows_core::Ref<'_, ICspInformation>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAvailableSmimeCapabilities(
        &self,
        machinecontext: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl ISmimeCapability_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        pobjectid: windows_core::Ref<'_, IObjectId>,
        bitcount: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectId(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn BitCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IX500DistinguishedName_Impl for CertificatesContractMock_Impl {
    fn Decode(
        &self,
        strencodedname: &windows_core::BSTR,
        encoding: EncodingType,
        nameflags: X500NameFlags,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Encode(
        &self,
        strname: &windows_core::BSTR,
        nameflags: X500NameFlags,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_EncodedName(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509Attribute_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        pobjectid: windows_core::Ref<'_, IObjectId>,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectId(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn get_RawData(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509AttributeArchiveKey_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        pkey: windows_core::Ref<'_, IX509PrivateKey>,
        encoding: EncodingType,
        strcaxcert: &windows_core::BSTR,
        palgorithm: windows_core::Ref<'_, IObjectId>,
        encryptionstrength: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_EncryptedKeyBlob(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EncryptionAlgorithm(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn EncryptionStrength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IX509AttributeArchiveKeyHash_Impl for CertificatesContractMock_Impl {
    fn InitializeEncodeFromEncryptedKeyBlob(
        &self,
        encoding: EncodingType,
        strencryptedkeyblob: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_EncryptedKeyHashBlob(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509AttributeClientId_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        clientid: RequestClientInfoClientId,
        strmachinednsname: &windows_core::BSTR,
        strusersamname: &windows_core::BSTR,
        strprocessname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientId(&self) -> windows_core::Result<RequestClientInfoClientId> {
        self.not_implemented()
    }
    fn MachineDnsName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserSamName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ProcessName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509AttributeCspProvider_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        keyspec: X509KeySpec,
        strprovidername: &windows_core::BSTR,
        encoding: EncodingType,
        strsignature: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeySpec(&self) -> windows_core::Result<X509KeySpec> {
        self.not_implemented()
    }
    fn ProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_Signature(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509AttributeExtensions_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        pextensions: windows_core::Ref<'_, IX509Extensions>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn X509Extensions(&self) -> windows_core::Result<IX509Extensions> {
        self.not_implemented()
    }
}

impl IX509AttributeOSVersion_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(&self, strosversion: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OSVersion(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509AttributeRenewalCertificate_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        encoding: EncodingType,
        strcert: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_RenewalCertificate(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509Attributes_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<IX509Attribute> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, IX509Attribute>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509CertificateRequest_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self, context: X509CertificateEnrollmentContext) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Encode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetForEncode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInnerRequest(
        &self,
        level: InnerRequestLevel,
    ) -> windows_core::Result<IX509CertificateRequest> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<X509RequestType> {
        self.not_implemented()
    }
    fn EnrollmentContext(&self) -> windows_core::Result<X509CertificateEnrollmentContext> {
        self.not_implemented()
    }
    fn Silent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSilent(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParentWindow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetParentWindow(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UIContextMessage(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetUIContextMessage(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SuppressDefaults(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSuppressDefaults(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_RenewalCertificate(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_RenewalCertificate(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClientId(&self) -> windows_core::Result<RequestClientInfoClientId> {
        self.not_implemented()
    }
    fn SetClientId(&self, value: RequestClientInfoClientId) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CspInformations(&self) -> windows_core::Result<ICspInformations> {
        self.not_implemented()
    }
    fn SetCspInformations(
        &self,
        pvalue: windows_core::Ref<'_, ICspInformations>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HashAlgorithm(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn SetHashAlgorithm(
        &self,
        pvalue: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AlternateSignatureAlgorithm(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAlternateSignatureAlgorithm(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_RawData(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509CertificateRequestCertificate_Impl for CertificatesContractMock_Impl {
    fn CheckPublicKeySignature(
        &self,
        ppublickey: windows_core::Ref<'_, IX509PublicKey>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Issuer(&self) -> windows_core::Result<IX500DistinguishedName> {
        self.not_implemented()
    }
    fn SetIssuer(
        &self,
        pvalue: windows_core::Ref<'_, IX500DistinguishedName>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotBefore(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetNotBefore(&self, value: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotAfter(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetNotAfter(&self, value: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SerialNumber(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_SerialNumber(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignerCertificate(&self) -> windows_core::Result<ISignerCertificate> {
        self.not_implemented()
    }
    fn SetSignerCertificate(
        &self,
        pvalue: windows_core::Ref<'_, ISignerCertificate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509CertificateRequestPkcs10_Impl for CertificatesContractMock_Impl {
    fn InitializeFromTemplateName(
        &self,
        context: X509CertificateEnrollmentContext,
        strtemplatename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromPrivateKey(
        &self,
        context: X509CertificateEnrollmentContext,
        pprivatekey: windows_core::Ref<'_, IX509PrivateKey>,
        strtemplatename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromPublicKey(
        &self,
        context: X509CertificateEnrollmentContext,
        ppublickey: windows_core::Ref<'_, IX509PublicKey>,
        strtemplatename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromCertificate(
        &self,
        context: X509CertificateEnrollmentContext,
        strcertificate: &windows_core::BSTR,
        encoding: EncodingType,
        inheritoptions: X509RequestInheritOptions,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        strencodeddata: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckSignature(
        &self,
        allowedsignaturetypes: Pkcs10AllowedSignatureTypes,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsSmartCard(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn TemplateObjectId(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn PublicKey(&self) -> windows_core::Result<IX509PublicKey> {
        self.not_implemented()
    }
    fn PrivateKey(&self) -> windows_core::Result<IX509PrivateKey> {
        self.not_implemented()
    }
    fn NullSigned(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn ReuseKey(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn get_OldCertificate(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Subject(&self) -> windows_core::Result<IX500DistinguishedName> {
        self.not_implemented()
    }
    fn SetSubject(
        &self,
        pvalue: windows_core::Ref<'_, IX500DistinguishedName>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CspStatuses(&self) -> windows_core::Result<ICspStatuses> {
        self.not_implemented()
    }
    fn SmimeCapabilities(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSmimeCapabilities(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignatureInformation(&self) -> windows_core::Result<IX509SignatureInformation> {
        self.not_implemented()
    }
    fn KeyContainerNamePrefix(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetKeyContainerNamePrefix(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CryptAttributes(&self) -> windows_core::Result<ICryptAttributes> {
        self.not_implemented()
    }
    fn X509Extensions(&self) -> windows_core::Result<IX509Extensions> {
        self.not_implemented()
    }
    fn CriticalExtensions(&self) -> windows_core::Result<IObjectIds> {
        self.not_implemented()
    }
    fn SuppressOids(&self) -> windows_core::Result<IObjectIds> {
        self.not_implemented()
    }
    fn get_RawDataToBeSigned(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_Signature(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCspStatuses(&self, keyspec: X509KeySpec) -> windows_core::Result<ICspStatuses> {
        self.not_implemented()
    }
}

impl IX509CertificateRequestCertificate2_Impl for CertificatesContractMock_Impl {
    fn InitializeFromTemplate(
        &self,
        context: X509CertificateEnrollmentContext,
        ppolicyserver: windows_core::Ref<'_, IX509EnrollmentPolicyServer>,
        ptemplate: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromPrivateKeyTemplate(
        &self,
        context: X509CertificateEnrollmentContext,
        pprivatekey: windows_core::Ref<'_, IX509PrivateKey>,
        ppolicyserver: windows_core::Ref<'_, IX509EnrollmentPolicyServer>,
        ptemplate: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PolicyServer(&self) -> windows_core::Result<IX509EnrollmentPolicyServer> {
        self.not_implemented()
    }
    fn Template(&self) -> windows_core::Result<IX509CertificateTemplate> {
        self.not_implemented()
    }
}

impl IX509CertificateRequestCmc_Impl for CertificatesContractMock_Impl {
    fn InitializeFromInnerRequestTemplateName(
        &self,
        pinnerrequest: windows_core::Ref<'_, IX509CertificateRequest>,
        strtemplatename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TemplateObjectId(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn NullSigned(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn CryptAttributes(&self) -> windows_core::Result<ICryptAttributes> {
        self.not_implemented()
    }
    fn NameValuePairs(&self) -> windows_core::Result<IX509NameValuePairs> {
        self.not_implemented()
    }
    fn X509Extensions(&self) -> windows_core::Result<IX509Extensions> {
        self.not_implemented()
    }
    fn CriticalExtensions(&self) -> windows_core::Result<IObjectIds> {
        self.not_implemented()
    }
    fn SuppressOids(&self) -> windows_core::Result<IObjectIds> {
        self.not_implemented()
    }
    fn TransactionId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetTransactionId(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SenderNonce(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_SenderNonce(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignatureInformation(&self) -> windows_core::Result<IX509SignatureInformation> {
        self.not_implemented()
    }
    fn ArchivePrivateKey(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetArchivePrivateKey(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_KeyArchivalCertificate(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_KeyArchivalCertificate(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncryptionAlgorithm(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn SetEncryptionAlgorithm(
        &self,
        pvalue: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncryptionStrength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEncryptionStrength(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_EncryptedKeyHash(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SignerCertificates(&self) -> windows_core::Result<ISignerCertificates> {
        self.not_implemented()
    }
}

impl IX509CertificateRequestPkcs7_Impl for CertificatesContractMock_Impl {
    fn InitializeFromTemplateName(
        &self,
        context: X509CertificateEnrollmentContext,
        strtemplatename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromCertificate(
        &self,
        context: X509CertificateEnrollmentContext,
        renewalrequest: windows::Win32::Foundation::VARIANT_BOOL,
        strcertificate: &windows_core::BSTR,
        encoding: EncodingType,
        inheritoptions: X509RequestInheritOptions,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromInnerRequest(
        &self,
        pinnerrequest: windows_core::Ref<'_, IX509CertificateRequest>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        strencodeddata: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequesterName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRequesterName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignerCertificate(&self) -> windows_core::Result<ISignerCertificate> {
        self.not_implemented()
    }
    fn SetSignerCertificate(
        &self,
        pvalue: windows_core::Ref<'_, ISignerCertificate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509CertificateRequestCmc2_Impl for CertificatesContractMock_Impl {
    fn InitializeFromTemplate(
        &self,
        context: X509CertificateEnrollmentContext,
        ppolicyserver: windows_core::Ref<'_, IX509EnrollmentPolicyServer>,
        ptemplate: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromInnerRequestTemplate(
        &self,
        pinnerrequest: windows_core::Ref<'_, IX509CertificateRequest>,
        ppolicyserver: windows_core::Ref<'_, IX509EnrollmentPolicyServer>,
        ptemplate: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PolicyServer(&self) -> windows_core::Result<IX509EnrollmentPolicyServer> {
        self.not_implemented()
    }
    fn Template(&self) -> windows_core::Result<IX509CertificateTemplate> {
        self.not_implemented()
    }
    fn CheckSignature(
        &self,
        allowedsignaturetypes: Pkcs10AllowedSignatureTypes,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckCertificateSignature(
        &self,
        psignercertificate: windows_core::Ref<'_, ISignerCertificate>,
        validatecertificatechain: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509CertificateRequestPkcs10V2_Impl for CertificatesContractMock_Impl {
    fn InitializeFromTemplate(
        &self,
        context: X509CertificateEnrollmentContext,
        ppolicyserver: windows_core::Ref<'_, IX509EnrollmentPolicyServer>,
        ptemplate: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromPrivateKeyTemplate(
        &self,
        context: X509CertificateEnrollmentContext,
        pprivatekey: windows_core::Ref<'_, IX509PrivateKey>,
        ppolicyserver: windows_core::Ref<'_, IX509EnrollmentPolicyServer>,
        ptemplate: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromPublicKeyTemplate(
        &self,
        context: X509CertificateEnrollmentContext,
        ppublickey: windows_core::Ref<'_, IX509PublicKey>,
        ppolicyserver: windows_core::Ref<'_, IX509EnrollmentPolicyServer>,
        ptemplate: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PolicyServer(&self) -> windows_core::Result<IX509EnrollmentPolicyServer> {
        self.not_implemented()
    }
    fn Template(&self) -> windows_core::Result<IX509CertificateTemplate> {
        self.not_implemented()
    }
}

impl IX509CertificateRequestPkcs10V3_Impl for CertificatesContractMock_Impl {
    fn AttestPrivateKey(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAttestPrivateKey(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AttestationEncryptionCertificate(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_AttestationEncryptionCertificate(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncryptionAlgorithm(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn SetEncryptionAlgorithm(
        &self,
        pvalue: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EncryptionStrength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEncryptionStrength(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChallengePassword(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetChallengePassword(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NameValuePairs(&self) -> windows_core::Result<IX509NameValuePairs> {
        self.not_implemented()
    }
}

impl IX509CertificateRequestPkcs10V4_Impl for CertificatesContractMock_Impl {
    fn ClaimType(&self) -> windows_core::Result<KeyAttestationClaimType> {
        self.not_implemented()
    }
    fn SetClaimType(&self, value: KeyAttestationClaimType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AttestPrivateKeyPreferred(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAttestPrivateKeyPreferred(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509CertificateRequestPkcs7V2_Impl for CertificatesContractMock_Impl {
    fn InitializeFromTemplate(
        &self,
        context: X509CertificateEnrollmentContext,
        ppolicyserver: windows_core::Ref<'_, IX509EnrollmentPolicyServer>,
        ptemplate: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PolicyServer(&self) -> windows_core::Result<IX509EnrollmentPolicyServer> {
        self.not_implemented()
    }
    fn Template(&self) -> windows_core::Result<IX509CertificateTemplate> {
        self.not_implemented()
    }
    fn CheckCertificateSignature(
        &self,
        validatecertificatechain: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509CertificateRevocationList_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        strencodeddata: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Encode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetForEncode(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckPublicKeySignature(
        &self,
        ppublickey: windows_core::Ref<'_, IX509PublicKey>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CheckSignature(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Issuer(&self) -> windows_core::Result<IX500DistinguishedName> {
        self.not_implemented()
    }
    fn SetIssuer(
        &self,
        pvalue: windows_core::Ref<'_, IX500DistinguishedName>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ThisUpdate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetThisUpdate(&self, value: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NextUpdate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetNextUpdate(&self, value: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn X509CRLEntries(&self) -> windows_core::Result<IX509CertificateRevocationListEntries> {
        self.not_implemented()
    }
    fn X509Extensions(&self) -> windows_core::Result<IX509Extensions> {
        self.not_implemented()
    }
    fn CriticalExtensions(&self) -> windows_core::Result<IObjectIds> {
        self.not_implemented()
    }
    fn SignerCertificate(&self) -> windows_core::Result<ISignerCertificate> {
        self.not_implemented()
    }
    fn SetSignerCertificate(
        &self,
        pvalue: windows_core::Ref<'_, ISignerCertificate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_CRLNumber(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_CRLNumber(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CAVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCAVersion(&self, pvalue: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BaseCRL(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn NullSigned(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn HashAlgorithm(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn SetHashAlgorithm(
        &self,
        pvalue: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AlternateSignatureAlgorithm(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAlternateSignatureAlgorithm(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SignatureInformation(&self) -> windows_core::Result<IX509SignatureInformation> {
        self.not_implemented()
    }
    fn get_RawData(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_RawDataToBeSigned(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_Signature(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509CertificateRevocationListEntries_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(
        &self,
        index: i32,
    ) -> windows_core::Result<IX509CertificateRevocationListEntry> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(
        &self,
        pval: windows_core::Ref<'_, IX509CertificateRevocationListEntry>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_IndexBySerialNumber(
        &self,
        encoding: EncodingType,
        serialnumber: &windows_core::BSTR,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AddRange(
        &self,
        pvalue: windows_core::Ref<'_, IX509CertificateRevocationListEntries>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509CertificateRevocationListEntry_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        encoding: EncodingType,
        serialnumber: &windows_core::BSTR,
        revocationdate: f64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SerialNumber(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RevocationDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn RevocationReason(&self) -> windows_core::Result<CRLRevocationReason> {
        self.not_implemented()
    }
    fn SetRevocationReason(&self, value: CRLRevocationReason) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn X509Extensions(&self) -> windows_core::Result<IX509Extensions> {
        self.not_implemented()
    }
    fn CriticalExtensions(&self) -> windows_core::Result<IObjectIds> {
        self.not_implemented()
    }
}

impl IX509CertificateTemplate_Impl for CertificatesContractMock_Impl {
    fn get_Property(
        &self,
        property: EnrollmentTemplateProperty,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IX509CertificateTemplateWritable_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        pvalue: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(
        &self,
        commitflags: CommitTemplateFlags,
        strservercontext: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Property(
        &self,
        property: EnrollmentTemplateProperty,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn put_Property(
        &self,
        property: EnrollmentTemplateProperty,
        value: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Template(&self) -> windows_core::Result<IX509CertificateTemplate> {
        self.not_implemented()
    }
}

impl IX509CertificateTemplates_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<IX509CertificateTemplate> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(
        &self,
        pval: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_ItemByName(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<IX509CertificateTemplate> {
        self.not_implemented()
    }
    fn get_ItemByOid(
        &self,
        poid: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<IX509CertificateTemplate> {
        self.not_implemented()
    }
}

impl IX509EndorsementKey_Impl for CertificatesContractMock_Impl {
    fn ProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetProviderName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Opened(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn AddCertificate(
        &self,
        encoding: EncodingType,
        strcertificate: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveCertificate(
        &self,
        encoding: EncodingType,
        strcertificate: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCertificateByIndex(
        &self,
        manufactureronly: windows::Win32::Foundation::VARIANT_BOOL,
        dwindex: i32,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCertificateCount(
        &self,
        manufactureronly: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ExportPublicKey(&self) -> windows_core::Result<IX509PublicKey> {
        self.not_implemented()
    }
    fn Open(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509Enrollment_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self, context: X509CertificateEnrollmentContext) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromTemplateName(
        &self,
        context: X509CertificateEnrollmentContext,
        strtemplatename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromRequest(
        &self,
        prequest: windows_core::Ref<'_, IX509CertificateRequest>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateRequest(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Enroll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstallResponse(
        &self,
        restrictions: InstallResponseRestrictionFlags,
        strresponse: &windows_core::BSTR,
        encoding: EncodingType,
        strpassword: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreatePFX(
        &self,
        strpassword: &windows_core::BSTR,
        exportoptions: PFXExportOptions,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Request(&self) -> windows_core::Result<IX509CertificateRequest> {
        self.not_implemented()
    }
    fn Silent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSilent(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParentWindow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetParentWindow(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NameValuePairs(&self) -> windows_core::Result<IX509NameValuePairs> {
        self.not_implemented()
    }
    fn EnrollmentContext(&self) -> windows_core::Result<X509CertificateEnrollmentContext> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<IX509EnrollmentStatus> {
        self.not_implemented()
    }
    fn get_Certificate(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_Response(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CertificateFriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCertificateFriendlyName(
        &self,
        strvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CertificateDescription(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCertificateDescription(&self, strvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequestId(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn CAConfigString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509Enrollment2_Impl for CertificatesContractMock_Impl {
    fn InitializeFromTemplate(
        &self,
        context: X509CertificateEnrollmentContext,
        ppolicyserver: windows_core::Ref<'_, IX509EnrollmentPolicyServer>,
        ptemplate: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InstallResponse2(
        &self,
        restrictions: InstallResponseRestrictionFlags,
        strresponse: &windows_core::BSTR,
        encoding: EncodingType,
        strpassword: &windows_core::BSTR,
        strenrollmentpolicyserverurl: &windows_core::BSTR,
        strenrollmentpolicyserverid: &windows_core::BSTR,
        enrollmentpolicyserverflags: PolicyServerUrlFlags,
        authflags: X509EnrollmentAuthFlags,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PolicyServer(&self) -> windows_core::Result<IX509EnrollmentPolicyServer> {
        self.not_implemented()
    }
    fn Template(&self) -> windows_core::Result<IX509CertificateTemplate> {
        self.not_implemented()
    }
    fn RequestIdString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509EnrollmentHelper_Impl for CertificatesContractMock_Impl {
    fn AddPolicyServer(
        &self,
        strenrollmentpolicyserveruri: &windows_core::BSTR,
        strenrollmentpolicyid: &windows_core::BSTR,
        enrollmentpolicyserverflags: PolicyServerUrlFlags,
        authflags: X509EnrollmentAuthFlags,
        strcredential: &windows_core::BSTR,
        strpassword: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddEnrollmentServer(
        &self,
        strenrollmentserveruri: &windows_core::BSTR,
        authflags: X509EnrollmentAuthFlags,
        strcredential: &windows_core::BSTR,
        strpassword: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enroll(
        &self,
        strenrollmentpolicyserveruri: &windows_core::BSTR,
        strtemplatename: &windows_core::BSTR,
        encoding: EncodingType,
        enrollflags: WebEnrollmentFlags,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Initialize(&self, context: X509CertificateEnrollmentContext) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509EnrollmentPolicyServer_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        bstrpolicyserverurl: &windows_core::BSTR,
        bstrpolicyserverid: &windows_core::BSTR,
        authflags: X509EnrollmentAuthFlags,
        fisuntrusted: windows::Win32::Foundation::VARIANT_BOOL,
        context: X509CertificateEnrollmentContext,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadPolicy(&self, option: X509EnrollmentPolicyLoadOption) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTemplates(&self) -> windows_core::Result<IX509CertificateTemplates> {
        self.not_implemented()
    }
    fn GetCAsForTemplate(
        &self,
        ptemplate: windows_core::Ref<'_, IX509CertificateTemplate>,
    ) -> windows_core::Result<ICertificationAuthorities> {
        self.not_implemented()
    }
    fn GetCAs(&self) -> windows_core::Result<ICertificationAuthorities> {
        self.not_implemented()
    }
    fn Validate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCustomOids(&self) -> windows_core::Result<IObjectIds> {
        self.not_implemented()
    }
    fn GetNextUpdateTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetLastUpdateTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetPolicyServerUrl(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetPolicyServerId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetFriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetIsDefaultCEP(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetUseClientId(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetAllowUnTrustedCA(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetCachePath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetCacheDir(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetAuthFlags(&self) -> windows_core::Result<X509EnrollmentAuthFlags> {
        self.not_implemented()
    }
    fn SetCredential(
        &self,
        hwndparent: i32,
        flag: X509EnrollmentAuthFlags,
        strcredential: &windows_core::BSTR,
        strpassword: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn QueryChanges(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn InitializeImport(
        &self,
        val: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Export(
        &self,
        exportflags: X509EnrollmentPolicyExportFlags,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Cost(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCost(&self, value: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509EnrollmentStatus_Impl for CertificatesContractMock_Impl {
    fn AppendText(&self, strtext: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Text(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetText(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Selected(&self) -> windows_core::Result<EnrollmentSelectionStatus> {
        self.not_implemented()
    }
    fn SetSelected(&self, value: EnrollmentSelectionStatus) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Display(&self) -> windows_core::Result<EnrollmentDisplayStatus> {
        self.not_implemented()
    }
    fn SetDisplay(&self, value: EnrollmentDisplayStatus) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<EnrollmentEnrollStatus> {
        self.not_implemented()
    }
    fn SetStatus(&self, value: EnrollmentEnrollStatus) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Error(&self) -> windows_core::Result<windows_core::HRESULT> {
        self.not_implemented()
    }
    fn SetError(&self, value: windows_core::HRESULT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ErrorText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509EnrollmentWebClassFactory_Impl for CertificatesContractMock_Impl {
    fn CreateObject(
        &self,
        strprogid: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IX509Extension_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        pobjectid: windows_core::Ref<'_, IObjectId>,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectId(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn get_RawData(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Critical(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetCritical(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509ExtensionAlternativeNames_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        pvalue: windows_core::Ref<'_, IAlternativeNames>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AlternativeNames(&self) -> windows_core::Result<IAlternativeNames> {
        self.not_implemented()
    }
}

impl IX509ExtensionAuthorityKeyIdentifier_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        encoding: EncodingType,
        strkeyidentifier: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AuthorityKeyIdentifier(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509ExtensionBasicConstraints_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        isca: windows::Win32::Foundation::VARIANT_BOOL,
        pathlenconstraint: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsCA(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn PathLenConstraint(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IX509ExtensionCertificatePolicies_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        pvalue: windows_core::Ref<'_, ICertificatePolicies>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Policies(&self) -> windows_core::Result<ICertificatePolicies> {
        self.not_implemented()
    }
}

impl IX509ExtensionEnhancedKeyUsage_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        pvalue: windows_core::Ref<'_, IObjectIds>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnhancedKeyUsage(&self) -> windows_core::Result<IObjectIds> {
        self.not_implemented()
    }
}

impl IX509ExtensionKeyUsage_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(&self, usageflags: X509KeyUsageFlags) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeyUsage(&self) -> windows_core::Result<X509KeyUsageFlags> {
        self.not_implemented()
    }
}

impl IX509ExtensionMSApplicationPolicies_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        pvalue: windows_core::Ref<'_, ICertificatePolicies>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Policies(&self) -> windows_core::Result<ICertificatePolicies> {
        self.not_implemented()
    }
}

impl IX509ExtensionSmimeCapabilities_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        pvalue: windows_core::Ref<'_, ISmimeCapabilities>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SmimeCapabilities(&self) -> windows_core::Result<ISmimeCapabilities> {
        self.not_implemented()
    }
}

impl IX509ExtensionSubjectKeyIdentifier_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        encoding: EncodingType,
        strkeyidentifier: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_SubjectKeyIdentifier(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509ExtensionTemplate_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(
        &self,
        ptemplateoid: windows_core::Ref<'_, IObjectId>,
        majorversion: i32,
        minorversion: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TemplateOid(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn MajorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn MinorVersion(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IX509ExtensionTemplateName_Impl for CertificatesContractMock_Impl {
    fn InitializeEncode(&self, strtemplatename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeDecode(
        &self,
        encoding: EncodingType,
        strencodeddata: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TemplateName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509Extensions_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<IX509Extension> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, IX509Extension>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_IndexByObjectId(
        &self,
        pobjectid: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn AddRange(&self, pvalue: windows_core::Ref<'_, IX509Extensions>) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509MachineEnrollmentFactory_Impl for CertificatesContractMock_Impl {
    fn CreateObject(
        &self,
        strprogid: &windows_core::BSTR,
    ) -> windows_core::Result<IX509EnrollmentHelper> {
        self.not_implemented()
    }
}

impl IX509NameValuePair_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        strname: &windows_core::BSTR,
        strvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Value(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509NameValuePairs_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<IX509NameValuePair> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, IX509NameValuePair>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509PolicyServerListManager_Impl for CertificatesContractMock_Impl {
    fn get_ItemByIndex(&self, index: i32) -> windows_core::Result<IX509PolicyServerUrl> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(&self, pval: windows_core::Ref<'_, IX509PolicyServerUrl>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, index: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Initialize(
        &self,
        context: X509CertificateEnrollmentContext,
        flags: PolicyServerUrlFlags,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509PolicyServerUrl_Impl for CertificatesContractMock_Impl {
    fn Initialize(&self, context: X509CertificateEnrollmentContext) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Url(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetUrl(&self, pvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Default(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDefault(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flags(&self) -> windows_core::Result<PolicyServerUrlFlags> {
        self.not_implemented()
    }
    fn SetFlags(&self, flags: PolicyServerUrlFlags) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthFlags(&self) -> windows_core::Result<X509EnrollmentAuthFlags> {
        self.not_implemented()
    }
    fn SetAuthFlags(&self, flags: X509EnrollmentAuthFlags) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Cost(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetCost(&self, value: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStringProperty(
        &self,
        propertyid: PolicyServerUrlPropertyID,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetStringProperty(
        &self,
        propertyid: PolicyServerUrlPropertyID,
        pvalue: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateRegistry(
        &self,
        context: X509CertificateEnrollmentContext,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveFromRegistry(
        &self,
        context: X509CertificateEnrollmentContext,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509PrivateKey_Impl for CertificatesContractMock_Impl {
    fn Open(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Create(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Close(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Verify(&self, verifytype: X509PrivateKeyVerify) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Import(
        &self,
        strexporttype: &windows_core::BSTR,
        strencodedkey: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Export(
        &self,
        strexporttype: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ExportPublicKey(&self) -> windows_core::Result<IX509PublicKey> {
        self.not_implemented()
    }
    fn ContainerName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetContainerName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ContainerNamePrefix(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetContainerNamePrefix(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReaderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetReaderName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CspInformations(&self) -> windows_core::Result<ICspInformations> {
        self.not_implemented()
    }
    fn SetCspInformations(
        &self,
        pvalue: windows_core::Ref<'_, ICspInformations>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CspStatus(&self) -> windows_core::Result<ICspStatus> {
        self.not_implemented()
    }
    fn SetCspStatus(&self, pvalue: windows_core::Ref<'_, ICspStatus>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProviderName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetProviderName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProviderType(&self) -> windows_core::Result<X509ProviderType> {
        self.not_implemented()
    }
    fn SetProviderType(&self, value: X509ProviderType) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LegacyCsp(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetLegacyCsp(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Algorithm(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn SetAlgorithm(&self, pvalue: windows_core::Ref<'_, IObjectId>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeySpec(&self) -> windows_core::Result<X509KeySpec> {
        self.not_implemented()
    }
    fn SetKeySpec(&self, value: X509KeySpec) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLength(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExportPolicy(&self) -> windows_core::Result<X509PrivateKeyExportFlags> {
        self.not_implemented()
    }
    fn SetExportPolicy(&self, value: X509PrivateKeyExportFlags) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeyUsage(&self) -> windows_core::Result<X509PrivateKeyUsageFlags> {
        self.not_implemented()
    }
    fn SetKeyUsage(&self, value: X509PrivateKeyUsageFlags) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn KeyProtection(&self) -> windows_core::Result<X509PrivateKeyProtection> {
        self.not_implemented()
    }
    fn SetKeyProtection(&self, value: X509PrivateKeyProtection) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MachineContext(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMachineContext(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SecurityDescriptor(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSecurityDescriptor(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Certificate(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_Certificate(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UniqueContainerName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Opened(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn DefaultContainer(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Existing(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetExisting(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Silent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSilent(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParentWindow(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetParentWindow(&self, value: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UIContextMessage(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetUIContextMessage(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPin(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFriendlyName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509PrivateKey2_Impl for CertificatesContractMock_Impl {
    fn HardwareKeyUsage(&self) -> windows_core::Result<X509HardwareKeyUsageFlags> {
        self.not_implemented()
    }
    fn SetHardwareKeyUsage(&self, value: X509HardwareKeyUsageFlags) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AlternateStorageLocation(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAlternateStorageLocation(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AlgorithmName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAlgorithmName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_AlgorithmParameters(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_AlgorithmParameters(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ParametersExportType(&self) -> windows_core::Result<X509KeyParametersExportType> {
        self.not_implemented()
    }
    fn SetParametersExportType(
        &self,
        value: X509KeyParametersExportType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509PublicKey_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        pobjectid: windows_core::Ref<'_, IObjectId>,
        strencodedkey: &windows_core::BSTR,
        strencodedparameters: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeFromEncodedPublicKeyInfo(
        &self,
        strencodedpublickeyinfo: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Algorithm(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn Length(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn get_EncodedKey(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn get_EncodedParameters(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ComputeKeyIdentifier(
        &self,
        algorithm: KeyIdentifierHashAlgorithm,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509SCEPEnrollment_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        prequest: windows_core::Ref<'_, IX509CertificateRequestPkcs10>,
        strthumbprint: &windows_core::BSTR,
        thumprintencoding: EncodingType,
        strservercertificates: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeForPending(
        &self,
        context: X509CertificateEnrollmentContext,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateRequestMessage(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateRetrievePendingMessage(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CreateRetrieveCertificateMessage(
        &self,
        context: X509CertificateEnrollmentContext,
        strissuer: &windows_core::BSTR,
        issuerencoding: EncodingType,
        strserialnumber: &windows_core::BSTR,
        serialnumberencoding: EncodingType,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ProcessResponseMessage(
        &self,
        strresponse: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<X509SCEPDisposition> {
        self.not_implemented()
    }
    fn SetServerCapabilities(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FailInfo(&self) -> windows_core::Result<X509SCEPFailInfo> {
        self.not_implemented()
    }
    fn SignerCertificate(&self) -> windows_core::Result<ISignerCertificate> {
        self.not_implemented()
    }
    fn SetSignerCertificate(
        &self,
        pvalue: windows_core::Ref<'_, ISignerCertificate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OldCertificate(&self) -> windows_core::Result<ISignerCertificate> {
        self.not_implemented()
    }
    fn SetOldCertificate(
        &self,
        pvalue: windows_core::Ref<'_, ISignerCertificate>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_TransactionId(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_TransactionId(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Request(&self) -> windows_core::Result<IX509CertificateRequestPkcs10> {
        self.not_implemented()
    }
    fn CertificateFriendlyName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCertificateFriendlyName(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Status(&self) -> windows_core::Result<IX509EnrollmentStatus> {
        self.not_implemented()
    }
    fn get_Certificate(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Silent(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSilent(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteRequest(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509SCEPEnrollment2_Impl for CertificatesContractMock_Impl {
    fn CreateChallengeAnswerMessage(
        &self,
        encoding: EncodingType,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ProcessResponseMessage2(
        &self,
        flags: X509SCEPProcessMessageFlags,
        strresponse: &windows_core::BSTR,
        encoding: EncodingType,
    ) -> windows_core::Result<X509SCEPDisposition> {
        self.not_implemented()
    }
    fn ResultMessageText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DelayRetry(&self) -> windows_core::Result<DelayRetryAction> {
        self.not_implemented()
    }
    fn ActivityId(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetActivityId(&self, value: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IX509SCEPEnrollmentHelper_Impl for CertificatesContractMock_Impl {
    fn Initialize(
        &self,
        strserverurl: &windows_core::BSTR,
        strrequestheaders: &windows_core::BSTR,
        prequest: windows_core::Ref<'_, IX509CertificateRequestPkcs10>,
        strcacertificatethumbprint: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeForPending(
        &self,
        strserverurl: &windows_core::BSTR,
        strrequestheaders: &windows_core::BSTR,
        context: X509CertificateEnrollmentContext,
        strtransactionid: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enroll(
        &self,
        processflags: X509SCEPProcessMessageFlags,
    ) -> windows_core::Result<X509SCEPDisposition> {
        self.not_implemented()
    }
    fn FetchPending(
        &self,
        processflags: X509SCEPProcessMessageFlags,
    ) -> windows_core::Result<X509SCEPDisposition> {
        self.not_implemented()
    }
    fn X509SCEPEnrollment(&self) -> windows_core::Result<IX509SCEPEnrollment> {
        self.not_implemented()
    }
    fn ResultMessageText(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IX509SignatureInformation_Impl for CertificatesContractMock_Impl {
    fn HashAlgorithm(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn SetHashAlgorithm(
        &self,
        pvalue: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PublicKeyAlgorithm(&self) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn SetPublicKeyAlgorithm(
        &self,
        pvalue: windows_core::Ref<'_, IObjectId>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Parameters(&self, encoding: EncodingType) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn put_Parameters(
        &self,
        encoding: EncodingType,
        value: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AlternateSignatureAlgorithm(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAlternateSignatureAlgorithm(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AlternateSignatureAlgorithmSet(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn NullSigned(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetNullSigned(
        &self,
        value: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSignatureAlgorithm(
        &self,
        pkcs7signature: windows::Win32::Foundation::VARIANT_BOOL,
        signaturekey: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<IObjectId> {
        self.not_implemented()
    }
    fn SetDefaultValues(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn certificates_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(CertificatesContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAlternativeName>();
            let _ = (interface.vtable().InitializeFromString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromRawData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromOtherName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StrValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RawData)(
                interface.as_raw(),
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
            let interface = object.as_interface::<IAlternativeNames>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IBinaryConverter>();
            let _ = (interface.vtable().StringToString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().VariantByteArrayToString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().StringToVariantByteArray)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IBinaryConverter2>();
            let _ = (interface.vtable().StringArrayToVariantArray)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().VariantArrayToStringArray)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICEnroll>();
            let _ = (interface.vtable().createFilePKCS10)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().acceptFilePKCS7)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createPKCS10)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().acceptPKCS7)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getCertFromPKCS7)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().enumProviders)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().enumContainers)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().freeRequestInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MyStoreName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMyStoreName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MyStoreType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMyStoreType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MyStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMyStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CAStoreName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCAStoreName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CAStoreType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCAStoreType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CAStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCAStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootStoreName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRootStoreName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootStoreType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRootStoreType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRootStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestStoreName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRequestStoreName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestStoreType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRequestStoreType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestStoreFlags)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRequestStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContainerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContainerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseExistingKeySet)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetUseExistingKeySet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GenKeyFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGenKeyFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteRequestCert)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDeleteRequestCert)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteCertToCSP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWriteCertToCSP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SPCFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSPCFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PVKFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPVKFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashAlgorithm)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICEnroll2>();
            let _ =
                (interface.vtable().addCertTypeToRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addNameValuePairToSignature)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteCertToUserDS)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetWriteCertToUserDS)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().EnableT61DNEncoding)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEnableT61DNEncoding)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICEnroll3>();
            let _ = (interface.vtable().InstallPKCS7)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ =
                (interface.vtable().GetSupportedKeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeyLen)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumAlgs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAlgName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetReuseHardwareKeyIfUnableToGenNew)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ReuseHardwareKeyIfUnableToGenNew)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetHashAlgID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLimitExchangeKeyToEncipherment)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().LimitExchangeKeyToEncipherment)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetEnableSMIMECapabilities)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EnableSMIMECapabilities)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICEnroll4>();
            let _ = (interface.vtable().SetPrivateKeyArchiveCertificate)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PrivateKeyArchiveCertificate)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetThumbPrint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ThumbPrint)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().binaryToString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().stringToBinary)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().addExtensionToRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().addAttributeToRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().addNameValuePairToRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().resetExtensions)(interface.as_raw());
            let _ = (interface.vtable().resetAttributes)(interface.as_raw());
            let _ = (interface.vtable().createRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().createFileRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().acceptResponse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().acceptFileResponse)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getCertFromResponse)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getCertFromFileResponse)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().createPFX)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().createFilePFX)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setPendingRequestInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().enumPendingRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().removePendingRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeyLenEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstallPKCS7Ex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().addCertTypeToRequestEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getProviderType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetSignerCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().addBlobPropertyToCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().resetBlobProperties)(interface.as_raw());
            let _ =
                (interface.vtable().SetIncludeSubjectKeyID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IncludeSubjectKeyID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertAdmin>();
            let _ = (interface.vtable().IsValidCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetRevocationReason)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RevokeCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRequestAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCertificateExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DenyRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ResubmitRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PublishCRL)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCRL)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertAdmin2>();
            let _ = (interface.vtable().PublishCRLs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCAProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCAProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCAPropertyFlags)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCAPropertyDisplayName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetArchivedKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConfigEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetConfigEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ImportKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMyRoles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteRow)(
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
            let interface = object.as_interface::<ICertConfig>();
            let _ = (interface.vtable().Reset)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetField)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConfig)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertConfig2>();
            let _ = (interface.vtable().SetSharedFolder)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertEncodeAltName>();
            let _ = (interface.vtable().Decode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameChoice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNameEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Encode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertEncodeAltName2>();
            let _ = (interface.vtable().DecodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EncodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNameBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNameEntryBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertEncodeBitString>();
            let _ = (interface.vtable().Decode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBitCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetBitString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Encode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertEncodeBitString2>();
            let _ = (interface.vtable().DecodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EncodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBitStringBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertEncodeCRLDistInfo>();
            let _ = (interface.vtable().Decode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDistPointCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNameCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNameChoice)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNameCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetNameEntry)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Encode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertEncodeCRLDistInfo2>();
            let _ = (interface.vtable().DecodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EncodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertEncodeDateArray>();
            let _ = (interface.vtable().Decode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Encode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertEncodeDateArray2>();
            let _ = (interface.vtable().DecodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EncodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertEncodeLongArray>();
            let _ = (interface.vtable().Decode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Encode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertEncodeLongArray2>();
            let _ = (interface.vtable().DecodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EncodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertEncodeStringArray>();
            let _ = (interface.vtable().Decode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStringType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Reset)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Encode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertEncodeStringArray2>();
            let _ = (interface.vtable().DecodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EncodeBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertExit>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Notify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertExit2>();
            let _ = (interface.vtable().GetManageModule)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertGetConfig>();
            let _ = (interface.vtable().GetConfig)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertManageModule>();
            let _ = (interface.vtable().GetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Configure)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertPolicy>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VerifyRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ShutDown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICertPolicy2>();
            let _ = (interface.vtable().GetManageModule)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertProperties>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().InitializeFromCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertProperty>();
            let _ = (interface.vtable().InitializeFromCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PropertyId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPropertyId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RawData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveFromCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetValueOnCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertPropertyArchived>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Archived)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertPropertyArchivedKeyHash>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ArchivedKeyHash)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertPropertyAutoEnroll>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TemplateName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertPropertyBackedUp>();
            let _ = (interface.vtable().InitializeFromCurrentTime)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().BackedUpValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BackedUpTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertPropertyDescription>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertPropertyEnrollment>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RequestId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CADnsName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CAName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FriendlyName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertPropertyEnrollmentPolicyServer>();
            let _ = (interface.vtable().Initialize)(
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
            let _ = (interface.vtable().GetPolicyServerUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPolicyServerId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetEnrollmentServerUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRequestIdString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUrlFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAuthentication)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEnrollmentServerAuthentication)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertPropertyFriendlyName>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FriendlyName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertPropertyKeyProvInfo>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateKey)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertPropertyRenewal>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromCertificateHash)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_Renewal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertPropertyRequestOriginator>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeFromLocalRequestOriginator)(interface.as_raw());
            let _ = (interface.vtable().RequestOriginator)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertPropertySHA1Hash>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_SHA1Hash)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertRequest>();
            let _ = (interface.vtable().Submit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RetrievePending)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLastStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRequestId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetDispositionMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCACertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertRequest2>();
            let _ = (interface.vtable().GetIssuedCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetErrorMessageText)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCAProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCAPropertyFlags)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCAPropertyDisplayName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFullResponseProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertRequest3>();
            let _ = (interface.vtable().SetCredential)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRequestIdString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIssuedCertificate2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRefreshPolicy)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertRequestD>();
            let _ = (interface.vtable().Request)(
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
            let _ = (interface.vtable().GetCACert)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Ping)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertRequestD2>();
            let _ = (interface.vtable().Request2)(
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
            let _ = (interface.vtable().GetCAProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCAPropertyInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Ping2)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertServerExit>();
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRequestProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRequestAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificateProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificateExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificateExtensionFlags)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumerateExtensionsSetup)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().EnumerateExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateExtensionsClose)(interface.as_raw());
            let _ = (interface.vtable().EnumerateAttributesSetup)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().EnumerateAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateAttributesClose)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICertServerPolicy>();
            let _ = (interface.vtable().SetContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetRequestProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetRequestAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificateProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCertificateProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificateExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificateExtensionFlags)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCertificateExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumerateExtensionsSetup)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().EnumerateExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateExtensionsClose)(interface.as_raw());
            let _ = (interface.vtable().EnumerateAttributesSetup)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().EnumerateAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumerateAttributesClose)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICertView>();
            let _ = (interface.vtable().OpenConnection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCertViewColumn)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetColumnCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetColumnIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetResultColumnCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetResultColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRestriction)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OpenView)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertView2>();
            let _ = (interface.vtable().SetTable)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertificateAttestationChallenge>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DecryptChallenge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RequestID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertificateAttestationChallenge2>();
            let _ =
                (interface.vtable().SetKeyContainerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().put_KeyBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertificatePolicies>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ICertificatePolicy>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyQualifiers)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICertificationAuthorities>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().ComputeSiteCosts)(interface.as_raw());
            let _ = (interface.vtable().get_ItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICertificationAuthority>();
            let _ = (interface.vtable().get_Property)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICryptAttribute>();
            let _ =
                (interface.vtable().InitializeFromObjectId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().InitializeFromValues)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Values)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICryptAttributes>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().get_IndexByObjectId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICspAlgorithm>();
            let _ = (interface.vtable().GetAlgorithmOid)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DefaultLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IncrementLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LongName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Valid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Operations)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICspAlgorithms>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().get_ItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_IndexByObjectId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICspInformation>();
            let _ = (interface.vtable().InitializeFromName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeFromType)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CspAlgorithms)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HasHardwareRandomNumberGenerator)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IsHardwareDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRemovable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSoftwareDevice)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Valid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxKeyContainerNameLength)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSmartCard)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDefaultSecurityDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LegacyCsp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCspStatusFromOperations)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICspInformations>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().AddAvailableCsps)(interface.as_raw());
            let _ = (interface.vtable().get_ItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCspStatusFromProviderName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCspStatusesFromOperations)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEncryptionCspAlgorithms)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetHashAlgorithms)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ICspStatus>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Ordinal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOrdinal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CspAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CspInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnrollmentStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICspStatuses>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().get_ItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ItemByOrdinal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ItemByOperations)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ItemByProvider)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEnroll>();
            let _ = (interface.vtable().createFilePKCS10WStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().acceptFilePKCS7WStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().createPKCS10WStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().acceptPKCS7Blob)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getCertContextFromPKCS7)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().getMyStore)(interface.as_raw());
            let _ = (interface.vtable().getCAStore)(interface.as_raw());
            let _ = (interface.vtable().getROOTHStore)(interface.as_raw());
            let _ = (interface.vtable().enumProvidersWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().enumContainersWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().freeRequestInfoBlob)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MyStoreNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMyStoreNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MyStoreTypeWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMyStoreTypeWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MyStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMyStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CAStoreNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCAStoreNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CAStoreTypeWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCAStoreTypeWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CAStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCAStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootStoreNameWStr)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRootStoreNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootStoreTypeWStr)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRootStoreTypeWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RootStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRootStoreFlags)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RequestStoreNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRequestStoreNameWStr)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().RequestStoreTypeWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRequestStoreTypeWStr)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RequestStoreFlags)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRequestStoreFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContainerNameWStr)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetContainerNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderNameWStr)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetProviderNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UseExistingKeySet)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetUseExistingKeySet)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GenKeyFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGenKeyFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteRequestCert)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDeleteRequestCert)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteCertToUserDS)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetWriteCertToUserDS)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().EnableT61DNEncoding)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEnableT61DNEncoding)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteCertToCSP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWriteCertToCSP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SPCFileNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSPCFileNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PVKFileNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPVKFileNameWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgorithmWStr)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetHashAlgorithmWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RenewalCertificate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRenewalCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddCertTypeToRequestWStr)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AddNameValuePairToSignatureWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().AddExtensionsToRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAuthenticatedAttributesToPKCS7Request)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePKCS7RequestFromRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEnroll2>();
            let _ = (interface.vtable().InstallPKCS7Blob)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ =
                (interface.vtable().GetSupportedKeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetKeyLen)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumAlgs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAlgNameWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetReuseHardwareKeyIfUnableToGenNew)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ReuseHardwareKeyIfUnableToGenNew)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetHashAlgID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHStoreMy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHStoreCA)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHStoreROOT)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHStoreRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLimitExchangeKeyToEncipherment)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().LimitExchangeKeyToEncipherment)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetEnableSMIMECapabilities)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EnableSMIMECapabilities)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IEnroll4>();
            let _ = (interface.vtable().SetThumbPrintWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ThumbPrintWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivateKeyArchiveCertificate)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPrivateKeyArchiveCertificate)(interface.as_raw());
            let _ = (interface.vtable().binaryBlobToString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().stringToBinaryBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().addExtensionToRequestWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().addAttributeToRequestWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().addNameValuePairToRequestWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().resetExtensions)(interface.as_raw());
            let _ = (interface.vtable().resetAttributes)(interface.as_raw());
            let _ = (interface.vtable().createRequestWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().createFileRequestWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().acceptResponseBlob)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().acceptFileResponseWStr)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().getCertContextFromResponseBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getCertContextFromFileResponseWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().createPFXWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().createFilePFXWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().setPendingRequestInfoWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().enumPendingRequestWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().removePendingRequestWStr)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetKeyLenEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstallPKCS7BlobEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddCertTypeToRequestWStrEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().getProviderTypeWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().addBlobPropertyToCertificateWStr)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetSignerCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ClientId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetIncludeSubjectKeyID)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().IncludeSubjectKeyID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumCERTVIEWATTRIBUTE>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumCERTVIEWCOLUMN>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsIndexed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IEnumCERTVIEWEXTENSION>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(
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
            let interface = object.as_interface::<IEnumCERTVIEWROW>();
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCertViewColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnumCertViewAttribute)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumCertViewExtension)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Clone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetMaxIndex)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<INDESPolicy>();
            let _ = (interface.vtable().Initialize)(interface.as_raw());
            let _ = (interface.vtable().Uninitialize)(interface.as_raw());
            let _ = (interface.vtable().GenerateChallenge)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().VerifyRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Notify)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IOCSPAdmin>();
            let _ =
                (interface.vtable().OCSPServiceProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OCSPCAConfigurationCollection)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetConfiguration)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetConfiguration)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMyRoles)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Ping)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSecurity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSigningCertificates)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetHashAlgorithms)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IOCSPCAConfiguration>();
            let _ = (interface.vtable().Identifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CACertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SigningFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSigningFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SigningCertificate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSigningCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReminderDuration)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetReminderDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ErrorCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CSPName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderCLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderCLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderProperties)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetProviderProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Modified)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalRevocationInformation)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLocalRevocationInformation)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SigningCertificateTemplate)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSigningCertificateTemplate)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CAConfig)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCAConfig)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOCSPCAConfigurationCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_ItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateCAConfiguration)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().DeleteCAConfiguration)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOCSPProperty>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Modified)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IOCSPPropertyCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_ItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteProperty)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeFromProperties)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetAllProperties)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IObjectId>();
            let _ = (interface.vtable().InitializeFromName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().InitializeFromValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeFromAlgorithmName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAlgorithmName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IObjectIds>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPolicyQualifier>();
            let _ = (interface.vtable().InitializeEncode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Qualifier)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RawData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPolicyQualifiers>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<ISignerCertificate>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_Certificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PrivateKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Silent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSilent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UIContextMessage)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetUIContextMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPin)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SignatureInformation)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ISignerCertificates>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().Find)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISmimeCapabilities>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().AddFromCsp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAvailableSmimeCapabilities)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<ISmimeCapability>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BitCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX500DistinguishedName>();
            let _ = (interface.vtable().Decode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Encode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_EncodedName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509Attribute>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RawData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509AttributeArchiveKey>();
            let _ = (interface.vtable().InitializeEncode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_EncryptedKeyBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().EncryptionAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EncryptionStrength)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509AttributeArchiveKeyHash>();
            let _ = (interface.vtable().InitializeEncodeFromEncryptedKeyBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_EncryptedKeyHashBlob)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509AttributeClientId>();
            let _ = (interface.vtable().InitializeEncode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClientId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MachineDnsName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserSamName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509AttributeCspProvider>();
            let _ = (interface.vtable().InitializeEncode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().KeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Signature)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509AttributeExtensions>();
            let _ = (interface.vtable().InitializeEncode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().X509Extensions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509AttributeOSVersion>();
            let _ = (interface.vtable().InitializeEncode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OSVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509AttributeRenewalCertificate>();
            let _ = (interface.vtable().InitializeEncode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_RenewalCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509Attributes>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IX509CertificateRequest>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Encode)(interface.as_raw());
            let _ = (interface.vtable().ResetForEncode)(interface.as_raw());
            let _ = (interface.vtable().GetInnerRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnrollmentContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Silent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSilent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UIContextMessage)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetUIContextMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SuppressDefaults)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSuppressDefaults)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RenewalCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_RenewalCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ClientId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClientId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CspInformations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCspInformations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AlternateSignatureAlgorithm)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAlternateSignatureAlgorithm)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().get_RawData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509CertificateRequestCertificate>();
            let _ = (interface.vtable().CheckPublicKeySignature)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Issuer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIssuer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotBefore)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotAfter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_SerialNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_SerialNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SignerCertificate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSignerCertificate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509CertificateRequestPkcs10>();
            let _ = (interface.vtable().InitializeFromTemplateName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromPrivateKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromPublicKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CheckSignature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsSmartCard)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TemplateObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PublicKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrivateKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NullSigned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReuseKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_OldCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Subject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CspStatuses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SmimeCapabilities)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSmimeCapabilities)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SignatureInformation)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().KeyContainerNamePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeyContainerNamePrefix)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CryptAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().X509Extensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CriticalExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SuppressOids)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RawDataToBeSigned)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_Signature)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCspStatuses)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509CertificateRequestCertificate2>();
            let _ = (interface.vtable().InitializeFromTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromPrivateKeyTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PolicyServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Template)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509CertificateRequestCmc>();
            let _ = (interface.vtable().InitializeFromInnerRequestTemplateName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TemplateObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NullSigned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CryptAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NameValuePairs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().X509Extensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CriticalExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SuppressOids)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TransactionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTransactionId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_SenderNonce)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_SenderNonce)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SignatureInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ArchivePrivateKey)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetArchivePrivateKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_KeyArchivalCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_KeyArchivalCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().EncryptionAlgorithm)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEncryptionAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EncryptionStrength)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEncryptionStrength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_EncryptedKeyHash)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SignerCertificates)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509CertificateRequestPkcs7>();
            let _ = (interface.vtable().InitializeFromTemplateName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromInnerRequest)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RequesterName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRequesterName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignerCertificate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSignerCertificate)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509CertificateRequestCmc2>();
            let _ = (interface.vtable().InitializeFromTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromInnerRequestTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PolicyServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Template)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CheckSignature)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CheckCertificateSignature)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509CertificateRequestPkcs10V2>();
            let _ = (interface.vtable().InitializeFromTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromPrivateKeyTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromPublicKeyTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PolicyServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Template)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509CertificateRequestPkcs10V3>();
            let _ = (interface.vtable().AttestPrivateKey)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAttestPrivateKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_AttestationEncryptionCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_AttestationEncryptionCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().EncryptionAlgorithm)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEncryptionAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EncryptionStrength)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetEncryptionStrength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChallengePassword)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetChallengePassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NameValuePairs)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509CertificateRequestPkcs10V4>();
            let _ = (interface.vtable().ClaimType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetClaimType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AttestPrivateKeyPreferred)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAttestPrivateKeyPreferred)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509CertificateRequestPkcs7V2>();
            let _ = (interface.vtable().InitializeFromTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PolicyServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Template)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CheckCertificateSignature)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509CertificateRevocationList>();
            let _ = (interface.vtable().Initialize)(interface.as_raw());
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Encode)(interface.as_raw());
            let _ = (interface.vtable().ResetForEncode)(interface.as_raw());
            let _ = (interface.vtable().CheckPublicKeySignature)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().CheckSignature)(interface.as_raw());
            let _ = (interface.vtable().Issuer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIssuer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ThisUpdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetThisUpdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NextUpdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNextUpdate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().X509CRLEntries)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().X509Extensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CriticalExtensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignerCertificate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSignerCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_CRLNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_CRLNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CAVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCAVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BaseCRL)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NullSigned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AlternateSignatureAlgorithm)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAlternateSignatureAlgorithm)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SignatureInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RawData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_RawDataToBeSigned)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_Signature)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509CertificateRevocationListEntries>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().get_IndexBySerialNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509CertificateRevocationListEntry>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_SerialNumber)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RevocationDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RevocationReason)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetRevocationReason)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().X509Extensions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CriticalExtensions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509CertificateTemplate>();
            let _ = (interface.vtable().get_Property)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509CertificateTemplateWritable>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Commit)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_Property)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_Property)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Template)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509CertificateTemplates>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().get_ItemByName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_ItemByOid)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509EndorsementKey>();
            let _ = (interface.vtable().ProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Opened)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoveCertificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificateByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCertificateCount)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExportPublicKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Open)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IX509Enrollment>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeFromTemplateName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().InitializeFromRequest)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRequest)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Enroll)(interface.as_raw());
            let _ = (interface.vtable().InstallResponse)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreatePFX)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Request)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Silent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSilent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NameValuePairs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EnrollmentContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Certificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_Response)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CertificateFriendlyName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCertificateFriendlyName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().CertificateDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCertificateDescription)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RequestId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CAConfigString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509Enrollment2>();
            let _ = (interface.vtable().InitializeFromTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InstallResponse2)(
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
            let _ = (interface.vtable().PolicyServer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Template)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RequestIdString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509EnrollmentHelper>();
            let _ = (interface.vtable().AddPolicyServer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddEnrollmentServer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Enroll)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509EnrollmentPolicyServer>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().LoadPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTemplates)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCAsForTemplate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCAs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Validate)(interface.as_raw());
            let _ = (interface.vtable().GetCustomOids)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextUpdateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetLastUpdateTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPolicyServerUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPolicyServerId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIsDefaultCEP)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetUseClientId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetAllowUnTrustedCA)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCachePath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetCacheDir)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAuthFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCredential)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().QueryChanges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeImport)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Export)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Cost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCost)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509EnrollmentStatus>();
            let _ = (interface.vtable().AppendText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Text)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Selected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSelected)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Display)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Error)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetError)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ErrorText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509EnrollmentWebClassFactory>();
            let _ = (interface.vtable().CreateObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509Extension>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_RawData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Critical)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCritical)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509ExtensionAlternativeNames>();
            let _ = (interface.vtable().InitializeEncode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AlternativeNames)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509ExtensionAuthorityKeyIdentifier>();
            let _ = (interface.vtable().InitializeEncode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_AuthorityKeyIdentifier)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509ExtensionBasicConstraints>();
            let _ = (interface.vtable().InitializeEncode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsCA)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PathLenConstraint)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509ExtensionCertificatePolicies>();
            let _ = (interface.vtable().InitializeEncode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Policies)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509ExtensionEnhancedKeyUsage>();
            let _ = (interface.vtable().InitializeEncode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnhancedKeyUsage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509ExtensionKeyUsage>();
            let _ = (interface.vtable().InitializeEncode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().KeyUsage)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509ExtensionMSApplicationPolicies>();
            let _ = (interface.vtable().InitializeEncode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Policies)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509ExtensionSmimeCapabilities>();
            let _ = (interface.vtable().InitializeEncode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SmimeCapabilities)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509ExtensionSubjectKeyIdentifier>();
            let _ = (interface.vtable().InitializeEncode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_SubjectKeyIdentifier)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509ExtensionTemplate>();
            let _ = (interface.vtable().InitializeEncode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TemplateOid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MajorVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinorVersion)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509ExtensionTemplateName>();
            let _ = (interface.vtable().InitializeEncode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InitializeDecode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().TemplateName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509Extensions>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().get_IndexByObjectId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddRange)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509MachineEnrollmentFactory>();
            let _ = (interface.vtable().CreateObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509NameValuePair>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Value)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509NameValuePairs>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IX509PolicyServerListManager>();
            let _ = (interface.vtable().get_ItemByIndex)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509PolicyServerUrl>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Url)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUrl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Default)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDefault)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Cost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCost)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStringProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetStringProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().UpdateRegistry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveFromRegistry)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509PrivateKey>();
            let _ = (interface.vtable().Open)(interface.as_raw());
            let _ = (interface.vtable().Create)(interface.as_raw());
            let _ = (interface.vtable().Close)(interface.as_raw());
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Verify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Import)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Export)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExportPublicKey)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ContainerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContainerName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ContainerNamePrefix)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetContainerNamePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReaderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReaderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CspInformations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCspInformations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CspStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCspStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProviderType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProviderType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LegacyCsp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLegacyCsp)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Algorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeySpec)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ExportPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExportPolicy)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeyUsage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeyUsage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().KeyProtection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetKeyProtection)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MachineContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMachineContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SecurityDescriptor)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSecurityDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Certificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_Certificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().UniqueContainerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Opened)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Existing)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetExisting)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Silent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSilent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParentWindow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UIContextMessage)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetUIContextMessage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFriendlyName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509PrivateKey2>();
            let _ = (interface.vtable().HardwareKeyUsage)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetHardwareKeyUsage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AlternateStorageLocation)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAlternateStorageLocation)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AlgorithmName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAlgorithmName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_AlgorithmParameters)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_AlgorithmParameters)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ParametersExportType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParametersExportType)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509PublicKey>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeFromEncodedPublicKeyInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Algorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Length)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_EncodedKey)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_EncodedParameters)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ComputeKeyIdentifier)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IX509SCEPEnrollment>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().InitializeForPending)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRequestMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRetrievePendingMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateRetrieveCertificateMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ProcessResponseMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetServerCapabilities)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FailInfo)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SignerCertificate)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSignerCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OldCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOldCertificate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_TransactionId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_TransactionId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Request)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CertificateFriendlyName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCertificateFriendlyName)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Certificate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Silent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSilent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteRequest)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IX509SCEPEnrollment2>();
            let _ = (interface.vtable().CreateChallengeAnswerMessage)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ProcessResponseMessage2)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ResultMessageText)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DelayRetry)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ActivityId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetActivityId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509SCEPEnrollmentHelper>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitializeForPending)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Enroll)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FetchPending)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().X509SCEPEnrollment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResultMessageText)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IX509SignatureInformation>();
            let _ = (interface.vtable().HashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHashAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PublicKeyAlgorithm)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPublicKeyAlgorithm)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Parameters)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().put_Parameters)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AlternateSignatureAlgorithm)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetAlternateSignatureAlgorithm)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().AlternateSignatureAlgorithmSet)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().NullSigned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNullSigned)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetSignatureAlgorithm)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDefaultValues)(interface.as_raw());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        1210,
        "every cataloged Windows.Win32.Security.Cryptography.Certificates COM method and required base vtable slot was dispatched"
    );
}
