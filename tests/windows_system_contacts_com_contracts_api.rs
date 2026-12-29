#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::System::Contacts::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IContact,
    IContactAggregationAggregate,
    IContactAggregationAggregateCollection,
    IContactAggregationContact,
    IContactAggregationContactCollection,
    IContactAggregationGroup,
    IContactAggregationGroupCollection,
    IContactAggregationLink,
    IContactAggregationLinkCollection,
    IContactAggregationManager,
    IContactAggregationServerPerson,
    IContactAggregationServerPersonCollection,
    IContactCollection,
    IContactManager,
    IContactProperties,
    IContactPropertyCollection
)]
#[derive(Default)]
struct ContactsContractMock {
    invocations: AtomicUsize,
}

impl ContactsContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IContact_Impl for ContactsContractMock_Impl {
    fn GetContactID(
        &self,
        pszcontactid: windows_core::PWSTR,
        cchcontactid: u32,
        pdwcchcontactidrequired: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPath(
        &self,
        pszpath: windows_core::PWSTR,
        cchpath: u32,
        pdwcchpathrequired: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CommitChanges(&self, dwcommitflags: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContactAggregationAggregate_Impl for ContactsContractMock_Impl {
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetComponentItems(&self) -> windows_core::Result<IContactAggregationContactCollection> {
        self.not_implemented()
    }
    fn Link(&self, paggregateid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn get_Groups(
        &self,
        options: CONTACT_AGGREGATION_COLLECTION_OPTIONS,
    ) -> windows_core::Result<IContactAggregationGroupCollection> {
        self.not_implemented()
    }
    fn AntiLink(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetAntiLink(&self, pantilink: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FavoriteOrder(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFavoriteOrder(&self, favoriteorder: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
}

impl IContactAggregationAggregateCollection_Impl for ContactsContractMock_Impl {
    fn FindFirst(&self) -> windows_core::Result<IContactAggregationAggregate> {
        self.not_implemented()
    }
    fn FindFirstByAntiLinkId(
        &self,
        pantilinkid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IContactAggregationAggregate> {
        self.not_implemented()
    }
    fn FindNext(&self) -> windows_core::Result<IContactAggregationAggregate> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
}

impl IContactAggregationContact_Impl for ContactsContractMock_Impl {
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MoveToAggregate(&self, paggregateid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Unlink(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AccountId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetAccountId(&self, paccountid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AggregateId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn IsMe(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn IsExternal(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn NetworkSourceId(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetNetworkSourceId(&self, networksourceid: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NetworkSourceIdString(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetNetworkSourceIdString(
        &self,
        pnetworksourceid: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteObjectId(&self) -> windows_core::Result<*mut CONTACT_AGGREGATION_BLOB> {
        self.not_implemented()
    }
    fn SetRemoteObjectId(
        &self,
        premoteobjectid: *const CONTACT_AGGREGATION_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SyncIdentityHash(&self) -> windows_core::Result<*mut CONTACT_AGGREGATION_BLOB> {
        self.not_implemented()
    }
    fn SetSyncIdentityHash(
        &self,
        psyncidentityhash: *const CONTACT_AGGREGATION_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContactAggregationContactCollection_Impl for ContactsContractMock_Impl {
    fn FindFirst(&self) -> windows_core::Result<IContactAggregationContact> {
        self.not_implemented()
    }
    fn FindNext(&self) -> windows_core::Result<IContactAggregationContact> {
        self.not_implemented()
    }
    fn FindFirstByIdentityHash(
        &self,
        psourcetype: &windows_core::PCWSTR,
        paccountid: &windows_core::PCWSTR,
        pidentityhash: *const CONTACT_AGGREGATION_BLOB,
    ) -> windows_core::Result<IContactAggregationContact> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn FindFirstByRemoteId(
        &self,
        psourcetype: &windows_core::PCWSTR,
        paccountid: &windows_core::PCWSTR,
        premoteobjectid: *const CONTACT_AGGREGATION_BLOB,
    ) -> windows_core::Result<IContactAggregationContact> {
        self.not_implemented()
    }
}

impl IContactAggregationGroup_Impl for ContactsContractMock_Impl {
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Add(&self, paggregateid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, paggregateid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Members(&self) -> windows_core::Result<IContactAggregationAggregateCollection> {
        self.not_implemented()
    }
    fn GlobalObjectId(&self) -> windows_core::Result<windows_core::GUID> {
        self.not_implemented()
    }
    fn SetGlobalObjectId(
        &self,
        pglobalobjectid: *const windows_core::GUID,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetName(&self, pname: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContactAggregationGroupCollection_Impl for ContactsContractMock_Impl {
    fn FindFirst(&self) -> windows_core::Result<IContactAggregationGroup> {
        self.not_implemented()
    }
    fn FindFirstByGlobalObjectId(
        &self,
        pglobalobjectid: *const windows_core::GUID,
    ) -> windows_core::Result<IContactAggregationGroup> {
        self.not_implemented()
    }
    fn FindNext(&self) -> windows_core::Result<IContactAggregationGroup> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IContactAggregationLink_Impl for ContactsContractMock_Impl {
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AccountId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetAccountId(&self, paccountid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn IsLinkResolved(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetIsLinkResolved(&self, islinkresolved: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NetworkSourceIdString(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetNetworkSourceIdString(
        &self,
        pnetworksourceid: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoteObjectId(&self) -> windows_core::Result<*mut CONTACT_AGGREGATION_BLOB> {
        self.not_implemented()
    }
    fn SetRemoteObjectId(
        &self,
        premoteobjectid: *const CONTACT_AGGREGATION_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServerPerson(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetServerPerson(&self, pserverpersonid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ServerPersonBaseline(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetServerPersonBaseline(
        &self,
        pserverpersonid: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SyncIdentityHash(&self) -> windows_core::Result<*mut CONTACT_AGGREGATION_BLOB> {
        self.not_implemented()
    }
    fn SetSyncIdentityHash(
        &self,
        psyncidentityhash: *const CONTACT_AGGREGATION_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContactAggregationLinkCollection_Impl for ContactsContractMock_Impl {
    fn FindFirst(&self) -> windows_core::Result<IContactAggregationLink> {
        self.not_implemented()
    }
    fn FindFirstByRemoteId(
        &self,
        psourcetype: &windows_core::PCWSTR,
        paccountid: &windows_core::PCWSTR,
        premoteid: *const CONTACT_AGGREGATION_BLOB,
    ) -> windows_core::Result<IContactAggregationLink> {
        self.not_implemented()
    }
    fn FindNext(&self) -> windows_core::Result<IContactAggregationLink> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IContactAggregationManager_Impl for ContactsContractMock_Impl {
    fn GetVersionInfo(
        &self,
        plmajorversion: *mut i32,
        plminorversion: *mut i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateOrOpenGroup(
        &self,
        pgroupname: &windows_core::PCWSTR,
        options: CONTACT_AGGREGATION_CREATE_OR_OPEN_OPTIONS,
        pcreatedgroup: *mut windows_core::BOOL,
    ) -> windows_core::Result<IContactAggregationGroup> {
        self.not_implemented()
    }
    fn CreateExternalContact(&self) -> windows_core::Result<IContactAggregationContact> {
        self.not_implemented()
    }
    fn CreateServerPerson(&self) -> windows_core::Result<IContactAggregationServerPerson> {
        self.not_implemented()
    }
    fn CreateServerContactLink(&self) -> windows_core::Result<IContactAggregationLink> {
        self.not_implemented()
    }
    fn Flush(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OpenAggregateContact(
        &self,
        pitemid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IContactAggregationAggregate> {
        self.not_implemented()
    }
    fn OpenContact(
        &self,
        pitemid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IContactAggregationContact> {
        self.not_implemented()
    }
    fn OpenServerContactLink(
        &self,
        pitemid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IContactAggregationLink> {
        self.not_implemented()
    }
    fn OpenServerPerson(
        &self,
        pitemid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IContactAggregationServerPerson> {
        self.not_implemented()
    }
    fn get_Contacts(
        &self,
        options: CONTACT_AGGREGATION_COLLECTION_OPTIONS,
    ) -> windows_core::Result<IContactAggregationContactCollection> {
        self.not_implemented()
    }
    fn get_AggregateContacts(
        &self,
        options: CONTACT_AGGREGATION_COLLECTION_OPTIONS,
    ) -> windows_core::Result<IContactAggregationAggregateCollection> {
        self.not_implemented()
    }
    fn get_Groups(
        &self,
        options: CONTACT_AGGREGATION_COLLECTION_OPTIONS,
    ) -> windows_core::Result<IContactAggregationGroupCollection> {
        self.not_implemented()
    }
    fn ServerPersons(&self) -> windows_core::Result<IContactAggregationServerPersonCollection> {
        self.not_implemented()
    }
    fn get_ServerContactLinks(
        &self,
        ppersonitemid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IContactAggregationLinkCollection> {
        self.not_implemented()
    }
}

impl IContactAggregationServerPerson_Impl for ContactsContractMock_Impl {
    fn Delete(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Save(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AggregateId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetAggregateId(&self, paggregateid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AntiLink(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetAntiLink(&self, pantilink: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AntiLinkBaseline(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetAntiLinkBaseline(&self, pantilink: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FavoriteOrder(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFavoriteOrder(&self, favoriteorder: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn FavoriteOrderBaseline(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetFavoriteOrderBaseline(&self, favoriteorder: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Groups(&self) -> windows_core::Result<*mut CONTACT_AGGREGATION_BLOB> {
        self.not_implemented()
    }
    fn SetGroups(&self, pgroups: *const CONTACT_AGGREGATION_BLOB) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GroupsBaseline(&self) -> windows_core::Result<*mut CONTACT_AGGREGATION_BLOB> {
        self.not_implemented()
    }
    fn SetGroupsBaseline(
        &self,
        pgroups: *const CONTACT_AGGREGATION_BLOB,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Id(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn IsTombstone(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetIsTombstone(&self, istombstone: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LinkedAggregateId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetLinkedAggregateId(
        &self,
        plinkedaggregateid: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ObjectId(&self) -> windows_core::Result<windows_core::PWSTR> {
        self.not_implemented()
    }
    fn SetObjectId(&self, pobjectid: &windows_core::PCWSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContactAggregationServerPersonCollection_Impl for ContactsContractMock_Impl {
    fn FindFirst(&self) -> windows_core::Result<IContactAggregationServerPerson> {
        self.not_implemented()
    }
    fn FindFirstByServerId(
        &self,
        pserverid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IContactAggregationServerPerson> {
        self.not_implemented()
    }
    fn FindFirstByAggregateId(
        &self,
        paggregateid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IContactAggregationServerPerson> {
        self.not_implemented()
    }
    fn FindFirstByLinkedAggregateId(
        &self,
        paggregateid: &windows_core::PCWSTR,
    ) -> windows_core::Result<IContactAggregationServerPerson> {
        self.not_implemented()
    }
    fn FindNext(&self) -> windows_core::Result<IContactAggregationServerPerson> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IContactCollection_Impl for ContactsContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Next(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrent(&self) -> windows_core::Result<IContact> {
        self.not_implemented()
    }
}

impl IContactManager_Impl for ContactsContractMock_Impl {
    fn Initialize(
        &self,
        pszappname: &windows_core::PCWSTR,
        pszappversion: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Load(&self, pszcontactid: &windows_core::PCWSTR) -> windows_core::Result<IContact> {
        self.not_implemented()
    }
    fn MergeContactIDs(
        &self,
        psznewcontactid: &windows_core::PCWSTR,
        pszoldcontactid: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetMeContact(&self) -> windows_core::Result<IContact> {
        self.not_implemented()
    }
    fn SetMeContact(
        &self,
        pmecontact: windows_core::Ref<'_, IContact>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetContactCollection(&self) -> windows_core::Result<IContactCollection> {
        self.not_implemented()
    }
}

impl IContactProperties_Impl for ContactsContractMock_Impl {
    fn GetString(
        &self,
        pszpropertyname: &windows_core::PCWSTR,
        dwflags: u32,
        pszvalue: windows_core::PWSTR,
        cchvalue: u32,
        pdwcchpropertyvaluerequired: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDate(
        &self,
        pszpropertyname: &windows_core::PCWSTR,
        dwflags: u32,
        pftdatetime: *mut windows::Win32::Foundation::FILETIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetBinary(
        &self,
        pszpropertyname: &windows_core::PCWSTR,
        dwflags: u32,
        pszcontenttype: windows_core::PWSTR,
        cchcontenttype: u32,
        pdwcchcontenttyperequired: *mut u32,
        ppstream: windows_core::OutRef<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetLabels(
        &self,
        pszarrayelementname: &windows_core::PCWSTR,
        dwflags: u32,
        pszlabels: windows_core::PWSTR,
        cchlabels: u32,
        pdwcchlabelsrequired: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetString(
        &self,
        pszpropertyname: &windows_core::PCWSTR,
        dwflags: u32,
        pszvalue: &windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDate(
        &self,
        pszpropertyname: &windows_core::PCWSTR,
        dwflags: u32,
        ftdatetime: &windows::Win32::Foundation::FILETIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBinary(
        &self,
        pszpropertyname: &windows_core::PCWSTR,
        dwflags: u32,
        pszcontenttype: &windows_core::PCWSTR,
        pstream: windows_core::Ref<'_, windows::Win32::System::Com::IStream>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLabels(
        &self,
        pszarrayelementname: &windows_core::PCWSTR,
        dwflags: u32,
        dwlabelcount: u32,
        ppszlabels: *const windows_core::PCWSTR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateArrayNode(
        &self,
        pszarrayname: &windows_core::PCWSTR,
        dwflags: u32,
        fappend: windows_core::BOOL,
        psznewarrayelementname: windows_core::PWSTR,
        cchnewarrayelementname: u32,
        pdwcchnewarrayelementnamerequired: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteProperty(
        &self,
        pszpropertyname: &windows_core::PCWSTR,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteArrayNode(
        &self,
        pszarrayelementname: &windows_core::PCWSTR,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteLabels(
        &self,
        pszarrayelementname: &windows_core::PCWSTR,
        dwflags: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyCollection(
        &self,
        pppropertycollection: windows_core::OutRef<'_, IContactPropertyCollection>,
        dwflags: u32,
        pszmultivaluename: &windows_core::PCWSTR,
        dwlabelcount: u32,
        ppszlabels: *const windows_core::PCWSTR,
        fanylabelmatches: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IContactPropertyCollection_Impl for ContactsContractMock_Impl {
    fn Reset(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Next(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyName(
        &self,
        pszpropertyname: windows_core::PWSTR,
        cchpropertyname: u32,
        pdwcchpropertynamerequired: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyType(&self, pdwtype: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyVersion(&self, pdwversion: *mut u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyModificationDate(
        &self,
        pftmodificationdate: *mut windows::Win32::Foundation::FILETIME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPropertyArrayElementID(
        &self,
        pszarrayelementid: windows_core::PWSTR,
        ccharrayelementid: u32,
        pdwccharrayelementidrequired: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn contacts_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(ContactsContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IContact>();
            let _ = (interface.vtable().GetContactID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPath)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CommitChanges)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactAggregationAggregate>();
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().GetComponentItems)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Link)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_Groups)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AntiLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAntiLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FavoriteOrder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFavoriteOrder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactAggregationAggregateCollection>();
            let _ = (interface.vtable().FindFirst)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindFirstByAntiLinkId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactAggregationContact>();
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().MoveToAggregate)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Unlink)(interface.as_raw());
            let _ = (interface.vtable().AccountId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAccountId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AggregateId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsMe)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsExternal)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NetworkSourceId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNetworkSourceId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().NetworkSourceIdString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNetworkSourceIdString)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoteObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRemoteObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SyncIdentityHash)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSyncIdentityHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactAggregationContactCollection>();
            let _ = (interface.vtable().FindFirst)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindFirstByIdentityHash)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindFirstByRemoteId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IContactAggregationGroup>();
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().Add)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Members)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GlobalObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGlobalObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactAggregationGroupCollection>();
            let _ = (interface.vtable().FindFirst)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindFirstByGlobalObjectId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactAggregationLink>();
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().AccountId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAccountId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsLinkResolved)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsLinkResolved)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().NetworkSourceIdString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetNetworkSourceIdString)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().RemoteObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRemoteObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ServerPerson)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServerPerson)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().ServerPersonBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetServerPersonBaseline)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SyncIdentityHash)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetSyncIdentityHash)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactAggregationLinkCollection>();
            let _ = (interface.vtable().FindFirst)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindFirstByRemoteId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactAggregationManager>();
            let _ = (interface.vtable().GetVersionInfo)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateOrOpenGroup)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().CreateExternalContact)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateServerPerson)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateServerContactLink)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Flush)(interface.as_raw());
            let _ = (interface.vtable().OpenAggregateContact)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OpenContact)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OpenServerContactLink)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().OpenServerPerson)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_Contacts)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_AggregateContacts)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().get_Groups)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ServerPersons)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().get_ServerContactLinks)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IContactAggregationServerPerson>();
            let _ = (interface.vtable().Delete)(interface.as_raw());
            let _ = (interface.vtable().Save)(interface.as_raw());
            let _ = (interface.vtable().AggregateId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAggregateId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AntiLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAntiLink)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AntiLinkBaseline)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetAntiLinkBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FavoriteOrder)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFavoriteOrder)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().FavoriteOrderBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetFavoriteOrderBaseline)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Groups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GroupsBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGroupsBaseline)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Id)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsTombstone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsTombstone)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LinkedAggregateId)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetLinkedAggregateId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ObjectId)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetObjectId)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactAggregationServerPersonCollection>();
            let _ = (interface.vtable().FindFirst)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().FindFirstByServerId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindFirstByAggregateId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindFirstByLinkedAggregateId)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().FindNext)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactCollection>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Next)(interface.as_raw());
            let _ = (interface.vtable().GetCurrent)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactManager>();
            let _ = (interface.vtable().Initialize)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Load)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().MergeContactIDs)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetMeContact)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMeContact)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetContactCollection)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IContactProperties>();
            let _ = (interface.vtable().GetString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetBinary)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetLabels)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetString)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetBinary)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetLabels)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateArrayNode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteProperty)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteArrayNode)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().DeleteLabels)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyCollection)(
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
            let interface = object.as_interface::<IContactPropertyCollection>();
            let _ = (interface.vtable().Reset)(interface.as_raw());
            let _ = (interface.vtable().Next)(interface.as_raw());
            let _ = (interface.vtable().GetPropertyName)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPropertyModificationDate)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPropertyArrayElementID)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        147,
        "every cataloged Windows.Win32.System.Contacts COM method and required base vtable slot was dispatched"
    );
}
