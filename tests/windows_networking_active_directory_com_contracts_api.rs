#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Networking::ActiveDirectory::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IADs,
    IDispatch,
    IADsADSystemInfo,
    IADsAccessControlEntry,
    IADsAccessControlList,
    IADsAcl,
    IADsAggregatee,
    IADsAggregator,
    IADsBackLink,
    IADsCaseIgnoreList,
    IADsClass,
    IADsCollection,
    IADsComputer,
    IADsComputerOperations,
    IADsContainer,
    IADsDNWithBinary,
    IADsDNWithString,
    IADsDeleteOps,
    IADsDomain,
    IADsEmail,
    IADsExtension,
    IADsFaxNumber,
    IADsFileService,
    IADsService,
    IADsFileServiceOperations,
    IADsServiceOperations,
    IADsFileShare,
    IADsGroup,
    IADsHold,
    IADsLargeInteger,
    IADsLocality,
    IADsMembers,
    IADsNameTranslate,
    IADsNamespaces,
    IADsNetAddress,
    IADsO,
    IADsOU,
    IADsObjectOptions,
    IADsOctetList,
    IADsOpenDSObject,
    IADsPath,
    IADsPathname,
    IADsPostalAddress,
    IADsPrintJob,
    IADsPrintJobOperations,
    IADsPrintQueue,
    IADsPrintQueueOperations,
    IADsProperty,
    IADsPropertyEntry,
    IADsPropertyList,
    IADsPropertyValue,
    IADsPropertyValue2,
    IADsReplicaPointer,
    IADsResource,
    IADsSecurityDescriptor,
    IADsSecurityUtility,
    IADsSession,
    IADsSyntax,
    IADsTimestamp,
    IADsTypedName,
    IADsUser,
    IADsWinNTSystemInfo,
    ICommonQuery,
    IDirectoryObject,
    IDirectorySchemaMgmt,
    IDirectorySearch,
    IDsAdminCreateObj,
    IDsAdminNewObj,
    IDsAdminNewObjExt,
    IDsAdminNewObjPrimarySite,
    IDsAdminNotifyHandler,
    IDsBrowseDomainTree,
    IDsDisplaySpecifier,
    IDsObjectPicker,
    IDsObjectPickerCredentials,
    IPersistQuery,
    IPersist,
    IPrivateDispatch,
    IPrivateUnknown,
    IQueryForm
)]
#[derive(Default)]
struct ActiveDirectoryContractMock {
    invocations: AtomicUsize,
}

impl ActiveDirectoryContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(ActiveDirectoryContractMock_Impl);

impl IADs_Impl for ActiveDirectoryContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Class(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GUID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ADsPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Parent(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Schema(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetInfo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInfo(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Get(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Put(
        &self,
        bstrname: &windows_core::BSTR,
        vprop: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEx(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PutEx(
        &self,
        lncontrolcode: i32,
        bstrname: &windows_core::BSTR,
        vprop: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInfoEx(
        &self,
        vproperties: &windows::Win32::System::Variant::VARIANT,
        lnreserved: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsADSystemInfo_Impl for ActiveDirectoryContractMock_Impl {
    fn UserName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ComputerName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SiteName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DomainShortName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DomainDNSName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ForestDNSName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PDCRoleOwner(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SchemaRoleOwner(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn IsNativeMode(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetAnyDCName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetDCSiteName(
        &self,
        szserver: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn RefreshSchemaCache(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTrees(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IADsAccessControlEntry_Impl for ActiveDirectoryContractMock_Impl {
    fn AccessMask(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAccessMask(&self, lnaccessmask: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AceType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAceType(&self, lnacetype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AceFlags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAceFlags(&self, lnaceflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Flags(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetFlags(&self, lnflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetObjectType(&self, bstrobjecttype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InheritedObjectType(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetInheritedObjectType(
        &self,
        bstrinheritedobjecttype: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Trustee(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTrustee(&self, bstrtrustee: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsAccessControlList_Impl for ActiveDirectoryContractMock_Impl {
    fn AclRevision(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAclRevision(&self, lnaclrevision: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AceCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAceCount(&self, lnacecount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAce(
        &self,
        paccesscontrolentry: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAce(
        &self,
        paccesscontrolentry: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyAccessList(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IADsAcl_Impl for ActiveDirectoryContractMock_Impl {
    fn ProtectedAttrName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetProtectedAttrName(
        &self,
        bstrprotectedattrname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SubjectName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSubjectName(&self, bstrsubjectname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Privileges(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPrivileges(&self, lnprivileges: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyAcl(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IADsAggregatee_Impl for ActiveDirectoryContractMock_Impl {
    fn ConnectAsAggregatee(
        &self,
        pouterunknown: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisconnectAsAggregatee(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RelinquishInterface(&self, riid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RestoreInterface(&self, riid: *const windows_core::GUID) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsAggregator_Impl for ActiveDirectoryContractMock_Impl {
    fn ConnectAsAggregator(
        &self,
        paggregatee: windows_core::Ref<'_, windows_core::IUnknown>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisconnectAsAggregator(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsBackLink_Impl for ActiveDirectoryContractMock_Impl {
    fn RemoteID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRemoteID(&self, lnremoteid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetObjectName(&self, bstrobjectname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsCaseIgnoreList_Impl for ActiveDirectoryContractMock_Impl {
    fn CaseIgnoreList(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetCaseIgnoreList(
        &self,
        vcaseignorelist: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsClass_Impl for ActiveDirectoryContractMock_Impl {
    fn PrimaryInterface(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn CLSID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCLSID(&self, bstrclsid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOID(&self, bstroid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abstract(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAbstract(
        &self,
        fabstract: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Auxiliary(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAuxiliary(
        &self,
        fauxiliary: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MandatoryProperties(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetMandatoryProperties(
        &self,
        vmandatoryproperties: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OptionalProperties(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetOptionalProperties(
        &self,
        voptionalproperties: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NamingProperties(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetNamingProperties(
        &self,
        vnamingproperties: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DerivedFrom(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDerivedFrom(
        &self,
        vderivedfrom: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuxDerivedFrom(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetAuxDerivedFrom(
        &self,
        vauxderivedfrom: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PossibleSuperiors(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPossibleSuperiors(
        &self,
        vpossiblesuperiors: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Containment(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetContainment(
        &self,
        vcontainment: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Container(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetContainer(
        &self,
        fcontainer: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HelpFileName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetHelpFileName(&self, bstrhelpfilename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HelpFileContext(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHelpFileContext(&self, lnhelpfilecontext: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Qualifiers(&self) -> windows_core::Result<IADsCollection> {
        self.not_implemented()
    }
}

impl IADsCollection_Impl for ActiveDirectoryContractMock_Impl {
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Add(
        &self,
        bstrname: &windows_core::BSTR,
        vitem: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, bstritemtoberemoved: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObject(
        &self,
        bstrname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IADsComputer_Impl for ActiveDirectoryContractMock_Impl {
    fn ComputerID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Site(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Location(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocation(&self, bstrlocation: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrimaryUser(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPrimaryUser(&self, bstrprimaryuser: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Owner(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOwner(&self, bstrowner: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Division(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDivision(&self, bstrdivision: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Department(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDepartment(&self, bstrdepartment: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Role(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRole(&self, bstrrole: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OperatingSystem(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOperatingSystem(
        &self,
        bstroperatingsystem: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OperatingSystemVersion(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOperatingSystemVersion(
        &self,
        bstroperatingsystemversion: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Model(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetModel(&self, bstrmodel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Processor(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetProcessor(&self, bstrprocessor: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ProcessorCount(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetProcessorCount(
        &self,
        bstrprocessorcount: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MemorySize(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetMemorySize(&self, bstrmemorysize: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StorageCapacity(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetStorageCapacity(
        &self,
        bstrstoragecapacity: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NetAddresses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetNetAddresses(
        &self,
        vnetaddresses: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsComputerOperations_Impl for ActiveDirectoryContractMock_Impl {
    fn Status(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Shutdown(
        &self,
        breboot: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsContainer_Impl for ActiveDirectoryContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Filter(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetFilter(
        &self,
        var: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Hints(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetHints(
        &self,
        vhints: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetObject(
        &self,
        classname: &windows_core::BSTR,
        relativename: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Create(
        &self,
        classname: &windows_core::BSTR,
        relativename: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn Delete(
        &self,
        bstrclassname: &windows_core::BSTR,
        bstrrelativename: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyHere(
        &self,
        sourcename: &windows_core::BSTR,
        newname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn MoveHere(
        &self,
        sourcename: &windows_core::BSTR,
        newname: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IADsDNWithBinary_Impl for ActiveDirectoryContractMock_Impl {
    fn BinaryValue(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetBinaryValue(
        &self,
        vbinaryvalue: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DNString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDNString(&self, bstrdnstring: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsDNWithString_Impl for ActiveDirectoryContractMock_Impl {
    fn StringValue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetStringValue(&self, bstrstringvalue: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DNString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDNString(&self, bstrdnstring: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsDeleteOps_Impl for ActiveDirectoryContractMock_Impl {
    fn DeleteObject(&self, lnflags: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsDomain_Impl for ActiveDirectoryContractMock_Impl {
    fn IsWorkgroup(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn MinPasswordLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinPasswordLength(&self, lnminpasswordlength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinPasswordAge(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinPasswordAge(&self, lnminpasswordage: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxPasswordAge(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxPasswordAge(&self, lnmaxpasswordage: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxBadPasswordsAllowed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxBadPasswordsAllowed(&self, lnmaxbadpasswordsallowed: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PasswordHistoryLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPasswordHistoryLength(&self, lnpasswordhistorylength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PasswordAttributes(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPasswordAttributes(&self, lnpasswordattributes: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AutoUnlockInterval(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAutoUnlockInterval(&self, lnautounlockinterval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LockoutObservationInterval(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLockoutObservationInterval(
        &self,
        lnlockoutobservationinterval: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsEmail_Impl for ActiveDirectoryContractMock_Impl {
    fn Type(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetType(&self, lntype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Address(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAddress(&self, bstraddress: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsExtension_Impl for ActiveDirectoryContractMock_Impl {
    fn Operate(
        &self,
        dwcode: u32,
        vardata1: &windows::Win32::System::Variant::VARIANT,
        vardata2: &windows::Win32::System::Variant::VARIANT,
        vardata3: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrivateGetIDsOfNames(
        &self,
        riid: *const windows_core::GUID,
        rgsznames: *const *const u16,
        cnames: u32,
        lcid: u32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PrivateInvoke(
        &self,
        dispidmember: i32,
        riid: *const windows_core::GUID,
        lcid: u32,
        wflags: u16,
        pdispparams: *const windows::Win32::System::Com::DISPPARAMS,
        pvarresult: *mut windows::Win32::System::Variant::VARIANT,
        pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO,
        puargerr: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsFaxNumber_Impl for ActiveDirectoryContractMock_Impl {
    fn TelephoneNumber(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTelephoneNumber(
        &self,
        bstrtelephonenumber: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Parameters(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetParameters(
        &self,
        vparameters: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsFileService_Impl for ActiveDirectoryContractMock_Impl {
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxUserCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxUserCount(&self, lnmaxusercount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsService_Impl for ActiveDirectoryContractMock_Impl {
    fn HostComputer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetHostComputer(&self, bstrhostcomputer: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DisplayName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDisplayName(&self, bstrdisplayname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Version(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetVersion(&self, bstrversion: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServiceType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetServiceType(&self, lnservicetype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetStartType(&self, lnstarttype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPath(&self, bstrpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartupParameters(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetStartupParameters(
        &self,
        bstrstartupparameters: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ErrorControl(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetErrorControl(&self, lnerrorcontrol: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoadOrderGroup(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLoadOrderGroup(
        &self,
        bstrloadordergroup: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServiceAccountName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServiceAccountName(
        &self,
        bstrserviceaccountname: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServiceAccountPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServiceAccountPath(
        &self,
        bstrserviceaccountpath: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Dependencies(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetDependencies(
        &self,
        vdependencies: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsFileServiceOperations_Impl for ActiveDirectoryContractMock_Impl {
    fn Sessions(&self) -> windows_core::Result<IADsCollection> {
        self.not_implemented()
    }
    fn Resources(&self) -> windows_core::Result<IADsCollection> {
        self.not_implemented()
    }
}

impl IADsServiceOperations_Impl for ActiveDirectoryContractMock_Impl {
    fn Status(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Start(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Stop(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Continue(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetPassword(&self, bstrnewpassword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsFileShare_Impl for ActiveDirectoryContractMock_Impl {
    fn CurrentUserCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HostComputer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetHostComputer(&self, bstrhostcomputer: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPath(&self, bstrpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxUserCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxUserCount(&self, lnmaxusercount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsGroup_Impl for ActiveDirectoryContractMock_Impl {
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Members(&self) -> windows_core::Result<IADsMembers> {
        self.not_implemented()
    }
    fn IsMember(
        &self,
        bstrmember: &windows_core::BSTR,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn Add(&self, bstrnewitem: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, bstritemtoberemoved: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsHold_Impl for ActiveDirectoryContractMock_Impl {
    fn ObjectName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetObjectName(&self, bstrobjectname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Amount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAmount(&self, lnamount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsLargeInteger_Impl for ActiveDirectoryContractMock_Impl {
    fn HighPart(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetHighPart(&self, lnhighpart: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LowPart(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLowPart(&self, lnlowpart: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsLocality_Impl for ActiveDirectoryContractMock_Impl {
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalityName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocalityName(&self, bstrlocalityname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostalAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPostalAddress(&self, bstrpostaladdress: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SeeAlso(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSeeAlso(
        &self,
        vseealso: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsMembers_Impl for ActiveDirectoryContractMock_Impl {
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
    fn Filter(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetFilter(
        &self,
        pvfilter: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsNameTranslate_Impl for ActiveDirectoryContractMock_Impl {
    fn SetChaseReferral(&self, lnchasereferral: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Init(&self, lnsettype: i32, bstradspath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitEx(
        &self,
        lnsettype: i32,
        bstradspath: &windows_core::BSTR,
        bstruserid: &windows_core::BSTR,
        bstrdomain: &windows_core::BSTR,
        bstrpassword: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Set(&self, lnsettype: i32, bstradspath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Get(&self, lnformattype: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEx(
        &self,
        lnformattype: i32,
        pvar: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetEx(
        &self,
        lnformattype: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IADsNamespaces_Impl for ActiveDirectoryContractMock_Impl {
    fn DefaultContainer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDefaultContainer(
        &self,
        bstrdefaultcontainer: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsNetAddress_Impl for ActiveDirectoryContractMock_Impl {
    fn AddressType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetAddressType(&self, lnaddresstype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Address(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetAddress(
        &self,
        vaddress: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsO_Impl for ActiveDirectoryContractMock_Impl {
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalityName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocalityName(&self, bstrlocalityname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostalAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPostalAddress(&self, bstrpostaladdress: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TelephoneNumber(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTelephoneNumber(
        &self,
        bstrtelephonenumber: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FaxNumber(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFaxNumber(&self, bstrfaxnumber: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SeeAlso(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSeeAlso(
        &self,
        vseealso: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsOU_Impl for ActiveDirectoryContractMock_Impl {
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LocalityName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocalityName(&self, bstrlocalityname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostalAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPostalAddress(&self, bstrpostaladdress: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TelephoneNumber(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTelephoneNumber(
        &self,
        bstrtelephonenumber: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FaxNumber(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFaxNumber(&self, bstrfaxnumber: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SeeAlso(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSeeAlso(
        &self,
        vseealso: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BusinessCategory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBusinessCategory(
        &self,
        bstrbusinesscategory: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsObjectOptions_Impl for ActiveDirectoryContractMock_Impl {
    fn GetOption(
        &self,
        lnoption: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetOption(
        &self,
        lnoption: i32,
        vvalue: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsOctetList_Impl for ActiveDirectoryContractMock_Impl {
    fn OctetList(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetOctetList(
        &self,
        voctetlist: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsOpenDSObject_Impl for ActiveDirectoryContractMock_Impl {
    fn OpenDSObject(
        &self,
        lpszdnname: &windows_core::BSTR,
        lpszusername: &windows_core::BSTR,
        lpszpassword: &windows_core::BSTR,
        lnreserved: i32,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IADsPath_Impl for ActiveDirectoryContractMock_Impl {
    fn Type(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetType(&self, lntype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn VolumeName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetVolumeName(&self, bstrvolumename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPath(&self, bstrpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsPathname_Impl for ActiveDirectoryContractMock_Impl {
    fn Set(&self, bstradspath: &windows_core::BSTR, lnsettype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDisplayType(&self, lndisplaytype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Retrieve(&self, lnformattype: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetNumElements(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetElement(&self, lnelementindex: i32) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn AddLeafElement(&self, bstrleafelement: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveLeafElement(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopyPath(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn GetEscapedElement(
        &self,
        lnreserved: i32,
        bstrinstr: &windows_core::BSTR,
    ) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn EscapedMode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEscapedMode(&self, lnescapedmode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsPostalAddress_Impl for ActiveDirectoryContractMock_Impl {
    fn PostalAddress(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPostalAddress(
        &self,
        vpostaladdress: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsPrintJob_Impl for ActiveDirectoryContractMock_Impl {
    fn HostPrintQueue(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn User(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn TimeSubmitted(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn TotalPages(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Size(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPriority(&self, lnpriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetStartTime(&self, dastarttime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UntilTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetUntilTime(&self, dauntiltime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Notify(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetNotify(&self, bstrnotify: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NotifyPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetNotifyPath(&self, bstrnotifypath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsPrintJobOperations_Impl for ActiveDirectoryContractMock_Impl {
    fn Status(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn TimeElapsed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PagesPrinted(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Position(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPosition(&self, lnposition: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsPrintQueue_Impl for ActiveDirectoryContractMock_Impl {
    fn PrinterPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPrinterPath(&self, bstrprinterpath: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Model(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetModel(&self, bstrmodel: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Datatype(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDatatype(&self, bstrdatatype: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrintProcessor(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPrintProcessor(
        &self,
        bstrprintprocessor: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Location(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLocation(&self, bstrlocation: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn StartTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetStartTime(&self, dastarttime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UntilTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetUntilTime(&self, dauntiltime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DefaultJobPriority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDefaultJobPriority(&self, lndefaultjobpriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Priority(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPriority(&self, lnpriority: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BannerPage(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBannerPage(&self, bstrbannerpage: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrintDevices(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPrintDevices(
        &self,
        vprintdevices: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NetAddresses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetNetAddresses(
        &self,
        vnetaddresses: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsPrintQueueOperations_Impl for ActiveDirectoryContractMock_Impl {
    fn Status(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn PrintJobs(&self) -> windows_core::Result<IADsCollection> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Purge(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsProperty_Impl for ActiveDirectoryContractMock_Impl {
    fn OID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOID(&self, bstroid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Syntax(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetSyntax(&self, bstrsyntax: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxRange(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxRange(&self, lnmaxrange: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MinRange(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMinRange(&self, lnminrange: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MultiValued(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetMultiValued(
        &self,
        fmultivalued: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Qualifiers(&self) -> windows_core::Result<IADsCollection> {
        self.not_implemented()
    }
}

impl IADsPropertyEntry_Impl for ActiveDirectoryContractMock_Impl {
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ADsType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetADsType(&self, lnadstype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ControlCode(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetControlCode(&self, lncontrolcode: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Values(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetValues(
        &self,
        vvalues: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsPropertyList_Impl for ActiveDirectoryContractMock_Impl {
    fn PropertyCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn Next(
        &self,
        pvariant: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Skip(&self, celements: i32) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Item(
        &self,
        varindex: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetPropertyItem(
        &self,
        bstrname: &windows_core::BSTR,
        lnadstype: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PutPropertyItem(
        &self,
        vardata: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ResetPropertyItem(
        &self,
        varentry: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PurgePropertyList(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsPropertyValue_Impl for ActiveDirectoryContractMock_Impl {
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ADsType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetADsType(&self, lnadstype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DNString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDNString(&self, bstrdnstring: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CaseExactString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCaseExactString(
        &self,
        bstrcaseexactstring: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CaseIgnoreString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetCaseIgnoreString(
        &self,
        bstrcaseignorestring: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PrintableString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetPrintableString(
        &self,
        bstrprintablestring: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NumericString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetNumericString(&self, bstrnumericstring: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Boolean(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetBoolean(&self, lnboolean: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Integer(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetInteger(&self, lninteger: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OctetString(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetOctetString(
        &self,
        voctetstring: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SecurityDescriptor(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn SetSecurityDescriptor(
        &self,
        psecuritydescriptor: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LargeInteger(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn SetLargeInteger(
        &self,
        plargeinteger: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UTCTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetUTCTime(&self, dautctime: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsPropertyValue2_Impl for ActiveDirectoryContractMock_Impl {
    fn GetObjectProperty(
        &self,
        lnadstype: *mut i32,
        pvprop: *mut windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PutObjectProperty(
        &self,
        lnadstype: i32,
        vprop: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsReplicaPointer_Impl for ActiveDirectoryContractMock_Impl {
    fn ServerName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetServerName(&self, bstrservername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReplicaType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetReplicaType(&self, lnreplicatype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReplicaNumber(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetReplicaNumber(&self, lnreplicanumber: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetCount(&self, lncount: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReplicaAddressHints(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetReplicaAddressHints(
        &self,
        vreplicaaddresshints: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsResource_Impl for ActiveDirectoryContractMock_Impl {
    fn User(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Path(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn LockCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IADsSecurityDescriptor_Impl for ActiveDirectoryContractMock_Impl {
    fn Revision(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetRevision(&self, lnrevision: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Control(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetControl(&self, lncontrol: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Owner(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOwner(&self, bstrowner: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OwnerDefaulted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetOwnerDefaulted(
        &self,
        fownerdefaulted: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Group(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetGroup(&self, bstrgroup: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GroupDefaulted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetGroupDefaulted(
        &self,
        fgroupdefaulted: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DiscretionaryAcl(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn SetDiscretionaryAcl(
        &self,
        pdiscretionaryacl: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DaclDefaulted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetDaclDefaulted(
        &self,
        fdacldefaulted: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SystemAcl(&self) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn SetSystemAcl(
        &self,
        psystemacl: windows_core::Ref<'_, windows::Win32::System::Com::IDispatch>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SaclDefaulted(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetSaclDefaulted(
        &self,
        fsacldefaulted: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CopySecurityDescriptor(
        &self,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
}

impl IADsSecurityUtility_Impl for ActiveDirectoryContractMock_Impl {
    fn GetSecurityDescriptor(
        &self,
        varpath: &windows::Win32::System::Variant::VARIANT,
        lpathformat: i32,
        lformat: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSecurityDescriptor(
        &self,
        varpath: &windows::Win32::System::Variant::VARIANT,
        lpathformat: i32,
        vardata: &windows::Win32::System::Variant::VARIANT,
        ldataformat: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ConvertSecurityDescriptor(
        &self,
        varsd: &windows::Win32::System::Variant::VARIANT,
        ldataformat: i32,
        loutformat: i32,
    ) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SecurityMask(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetSecurityMask(&self, lnsecuritymask: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsSession_Impl for ActiveDirectoryContractMock_Impl {
    fn User(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn Computer(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ComputerPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ConnectTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn IdleTime(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IADsSyntax_Impl for ActiveDirectoryContractMock_Impl {
    fn OleAutoDataType(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOleAutoDataType(&self, lnoleautodatatype: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsTimestamp_Impl for ActiveDirectoryContractMock_Impl {
    fn WholeSeconds(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetWholeSeconds(&self, lnwholeseconds: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EventID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetEventID(&self, lneventid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsTypedName_Impl for ActiveDirectoryContractMock_Impl {
    fn ObjectName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetObjectName(&self, bstrobjectname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Level(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetLevel(&self, lnlevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Interval(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetInterval(&self, lninterval: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsUser_Impl for ActiveDirectoryContractMock_Impl {
    fn BadLoginAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn BadLoginCount(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn LastLogin(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn LastLogoff(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn LastFailedLogin(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn PasswordLastChanged(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Division(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDivision(&self, bstrdivision: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Department(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDepartment(&self, bstrdepartment: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EmployeeID(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEmployeeID(&self, bstremployeeid: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FullName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFullName(&self, bstrfullname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FirstName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetFirstName(&self, bstrfirstname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LastName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLastName(&self, bstrlastname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OtherName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetOtherName(&self, bstrothername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NamePrefix(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetNamePrefix(&self, bstrnameprefix: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NameSuffix(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetNameSuffix(&self, bstrnamesuffix: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Title(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetTitle(&self, bstrtitle: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Manager(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetManager(&self, bstrmanager: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TelephoneHome(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetTelephoneHome(
        &self,
        vtelephonehome: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TelephoneMobile(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetTelephoneMobile(
        &self,
        vtelephonemobile: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TelephoneNumber(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetTelephoneNumber(
        &self,
        vtelephonenumber: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TelephonePager(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetTelephonePager(
        &self,
        vtelephonepager: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FaxNumber(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetFaxNumber(
        &self,
        vfaxnumber: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OfficeLocations(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetOfficeLocations(
        &self,
        vofficelocations: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostalAddresses(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPostalAddresses(
        &self,
        vpostaladdresses: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PostalCodes(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPostalCodes(
        &self,
        vpostalcodes: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SeeAlso(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetSeeAlso(
        &self,
        vseealso: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AccountDisabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetAccountDisabled(
        &self,
        faccountdisabled: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AccountExpirationDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetAccountExpirationDate(&self, daaccountexpirationdate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GraceLoginsAllowed(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetGraceLoginsAllowed(&self, lngraceloginsallowed: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GraceLoginsRemaining(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetGraceLoginsRemaining(&self, lngraceloginsremaining: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsAccountLocked(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetIsAccountLocked(
        &self,
        fisaccountlocked: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoginHours(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetLoginHours(
        &self,
        vloginhours: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoginWorkstations(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetLoginWorkstations(
        &self,
        vloginworkstations: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxLogins(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxLogins(&self, lnmaxlogins: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxStorage(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxStorage(&self, lnmaxstorage: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PasswordExpirationDate(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetPasswordExpirationDate(&self, dapasswordexpirationdate: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PasswordMinimumLength(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetPasswordMinimumLength(&self, lnpasswordminimumlength: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PasswordRequired(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetPasswordRequired(
        &self,
        fpasswordrequired: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RequireUniquePassword(
        &self,
    ) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetRequireUniquePassword(
        &self,
        frequireuniquepassword: windows::Win32::Foundation::VARIANT_BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EmailAddress(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetEmailAddress(&self, bstremailaddress: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HomeDirectory(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetHomeDirectory(&self, bstrhomedirectory: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Languages(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetLanguages(
        &self,
        vlanguages: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Profile(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetProfile(&self, bstrprofile: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LoginScript(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLoginScript(&self, bstrloginscript: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Picture(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetPicture(
        &self,
        vpicture: &windows::Win32::System::Variant::VARIANT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HomePage(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetHomePage(&self, bstrhomepage: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Groups(&self) -> windows_core::Result<IADsMembers> {
        self.not_implemented()
    }
    fn SetPassword(&self, newpassword: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ChangePassword(
        &self,
        bstroldpassword: &windows_core::BSTR,
        bstrnewpassword: &windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IADsWinNTSystemInfo_Impl for ActiveDirectoryContractMock_Impl {
    fn UserName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ComputerName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn DomainName(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn PDC(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl ICommonQuery_Impl for ActiveDirectoryContractMock_Impl {
    fn OpenQueryWindow(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        pquerywnd: *mut OPENQUERYWINDOW,
        ppdataobject: windows_core::OutRef<'_, windows::Win32::System::Com::IDataObject>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirectoryObject_Impl for ActiveDirectoryContractMock_Impl {
    fn GetObjectInformation(&self) -> windows_core::Result<*mut ADS_OBJECT_INFO> {
        self.not_implemented()
    }
    fn GetObjectAttributes(
        &self,
        pattributenames: *const windows_core::PCWSTR,
        dwnumberattributes: u32,
        ppattributeentries: *mut *mut ADS_ATTR_INFO,
        pdwnumattributesreturned: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetObjectAttributes(
        &self,
        pattributeentries: *const ADS_ATTR_INFO,
        dwnumattributes: u32,
    ) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn CreateDSObject(
        &self,
        pszrdnname: &windows_core::PCWSTR,
        pattributeentries: *const ADS_ATTR_INFO,
        dwnumattributes: u32,
    ) -> windows_core::Result<windows::Win32::System::Com::IDispatch> {
        self.not_implemented()
    }
    fn DeleteDSObject(&self, pszrdnname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirectorySchemaMgmt_Impl for ActiveDirectoryContractMock_Impl {
    fn EnumAttributes(
        &self,
        ppszattrnames: *const windows_core::PCWSTR,
        dwnumattributes: u32,
        ppattrdefinition: *const *const ADS_ATTR_DEF,
        pdwnumattributes: *const u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateAttributeDefinition(
        &self,
        pszattributename: &windows_core::PCWSTR,
        pattributedefinition: *const ADS_ATTR_DEF,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteAttributeDefinition(
        &self,
        pszattributename: &windows_core::PCWSTR,
        pattributedefinition: *const ADS_ATTR_DEF,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAttributeDefinition(
        &self,
        pszattributename: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumClasses(
        &self,
        ppszclassnames: *const windows_core::PCWSTR,
        dwnumclasses: u32,
        ppclassdefinition: *const *const ADS_CLASS_DEF,
        pdwnumclasses: *const u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteClassDefinition(
        &self,
        pszclassname: &windows_core::PCWSTR,
        pclassdefinition: *const ADS_CLASS_DEF,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateClassDefinition(
        &self,
        pszclassname: &windows_core::PCWSTR,
        pclassdefinition: *const ADS_CLASS_DEF,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteClassDefinition(
        &self,
        pszclassname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDirectorySearch_Impl for ActiveDirectoryContractMock_Impl {
    fn SetSearchPreference(
        &self,
        psearchprefs: *const ADS_SEARCHPREF_INFO,
        dwnumprefs: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ExecuteSearch(
        &self,
        pszsearchfilter: &windows_core::PCWSTR,
        pattributenames: *const windows_core::PCWSTR,
        dwnumberattributes: u32,
    ) -> windows_core::Result<ADS_SEARCH_HANDLE> {
        self.not_implemented()
    }
    fn AbandonSearch(&self, phsearchresult: ADS_SEARCH_HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFirstRow(&self, hsearchresult: ADS_SEARCH_HANDLE) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetNextRow(&self, hsearchresult: ADS_SEARCH_HANDLE) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetPreviousRow(&self, hsearchresult: ADS_SEARCH_HANDLE) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetNextColumnName(
        &self,
        hsearchhandle: ADS_SEARCH_HANDLE,
        ppszcolumnname: *mut windows_core::PWSTR,
    ) -> windows_core::HRESULT {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetColumn(
        &self,
        hsearchresult: ADS_SEARCH_HANDLE,
        szcolumnname: &windows_core::PCWSTR,
        psearchcolumn: *mut ADS_SEARCH_COLUMN,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeColumn(&self, psearchcolumn: *const ADS_SEARCH_COLUMN) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseSearchHandle(&self, hsearchresult: ADS_SEARCH_HANDLE) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDsAdminCreateObj_Impl for ActiveDirectoryContractMock_Impl {
    fn Initialize(
        &self,
        padscontainerobj: windows_core::Ref<'_, IADsContainer>,
        padscopysource: windows_core::Ref<'_, IADs>,
        lpszclassname: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateModal(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
    ) -> windows_core::Result<IADs> {
        self.not_implemented()
    }
}

impl IDsAdminNewObj_Impl for ActiveDirectoryContractMock_Impl {
    fn SetButtons(&self, ncurrindex: u32, bvalid: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPageCounts(&self, pntotal: *mut i32, pnstartindex: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDsAdminNewObjExt_Impl for ActiveDirectoryContractMock_Impl {
    fn Initialize(
        &self,
        padscontainerobj: windows_core::Ref<'_, IADsContainer>,
        padscopysource: windows_core::Ref<'_, IADs>,
        lpszclassname: &windows_core::PCWSTR,
        pdsadminnewobj: windows_core::Ref<'_, IDsAdminNewObj>,
        pdispinfo: *mut DSA_NEWOBJ_DISPINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPages(
        &self,
        lpfnaddpage: windows::Win32::UI::Controls::LPFNSVADDPROPSHEETPAGE,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetObject(&self, padsobj: windows_core::Ref<'_, IADs>) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteData(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        ucontext: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnError(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        hr: windows_core::HRESULT,
        ucontext: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetSummaryInfo(&self, pbstrtext: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDsAdminNewObjPrimarySite_Impl for ActiveDirectoryContractMock_Impl {
    fn CreateNew(&self, pszname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Commit(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDsAdminNotifyHandler_Impl for ActiveDirectoryContractMock_Impl {
    fn Initialize(
        &self,
        pextrainfo: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        pueventflags: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Begin(
        &self,
        uevent: u32,
        parg1: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        parg2: windows_core::Ref<'_, windows::Win32::System::Com::IDataObject>,
        puflags: *mut u32,
        pbstr: *mut windows_core::BSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Notify(&self, nitem: u32, uflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn End(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDsBrowseDomainTree_Impl for ActiveDirectoryContractMock_Impl {
    fn BrowseTo(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
        ppsztargetpath: *mut windows_core::PWSTR,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDomains(
        &self,
        ppdomaintree: *mut *mut DOMAIN_TREE,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FreeDomains(&self, ppdomaintree: *mut *mut DOMAIN_TREE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FlushCachedDomains(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetComputer(
        &self,
        pszcomputername: &windows_core::PCWSTR,
        pszusername: &windows_core::PCWSTR,
        pszpassword: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IDsDisplaySpecifier_Impl for ActiveDirectoryContractMock_Impl {
    fn SetServer(
        &self,
        pszserver: &windows_core::PCWSTR,
        pszusername: &windows_core::PCWSTR,
        pszpassword: &windows_core::PCWSTR,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLanguageID(&self, langid: u16) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDisplaySpecifier(
        &self,
        pszobjectclass: &windows_core::PCWSTR,
        riid: *const windows_core::GUID,
        ppv: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIconLocation(
        &self,
        pszobjectclass: &windows_core::PCWSTR,
        dwflags: u32,
        pszbuffer: windows_core::PWSTR,
        cchbuffer: i32,
        presid: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIcon(
        &self,
        pszobjectclass: &windows_core::PCWSTR,
        dwflags: u32,
        cxicon: i32,
        cyicon: i32,
    ) -> windows::Win32::UI::WindowsAndMessaging::HICON {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetFriendlyClassName(
        &self,
        pszobjectclass: &windows_core::PCWSTR,
        pszbuffer: windows_core::PWSTR,
        cchbuffer: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFriendlyAttributeName(
        &self,
        pszobjectclass: &windows_core::PCWSTR,
        pszattributename: &windows_core::PCWSTR,
        pszbuffer: windows_core::PWSTR,
        cchbuffer: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsClassContainer(
        &self,
        pszobjectclass: &windows_core::PCWSTR,
        pszadspath: &windows_core::PCWSTR,
        dwflags: u32,
    ) -> windows_core::BOOL {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
    fn GetClassCreationInfo(
        &self,
        pszobjectclass: &windows_core::PCWSTR,
        ppdscci: *mut *mut DSCLASSCREATIONINFO,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn EnumClassAttributes(
        &self,
        pszobjectclass: &windows_core::PCWSTR,
        pcbenum: LPDSENUMATTRIBUTES,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetAttributeADsType(&self, pszattributename: &windows_core::PCWSTR) -> ADSTYPE {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Default::default()
    }
}

impl IDsObjectPicker_Impl for ActiveDirectoryContractMock_Impl {
    fn Initialize(&self, pinitinfo: *mut DSOP_INIT_INFO) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InvokeDialog(
        &self,
        hwndparent: windows::Win32::Foundation::HWND,
    ) -> windows_core::Result<windows::Win32::System::Com::IDataObject> {
        self.not_implemented()
    }
}

impl IDsObjectPickerCredentials_Impl for ActiveDirectoryContractMock_Impl {
    fn SetCredentials(
        &self,
        szusername: &windows_core::PCWSTR,
        szpassword: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersistQuery_Impl for ActiveDirectoryContractMock_Impl {
    fn WriteString(
        &self,
        psection: &windows_core::PCWSTR,
        pvaluename: &windows_core::PCWSTR,
        pvalue: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadString(
        &self,
        psection: &windows_core::PCWSTR,
        pvaluename: &windows_core::PCWSTR,
        pbuffer: windows_core::PWSTR,
        cchbuffer: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteInt(
        &self,
        psection: &windows_core::PCWSTR,
        pvaluename: &windows_core::PCWSTR,
        value: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadInt(
        &self,
        psection: &windows_core::PCWSTR,
        pvaluename: &windows_core::PCWSTR,
        pvalue: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn WriteStruct(
        &self,
        psection: &windows_core::PCWSTR,
        pvaluename: &windows_core::PCWSTR,
        pstruct: *mut core::ffi::c_void,
        cbstruct: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ReadStruct(
        &self,
        psection: &windows_core::PCWSTR,
        pvaluename: &windows_core::PCWSTR,
        pstruct: *mut core::ffi::c_void,
        cbstruct: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Clear(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPersist_Impl for ActiveDirectoryContractMock_Impl {
    fn GetClassID(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
}

impl IPrivateDispatch_Impl for ActiveDirectoryContractMock_Impl {
    fn ADSIInitializeDispatchManager(&self, dwextensionid: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ADSIGetTypeInfoCount(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn ADSIGetTypeInfo(
        &self,
        itinfo: u32,
        lcid: u32,
    ) -> windows_core::Result<windows::Win32::System::Com::ITypeInfo> {
        self.not_implemented()
    }
    fn ADSIGetIDsOfNames(
        &self,
        riid: *const windows_core::GUID,
        rgsznames: *const *const u16,
        cnames: u32,
        lcid: u32,
    ) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn ADSIInvoke(
        &self,
        dispidmember: i32,
        riid: *const windows_core::GUID,
        lcid: u32,
        wflags: u16,
        pdispparams: *const windows::Win32::System::Com::DISPPARAMS,
        pvarresult: *mut windows::Win32::System::Variant::VARIANT,
        pexcepinfo: *mut windows::Win32::System::Com::EXCEPINFO,
        puargerr: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IPrivateUnknown_Impl for ActiveDirectoryContractMock_Impl {
    fn ADSIInitializeObject(
        &self,
        lpszusername: &windows_core::BSTR,
        lpszpassword: &windows_core::BSTR,
        lnreserved: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ADSIReleaseObject(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IQueryForm_Impl for ActiveDirectoryContractMock_Impl {
    fn Initialize(
        &self,
        hkform: windows::Win32::System::Registry::HKEY,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddForms(
        &self,
        paddformsproc: LPCQADDFORMSPROC,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPages(
        &self,
        paddpagesproc: LPCQADDPAGESPROC,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn active_directory_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ActiveDirectoryContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IADs>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Class)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GUID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ADsPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parent)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Schema)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetInfo)(interface.as_raw());
            let _ = (interface.vtable().SetInfo)(interface.as_raw());
            let _ = (interface.vtable().Get)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Put)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetInfoEx)(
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
            let interface = object.as_interface::<IADsADSystemInfo>();
            let _ = (interface.vtable().UserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ComputerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SiteName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DomainShortName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DomainDNSName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ForestDNSName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PDCRoleOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SchemaRoleOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsNativeMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetAnyDCName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDCSiteName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RefreshSchemaCache)(interface.as_raw());
            let _ = (interface.vtable().GetTrees)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsAccessControlEntry>();
            let _ = (interface.vtable().AccessMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAccessMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AceFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAceFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Flags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFlags)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ObjectType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetObjectType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().InheritedObjectType)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetInheritedObjectType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Trustee)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTrustee)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsAccessControlList>();
            let _ = (interface.vtable().AclRevision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAclRevision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AceCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAceCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAce)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAce)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyAccessList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsAcl>();
            let _ = (interface.vtable().ProtectedAttrName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetProtectedAttrName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SubjectName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSubjectName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Privileges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrivileges)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CopyAcl)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsAggregatee>();
            let _ =
                (interface.vtable().ConnectAsAggregatee)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisconnectAsAggregatee)(interface.as_raw());
            let _ =
                (interface.vtable().RelinquishInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RestoreInterface)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsAggregator>();
            let _ =
                (interface.vtable().ConnectAsAggregator)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisconnectAsAggregator)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IADsBackLink>();
            let _ = (interface.vtable().RemoteID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRemoteID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ObjectName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetObjectName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsCaseIgnoreList>();
            let _ = (interface.vtable().CaseIgnoreList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCaseIgnoreList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsClass>();
            let _ = (interface.vtable().PrimaryInterface)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCLSID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abstract)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAbstract)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Auxiliary)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuxiliary)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MandatoryProperties)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMandatoryProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OptionalProperties)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetOptionalProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NamingProperties)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetNamingProperties)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DerivedFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDerivedFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuxDerivedFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuxDerivedFrom)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PossibleSuperiors)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPossibleSuperiors)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Containment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContainment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Container)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetContainer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HelpFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHelpFileName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HelpFileContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHelpFileContext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Qualifiers)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsCollection>();
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Add)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IADsComputer>();
            let _ = (interface.vtable().ComputerID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Site)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Location)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrimaryUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrimaryUser)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Owner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Division)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDivision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Department)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDepartment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Role)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRole)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OperatingSystem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOperatingSystem)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().OperatingSystemVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOperatingSystemVersion)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Model)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Processor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ProcessorCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProcessorCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MemorySize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMemorySize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StorageCapacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStorageCapacity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNetAddresses)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsComputerOperations>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Shutdown)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsContainer>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Filter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFilter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Hints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHints)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Create)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Delete)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CopyHere)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MoveHere)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IADsDNWithBinary>();
            let _ = (interface.vtable().BinaryValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBinaryValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DNString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDNString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsDNWithString>();
            let _ = (interface.vtable().StringValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStringValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DNString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDNString)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsDeleteOps>();
            let _ = (interface.vtable().DeleteObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsDomain>();
            let _ = (interface.vtable().IsWorkgroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinPasswordLength)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetMinPasswordLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinPasswordAge)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinPasswordAge)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxPasswordAge)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxPasswordAge)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().MaxBadPasswordsAllowed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxBadPasswordsAllowed)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().PasswordHistoryLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPasswordHistoryLength)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PasswordAttributes)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPasswordAttributes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AutoUnlockInterval)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAutoUnlockInterval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LockoutObservationInterval)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLockoutObservationInterval)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IADsEmail>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAddress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsExtension>();
            let _ = (interface.vtable().Operate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PrivateGetIDsOfNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PrivateInvoke)(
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
            let interface = object.as_interface::<IADsFaxNumber>();
            let _ = (interface.vtable().TelephoneNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTelephoneNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Parameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetParameters)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsFileService>();
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxUserCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxUserCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsService>();
            let _ = (interface.vtable().HostComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHostComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDisplayName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServiceType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartupParameters)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetStartupParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ErrorControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetErrorControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoadOrderGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLoadOrderGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceAccountName)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetServiceAccountName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServiceAccountPath)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetServiceAccountPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Dependencies)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDependencies)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsFileServiceOperations>();
            let _ = (interface.vtable().Sessions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Resources)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsServiceOperations>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Start)(interface.as_raw());
            let _ = (interface.vtable().Stop)(interface.as_raw());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Continue)(interface.as_raw());
            let _ = (interface.vtable().SetPassword)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsFileShare>();
            let _ = (interface.vtable().CurrentUserCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HostComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHostComputer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxUserCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxUserCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsGroup>();
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Members)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsMember)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsHold>();
            let _ = (interface.vtable().ObjectName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetObjectName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Amount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAmount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsLargeInteger>();
            let _ = (interface.vtable().HighPart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHighPart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LowPart)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLowPart)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsLocality>();
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalityName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalityName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostalAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPostalAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeeAlso)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSeeAlso)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsMembers>();
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Filter)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFilter)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsNameTranslate>();
            let _ = (interface.vtable().SetChaseReferral)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Init)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InitEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Set)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Get)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetEx)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IADsNamespaces>();
            let _ = (interface.vtable().DefaultContainer)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDefaultContainer)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsNetAddress>();
            let _ = (interface.vtable().AddressType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAddressType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Address)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAddress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsO>();
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalityName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalityName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostalAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPostalAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TelephoneNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTelephoneNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeeAlso)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSeeAlso)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsOU>();
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LocalityName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocalityName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostalAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPostalAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TelephoneNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTelephoneNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeeAlso)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSeeAlso)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BusinessCategory)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetBusinessCategory)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsObjectOptions>();
            let _ = (interface.vtable().GetOption)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetOption)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IADsOctetList>();
            let _ = (interface.vtable().OctetList)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOctetList)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsOpenDSObject>();
            let _ = (interface.vtable().OpenDSObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IADsPath>();
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().VolumeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVolumeName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPath)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsPathname>();
            let _ = (interface.vtable().Set)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDisplayType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Retrieve)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetNumElements)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetElement)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddLeafElement)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveLeafElement)(interface.as_raw());
            let _ = (interface.vtable().CopyPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetEscapedElement)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EscapedMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEscapedMode)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsPostalAddress>();
            let _ = (interface.vtable().PostalAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPostalAddress)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsPrintJob>();
            let _ = (interface.vtable().HostPrintQueue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().User)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TimeSubmitted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TotalPages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Size)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UntilTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUntilTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Notify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotify)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NotifyPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNotifyPath)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsPrintJobOperations>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TimeElapsed)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PagesPrinted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Position)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPosition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IADsPrintQueue>();
            let _ = (interface.vtable().PrinterPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrinterPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Model)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetModel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Datatype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDatatype)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrintProcessor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrintProcessor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Location)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLocation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().StartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStartTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UntilTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUntilTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DefaultJobPriority)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDefaultJobPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Priority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPriority)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BannerPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBannerPage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrintDevices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrintDevices)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNetAddresses)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsPrintQueueOperations>();
            let _ = (interface.vtable().Status)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrintJobs)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().Purge)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IADsProperty>();
            let _ = (interface.vtable().OID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Syntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSyntax)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MinRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMinRange)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MultiValued)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMultiValued)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Qualifiers)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsPropertyEntry>();
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ADsType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetADsType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ControlCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetControlCode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Values)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetValues)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsPropertyList>();
            let _ = (interface.vtable().PropertyCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Next)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Skip)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Item)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyItem)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutPropertyItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ResetPropertyItem)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PurgePropertyList)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IADsPropertyValue>();
            let _ = (interface.vtable().Clear)(interface.as_raw());
            let _ = (interface.vtable().ADsType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetADsType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DNString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDNString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CaseExactString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCaseExactString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CaseIgnoreString)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetCaseIgnoreString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PrintableString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPrintableString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NumericString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNumericString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Boolean)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBoolean)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Integer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInteger)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OctetString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOctetString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SecurityDescriptor)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSecurityDescriptor)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LargeInteger)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLargeInteger)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UTCTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUTCTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsPropertyValue2>();
            let _ = (interface.vtable().GetObjectProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().PutObjectProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IADsReplicaPointer>();
            let _ = (interface.vtable().ServerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReplicaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReplicaType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ReplicaNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetReplicaNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCount)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ReplicaAddressHints)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetReplicaAddressHints)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsResource>();
            let _ = (interface.vtable().User)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Path)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LockCount)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsSecurityDescriptor>();
            let _ = (interface.vtable().Revision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRevision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Control)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetControl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Owner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOwner)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OwnerDefaulted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOwnerDefaulted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Group)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGroup)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GroupDefaulted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGroupDefaulted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DiscretionaryAcl)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetDiscretionaryAcl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DaclDefaulted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDaclDefaulted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SystemAcl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSystemAcl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SaclDefaulted)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSaclDefaulted)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().CopySecurityDescriptor)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsSecurityUtility>();
            let _ = (interface.vtable().GetSecurityDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSecurityDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ConvertSecurityDescriptor)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SecurityMask)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSecurityMask)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsSession>();
            let _ = (interface.vtable().User)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Computer)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ComputerPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ConnectTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IdleTime)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsSyntax>();
            let _ = (interface.vtable().OleAutoDataType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOleAutoDataType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsTimestamp>();
            let _ = (interface.vtable().WholeSeconds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetWholeSeconds)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EventID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEventID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsTypedName>();
            let _ = (interface.vtable().ObjectName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetObjectName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Level)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Interval)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInterval)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IADsUser>();
            let _ = (interface.vtable().BadLoginAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BadLoginCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastLogin)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastLogoff)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastFailedLogin)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().PasswordLastChanged)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Division)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDivision)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Department)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDepartment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().EmployeeID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEmployeeID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FullName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFullName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FirstName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFirstName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LastName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLastName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OtherName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOtherName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NamePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNamePrefix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NameSuffix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNameSuffix)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Title)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTitle)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Manager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetManager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TelephoneHome)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTelephoneHome)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TelephoneMobile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTelephoneMobile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TelephoneNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTelephoneNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().TelephonePager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTelephonePager)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFaxNumber)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OfficeLocations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOfficeLocations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostalAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPostalAddresses)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PostalCodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPostalCodes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SeeAlso)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetSeeAlso)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AccountDisabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAccountDisabled)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().AccountExpirationDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAccountExpirationDate)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GraceLoginsAllowed)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetGraceLoginsAllowed)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GraceLoginsRemaining)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGraceLoginsRemaining)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().IsAccountLocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsAccountLocked)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoginHours)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLoginHours)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoginWorkstations)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetLoginWorkstations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxLogins)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxLogins)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxStorage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxStorage)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().PasswordExpirationDate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPasswordExpirationDate)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().PasswordMinimumLength)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPasswordMinimumLength)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().PasswordRequired)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetPasswordRequired)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().RequireUniquePassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRequireUniquePassword)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EmailAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetEmailAddress)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HomeDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHomeDirectory)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Languages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLanguages)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Profile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetProfile)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LoginScript)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLoginScript)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Picture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPicture)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().HomePage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetHomePage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Groups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetPassword)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ChangePassword)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IADsWinNTSystemInfo>();
            let _ = (interface.vtable().UserName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ComputerName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DomainName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PDC)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<ICommonQuery>();
            let _ = (interface.vtable().OpenQueryWindow)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDirectoryObject>();
            let _ =
                (interface.vtable().GetObjectInformation)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetObjectAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetObjectAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDSObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteDSObject)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectorySchemaMgmt>();
            let _ = (interface.vtable().EnumAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateAttributeDefinition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteAttributeDefinition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteAttributeDefinition)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumClasses)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteClassDefinition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateClassDefinition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().DeleteClassDefinition)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDirectorySearch>();
            let _ = (interface.vtable().SetSearchPreference)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ExecuteSearch)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AbandonSearch)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFirstRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreviousRow)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetNextColumnName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetColumn)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FreeColumn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CloseSearchHandle)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDsAdminCreateObj>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateModal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDsAdminNewObj>();
            let _ = (interface.vtable().SetButtons)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPageCounts)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDsAdminNewObjExt>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddPages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetObject)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().WriteData)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OnError)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetSummaryInfo)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDsAdminNewObjPrimarySite>();
            let _ = (interface.vtable().CreateNew)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Commit)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDsAdminNotifyHandler>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Begin)(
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
            );
            let _ = (interface.vtable().End)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IDsBrowseDomainTree>();
            let _ = (interface.vtable().BrowseTo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDomains)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FreeDomains)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FlushCachedDomains)(interface.as_raw());
            let _ = (interface.vtable().SetComputer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDsDisplaySpecifier>();
            let _ = (interface.vtable().SetServer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLanguageID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDisplaySpecifier)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIconLocation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIcon)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFriendlyClassName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFriendlyAttributeName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsClassContainer)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetClassCreationInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().EnumClassAttributes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetAttributeADsType)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IDsObjectPicker>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InvokeDialog)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IDsObjectPickerCredentials>();
            let _ = (interface.vtable().SetCredentials)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IPersistQuery>();
            let _ = (interface.vtable().WriteString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteInt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadInt)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().WriteStruct)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ReadStruct)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Clear)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IPersist>();
            let _ = (interface.vtable().GetClassID)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IPrivateDispatch>();
            let _ = (interface.vtable().ADSIInitializeDispatchManager)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().ADSIGetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ADSIGetTypeInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ADSIGetIDsOfNames)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ADSIInvoke)(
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
            let interface = object.as_interface::<IPrivateUnknown>();
            let _ = (interface.vtable().ADSIInitializeObject)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ADSIReleaseObject)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IQueryForm>();
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddForms)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddPages)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        663,
        "every cataloged Windows.Win32.Networking.ActiveDirectory COM method and required base vtable slot was dispatched"
    );
}
