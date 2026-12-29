#![cfg(windows)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::Security::Authorization::*;
use windows::Win32::System::Com::*;
use windows_core::{ComObject, Interface, implement};

#[path = "native/com_contract_util.rs"]
mod com_contract_util;

#[implement(
    IAzApplication,
    IDispatch,
    IAzApplication2,
    IAzApplication3,
    IAzApplicationGroup,
    IAzApplicationGroup2,
    IAzApplicationGroups,
    IAzApplications,
    IAzAuthorizationStore,
    IAzAuthorizationStore2,
    IAzAuthorizationStore3,
    IAzBizRuleContext,
    IAzBizRuleInterfaces,
    IAzBizRuleParameters,
    IAzClientContext,
    IAzClientContext2,
    IAzClientContext3,
    IAzNameResolver,
    IAzObjectPicker,
    IAzOperation,
    IAzOperation2,
    IAzOperations,
    IAzPrincipalLocator,
    IAzRole,
    IAzRoleAssignment,
    IAzRoleAssignments,
    IAzRoleDefinition,
    IAzTask,
    IAzRoleDefinitions,
    IAzRoles,
    IAzScope,
    IAzScope2,
    IAzScopes,
    IAzTask2,
    IAzTasks
)]
#[derive(Default)]
struct AuthorizationContractMock {
    invocations: AtomicUsize,
}

impl AuthorizationContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl_com_contract_idispatch!(AuthorizationContractMock_Impl);

impl IAzApplication_Impl for AuthorizationContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetApplicationData(&self, bstrapplicationdata: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AuthzInterfaceClsid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetAuthzInterfaceClsid(&self, bstrprop: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Version(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetVersion(&self, bstrprop: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateAudits(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetGenerateAudits(&self, bprop: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplyStoreSacl(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetApplyStoreSacl(&self, bprop: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Writable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetProperty(&self, lpropid: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProperty(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PolicyAdministrators(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PolicyReaders(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddPolicyAdministrator(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyAdministrator(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPolicyReader(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyReader(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Scopes(&self) -> windows_core::Result<IAzScopes> {
        self.not_implemented()
    }
    fn OpenScope(&self, bstrscopename: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzScope> {
        self.not_implemented()
    }
    fn CreateScope(&self, bstrscopename: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzScope> {
        self.not_implemented()
    }
    fn DeleteScope(&self, bstrscopename: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Operations(&self) -> windows_core::Result<IAzOperations> {
        self.not_implemented()
    }
    fn OpenOperation(&self, bstroperationname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzOperation> {
        self.not_implemented()
    }
    fn CreateOperation(&self, bstroperationname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzOperation> {
        self.not_implemented()
    }
    fn DeleteOperation(&self, bstroperationname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Tasks(&self) -> windows_core::Result<IAzTasks> {
        self.not_implemented()
    }
    fn OpenTask(&self, bstrtaskname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzTask> {
        self.not_implemented()
    }
    fn CreateTask(&self, bstrtaskname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzTask> {
        self.not_implemented()
    }
    fn DeleteTask(&self, bstrtaskname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationGroups(&self) -> windows_core::Result<IAzApplicationGroups> {
        self.not_implemented()
    }
    fn OpenApplicationGroup(&self, bstrgroupname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzApplicationGroup> {
        self.not_implemented()
    }
    fn CreateApplicationGroup(&self, bstrgroupname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzApplicationGroup> {
        self.not_implemented()
    }
    fn DeleteApplicationGroup(&self, bstrgroupname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Roles(&self) -> windows_core::Result<IAzRoles> {
        self.not_implemented()
    }
    fn OpenRole(&self, bstrrolename: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzRole> {
        self.not_implemented()
    }
    fn CreateRole(&self, bstrrolename: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzRole> {
        self.not_implemented()
    }
    fn DeleteRole(&self, bstrrolename: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeClientContextFromToken(&self, ulltokenhandle: u64, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzClientContext> {
        self.not_implemented()
    }
    fn AddPropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Submit(&self, lflags: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeClientContextFromName(&self, clientname: &windows_core::BSTR, domainname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzClientContext> {
        self.not_implemented()
    }
    fn DelegatedPolicyUsers(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddDelegatedPolicyUser(&self, bstrdelegatedpolicyuser: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteDelegatedPolicyUser(&self, bstrdelegatedpolicyuser: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InitializeClientContextFromStringSid(&self, sidstring: &windows_core::BSTR, loptions: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzClientContext> {
        self.not_implemented()
    }
    fn PolicyAdministratorsName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PolicyReadersName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddPolicyAdministratorName(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyAdministratorName(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPolicyReaderName(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyReaderName(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DelegatedPolicyUsersName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddDelegatedPolicyUserName(&self, bstrdelegatedpolicyuser: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteDelegatedPolicyUserName(&self, bstrdelegatedpolicyuser: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAzApplication2_Impl for AuthorizationContractMock_Impl {
    fn InitializeClientContextFromToken2(&self, ultokenhandlelowpart: u32, ultokenhandlehighpart: u32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzClientContext2> {
        self.not_implemented()
    }
    fn InitializeClientContext2(&self, identifyingstring: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzClientContext2> {
        self.not_implemented()
    }
}

impl IAzApplication3_Impl for AuthorizationContractMock_Impl {
    fn ScopeExists(&self, bstrscopename: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn OpenScope2(&self, bstrscopename: &windows_core::BSTR) -> windows_core::Result<IAzScope2> {
        self.not_implemented()
    }
    fn CreateScope2(&self, bstrscopename: &windows_core::BSTR) -> windows_core::Result<IAzScope2> {
        self.not_implemented()
    }
    fn DeleteScope2(&self, bstrscopename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RoleDefinitions(&self) -> windows_core::Result<IAzRoleDefinitions> {
        self.not_implemented()
    }
    fn CreateRoleDefinition(&self, bstrroledefinitionname: &windows_core::BSTR) -> windows_core::Result<IAzRoleDefinition> {
        self.not_implemented()
    }
    fn OpenRoleDefinition(&self, bstrroledefinitionname: &windows_core::BSTR) -> windows_core::Result<IAzRoleDefinition> {
        self.not_implemented()
    }
    fn DeleteRoleDefinition(&self, bstrroledefinitionname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RoleAssignments(&self) -> windows_core::Result<IAzRoleAssignments> {
        self.not_implemented()
    }
    fn CreateRoleAssignment(&self, bstrroleassignmentname: &windows_core::BSTR) -> windows_core::Result<IAzRoleAssignment> {
        self.not_implemented()
    }
    fn OpenRoleAssignment(&self, bstrroleassignmentname: &windows_core::BSTR) -> windows_core::Result<IAzRoleAssignment> {
        self.not_implemented()
    }
    fn DeleteRoleAssignment(&self, bstrroleassignmentname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BizRulesEnabled(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn SetBizRulesEnabled(&self, benabled: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAzApplicationGroup_Impl for AuthorizationContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Type(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetType(&self, lprop: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LdapQuery(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetLdapQuery(&self, bstrprop: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppMembers(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AppNonMembers(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Members(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn NonMembers(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAppMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAppMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAppNonMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAppNonMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddNonMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteNonMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Writable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetProperty(&self, lpropid: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProperty(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Submit(&self, lflags: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddMemberName(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteMemberName(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddNonMemberName(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteNonMemberName(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MembersName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn NonMembersName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IAzApplicationGroup2_Impl for AuthorizationContractMock_Impl {
    fn BizRule(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBizRule(&self, bstrprop: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BizRuleLanguage(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBizRuleLanguage(&self, bstrprop: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BizRuleImportedPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBizRuleImportedPath(&self, bstrprop: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RoleAssignments(&self, bstrscopename: &windows_core::BSTR, brecursive: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<IAzRoleAssignments> {
        self.not_implemented()
    }
}

impl IAzApplicationGroups_Impl for AuthorizationContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IAzApplications_Impl for AuthorizationContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IAzAuthorizationStore_Impl for AuthorizationContractMock_Impl {
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetApplicationData(&self, bstrapplicationdata: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DomainTimeout(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetDomainTimeout(&self, lprop: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ScriptEngineTimeout(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetScriptEngineTimeout(&self, lprop: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MaxScriptEngines(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetMaxScriptEngines(&self, lprop: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GenerateAudits(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetGenerateAudits(&self, bprop: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Writable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetProperty(&self, lpropid: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProperty(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPropertyItem(&self, lpropid: AZ_PROP_CONSTANTS, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PolicyAdministrators(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PolicyReaders(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddPolicyAdministrator(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyAdministrator(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPolicyReader(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyReader(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Initialize(&self, lflags: AZ_PROP_CONSTANTS, bstrpolicyurl: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn UpdateCache(&self, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Delete(&self, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Applications(&self) -> windows_core::Result<IAzApplications> {
        self.not_implemented()
    }
    fn OpenApplication(&self, bstrapplicationname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzApplication> {
        self.not_implemented()
    }
    fn CreateApplication(&self, bstrapplicationname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzApplication> {
        self.not_implemented()
    }
    fn DeleteApplication(&self, bstrapplicationname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationGroups(&self) -> windows_core::Result<IAzApplicationGroups> {
        self.not_implemented()
    }
    fn CreateApplicationGroup(&self, bstrgroupname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzApplicationGroup> {
        self.not_implemented()
    }
    fn OpenApplicationGroup(&self, bstrgroupname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzApplicationGroup> {
        self.not_implemented()
    }
    fn DeleteApplicationGroup(&self, bstrgroupname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Submit(&self, lflags: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DelegatedPolicyUsers(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddDelegatedPolicyUser(&self, bstrdelegatedpolicyuser: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteDelegatedPolicyUser(&self, bstrdelegatedpolicyuser: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn TargetMachine(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn ApplyStoreSacl(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetApplyStoreSacl(&self, bapplystoresacl: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PolicyAdministratorsName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PolicyReadersName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddPolicyAdministratorName(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyAdministratorName(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPolicyReaderName(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyReaderName(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DelegatedPolicyUsersName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddDelegatedPolicyUserName(&self, bstrdelegatedpolicyuser: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteDelegatedPolicyUserName(&self, bstrdelegatedpolicyuser: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CloseApplication(&self, bstrapplicationname: &windows_core::BSTR, lflag: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAzAuthorizationStore2_Impl for AuthorizationContractMock_Impl {
    fn OpenApplication2(&self, bstrapplicationname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzApplication2> {
        self.not_implemented()
    }
    fn CreateApplication2(&self, bstrapplicationname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzApplication2> {
        self.not_implemented()
    }
}

impl IAzAuthorizationStore3_Impl for AuthorizationContractMock_Impl {
    fn IsUpdateNeeded(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn BizruleGroupSupported(&self) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn UpgradeStoresFunctionalLevel(&self, lfunctionallevel: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsFunctionalLevelUpgradeSupported(&self, lfunctionallevel: i32) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetSchemaVersion(&self, plmajorversion: *mut i32, plminorversion: *mut i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAzBizRuleContext_Impl for AuthorizationContractMock_Impl {
    fn SetBusinessRuleResult(&self, bresult: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetBusinessRuleString(&self, bstrbusinessrulestring: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BusinessRuleString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetParameter(&self, bstrparametername: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IAzBizRuleInterfaces_Impl for AuthorizationContractMock_Impl {
    fn AddInterface(&self, bstrinterfacename: &windows_core::BSTR, linterfaceflag: i32, varinterface: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddInterfaces(&self, varinterfacenames: &windows::Win32::System::Variant::VARIANT, varinterfaceflags: &windows::Win32::System::Variant::VARIANT, varinterfaces: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetInterfaceValue(&self, bstrinterfacename: &windows_core::BSTR, linterfaceflag: *mut i32, varinterface: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Remove(&self, bstrinterfacename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAzBizRuleParameters_Impl for AuthorizationContractMock_Impl {
    fn AddParameter(&self, bstrparametername: &windows_core::BSTR, varparametervalue: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddParameters(&self, varparameternames: &windows::Win32::System::Variant::VARIANT, varparametervalues: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetParameterValue(&self, bstrparametername: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Remove(&self, varparametername: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RemoveAll(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
}

impl IAzClientContext_Impl for AuthorizationContractMock_Impl {
    fn AccessCheck(&self, bstrobjectname: &windows_core::BSTR, varscopenames: &windows::Win32::System::Variant::VARIANT, varoperations: &windows::Win32::System::Variant::VARIANT, varparameternames: &windows::Win32::System::Variant::VARIANT, varparametervalues: &windows::Win32::System::Variant::VARIANT, varinterfacenames: &windows::Win32::System::Variant::VARIANT, varinterfaceflags: &windows::Win32::System::Variant::VARIANT, varinterfaces: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetBusinessRuleString(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserDn(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserSamCompat(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserDisplay(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserGuid(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserCanonical(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserUpn(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn UserDnsSamCompat(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn GetProperty(&self, lpropid: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn GetRoles(&self, bstrscopename: &windows_core::BSTR) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn RoleForAccessCheck(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetRoleForAccessCheck(&self, bstrprop: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAzClientContext2_Impl for AuthorizationContractMock_Impl {
    fn GetAssignedScopesPage(&self, loptions: i32, pagesize: i32, pvarcursor: *mut windows::Win32::System::Variant::VARIANT, pvarscopenames: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddRoles(&self, varroles: &windows::Win32::System::Variant::VARIANT, bstrscopename: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddApplicationGroups(&self, varapplicationgroups: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddStringSids(&self, varstringsids: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLDAPQueryDN(&self, bstrldapquerydn: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn LDAPQueryDN(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IAzClientContext3_Impl for AuthorizationContractMock_Impl {
    fn AccessCheck2(&self, bstrobjectname: &windows_core::BSTR, bstrscopename: &windows_core::BSTR, loperation: i32) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn IsInRoleAssignment(&self, bstrscopename: &windows_core::BSTR, bstrrolename: &windows_core::BSTR) -> windows_core::Result<windows::Win32::Foundation::VARIANT_BOOL> {
        self.not_implemented()
    }
    fn GetOperations(&self, bstrscopename: &windows_core::BSTR) -> windows_core::Result<IAzOperations> {
        self.not_implemented()
    }
    fn GetTasks(&self, bstrscopename: &windows_core::BSTR) -> windows_core::Result<IAzTasks> {
        self.not_implemented()
    }
    fn BizRuleParameters(&self) -> windows_core::Result<IAzBizRuleParameters> {
        self.not_implemented()
    }
    fn BizRuleInterfaces(&self) -> windows_core::Result<IAzBizRuleInterfaces> {
        self.not_implemented()
    }
    fn GetGroups(&self, bstrscopename: &windows_core::BSTR, uloptions: &AZ_PROP_CONSTANTS) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Sids(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IAzNameResolver_Impl for AuthorizationContractMock_Impl {
    fn NameFromSid(&self, bstrsid: &windows_core::BSTR, psidtype: *mut i32, pbstrname: *mut windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn NamesFromSids(&self, vsids: &windows::Win32::System::Variant::VARIANT, pvsidtypes: *mut windows::Win32::System::Variant::VARIANT, pvnames: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAzObjectPicker_Impl for AuthorizationContractMock_Impl {
    fn GetPrincipals(&self, hparentwnd: windows::Win32::Foundation::HWND, bstrtitle: &windows_core::BSTR, pvsidtypes: *mut windows::Win32::System::Variant::VARIANT, pvnames: *mut windows::Win32::System::Variant::VARIANT, pvsids: *mut windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
}

impl IAzOperation_Impl for AuthorizationContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetApplicationData(&self, bstrapplicationdata: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OperationID(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn SetOperationID(&self, lprop: i32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Writable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetProperty(&self, lpropid: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProperty(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Submit(&self, lflags: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAzOperation2_Impl for AuthorizationContractMock_Impl {
    fn RoleAssignments(&self, bstrscopename: &windows_core::BSTR, brecursive: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<IAzRoleAssignments> {
        self.not_implemented()
    }
}

impl IAzOperations_Impl for AuthorizationContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IAzPrincipalLocator_Impl for AuthorizationContractMock_Impl {
    fn NameResolver(&self) -> windows_core::Result<IAzNameResolver> {
        self.not_implemented()
    }
    fn ObjectPicker(&self) -> windows_core::Result<IAzObjectPicker> {
        self.not_implemented()
    }
}

impl IAzRole_Impl for AuthorizationContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetApplicationData(&self, bstrapplicationdata: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddAppMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteAppMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTask(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteTask(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddOperation(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteOperation(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteMember(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Writable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetProperty(&self, lpropid: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProperty(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AppMembers(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Members(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Operations(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Tasks(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddPropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Submit(&self, lflags: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddMemberName(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteMemberName(&self, bstrprop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn MembersName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
}

impl IAzRoleAssignment_Impl for AuthorizationContractMock_Impl {
    fn AddRoleDefinition(&self, bstrroledefinition: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteRoleDefinition(&self, bstrroledefinition: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RoleDefinitions(&self) -> windows_core::Result<IAzRoleDefinitions> {
        self.not_implemented()
    }
    fn Scope(&self) -> windows_core::Result<IAzScope> {
        self.not_implemented()
    }
}

impl IAzRoleAssignments_Impl for AuthorizationContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IAzRoleDefinition_Impl for AuthorizationContractMock_Impl {
    fn RoleAssignments(&self, bstrscopename: &windows_core::BSTR, brecursive: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<IAzRoleAssignments> {
        self.not_implemented()
    }
    fn AddRoleDefinition(&self, bstrroledefinition: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteRoleDefinition(&self, bstrroledefinition: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RoleDefinitions(&self) -> windows_core::Result<IAzRoleDefinitions> {
        self.not_implemented()
    }
}

impl IAzTask_Impl for AuthorizationContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetApplicationData(&self, bstrapplicationdata: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BizRule(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBizRule(&self, bstrprop: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BizRuleLanguage(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBizRuleLanguage(&self, bstrprop: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn BizRuleImportedPath(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetBizRuleImportedPath(&self, bstrprop: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsRoleDefinition(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn SetIsRoleDefinition(&self, fprop: windows_core::BOOL) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Operations(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Tasks(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddOperation(&self, bstrop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteOperation(&self, bstrop: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTask(&self, bstrtask: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeleteTask(&self, bstrtask: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Writable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetProperty(&self, lpropid: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProperty(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Submit(&self, lflags: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAzRoleDefinitions_Impl for AuthorizationContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IAzRoles_Impl for AuthorizationContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IAzScope_Impl for AuthorizationContractMock_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetName(&self, bstrname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Description(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetDescription(&self, bstrdescription: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationData(&self) -> windows_core::Result<windows_core::BSTR> {
        self.not_implemented()
    }
    fn SetApplicationData(&self, bstrapplicationdata: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Writable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn GetProperty(&self, lpropid: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn SetProperty(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePropertyItem(&self, lpropid: i32, varprop: &windows::Win32::System::Variant::VARIANT, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn PolicyAdministrators(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PolicyReaders(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddPolicyAdministrator(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyAdministrator(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPolicyReader(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyReader(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ApplicationGroups(&self) -> windows_core::Result<IAzApplicationGroups> {
        self.not_implemented()
    }
    fn OpenApplicationGroup(&self, bstrgroupname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzApplicationGroup> {
        self.not_implemented()
    }
    fn CreateApplicationGroup(&self, bstrgroupname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzApplicationGroup> {
        self.not_implemented()
    }
    fn DeleteApplicationGroup(&self, bstrgroupname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Roles(&self) -> windows_core::Result<IAzRoles> {
        self.not_implemented()
    }
    fn OpenRole(&self, bstrrolename: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzRole> {
        self.not_implemented()
    }
    fn CreateRole(&self, bstrrolename: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzRole> {
        self.not_implemented()
    }
    fn DeleteRole(&self, bstrrolename: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Tasks(&self) -> windows_core::Result<IAzTasks> {
        self.not_implemented()
    }
    fn OpenTask(&self, bstrtaskname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzTask> {
        self.not_implemented()
    }
    fn CreateTask(&self, bstrtaskname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<IAzTask> {
        self.not_implemented()
    }
    fn DeleteTask(&self, bstrtaskname: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Submit(&self, lflags: i32, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CanBeDelegated(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn BizrulesWritable(&self) -> windows_core::Result<windows_core::BOOL> {
        self.not_implemented()
    }
    fn PolicyAdministratorsName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn PolicyReadersName(&self) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn AddPolicyAdministratorName(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyAdministratorName(&self, bstradmin: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddPolicyReaderName(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn DeletePolicyReaderName(&self, bstrreader: &windows_core::BSTR, varreserved: &windows::Win32::System::Variant::VARIANT) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAzScope2_Impl for AuthorizationContractMock_Impl {
    fn RoleDefinitions(&self) -> windows_core::Result<IAzRoleDefinitions> {
        self.not_implemented()
    }
    fn CreateRoleDefinition(&self, bstrroledefinitionname: &windows_core::BSTR) -> windows_core::Result<IAzRoleDefinition> {
        self.not_implemented()
    }
    fn OpenRoleDefinition(&self, bstrroledefinitionname: &windows_core::BSTR) -> windows_core::Result<IAzRoleDefinition> {
        self.not_implemented()
    }
    fn DeleteRoleDefinition(&self, bstrroledefinitionname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RoleAssignments(&self) -> windows_core::Result<IAzRoleAssignments> {
        self.not_implemented()
    }
    fn CreateRoleAssignment(&self, bstrroleassignmentname: &windows_core::BSTR) -> windows_core::Result<IAzRoleAssignment> {
        self.not_implemented()
    }
    fn OpenRoleAssignment(&self, bstrroleassignmentname: &windows_core::BSTR) -> windows_core::Result<IAzRoleAssignment> {
        self.not_implemented()
    }
    fn DeleteRoleAssignment(&self, bstrroleassignmentname: &windows_core::BSTR) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IAzScopes_Impl for AuthorizationContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

impl IAzTask2_Impl for AuthorizationContractMock_Impl {
    fn RoleAssignments(&self, bstrscopename: &windows_core::BSTR, brecursive: windows::Win32::Foundation::VARIANT_BOOL) -> windows_core::Result<IAzRoleAssignments> {
        self.not_implemented()
    }
}

impl IAzTasks_Impl for AuthorizationContractMock_Impl {
    fn get_Item(&self, index: i32) -> windows_core::Result<windows::Win32::System::Variant::VARIANT> {
        self.not_implemented()
    }
    fn Count(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn _NewEnum(&self) -> windows_core::Result<windows_core::IUnknown> {
        self.not_implemented()
    }
}

#[test]
fn authorization_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(AuthorizationContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IAzApplication>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AuthzInterfaceClsid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAuthzInterfaceClsid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Version)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetVersion)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GenerateAudits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGenerateAudits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyStoreSacl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplyStoreSacl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Writable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PolicyAdministrators)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyReaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPolicyAdministrator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyAdministrator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPolicyReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Scopes)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenScope)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateScope)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteScope)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Operations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenOperation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateOperation)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteOperation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Tasks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenTask)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTask)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteTask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ApplicationGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenApplicationGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateApplicationGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteApplicationGroup)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Roles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenRole)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateRole)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteRole)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeClientContextFromToken)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Submit)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeClientContextFromName)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DelegatedPolicyUsers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDelegatedPolicyUser)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteDelegatedPolicyUser)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeClientContextFromStringSid)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PolicyAdministratorsName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyReadersName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPolicyAdministratorName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyAdministratorName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPolicyReaderName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyReaderName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DelegatedPolicyUsersName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDelegatedPolicyUserName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteDelegatedPolicyUserName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IDispatch>();
            let _ = (interface.vtable().GetTypeInfoCount)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetTypeInfo)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetIDsOfNames)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Invoke)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzApplication2>();
            let _ = (interface.vtable().InitializeClientContextFromToken2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().InitializeClientContext2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzApplication3>();
            let _ = (interface.vtable().ScopeExists)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenScope2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateScope2)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteScope2)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RoleDefinitions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRoleDefinition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenRoleDefinition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteRoleDefinition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RoleAssignments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRoleAssignment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenRoleAssignment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteRoleAssignment)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BizRulesEnabled)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBizRulesEnabled)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzApplicationGroup>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Type)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetType)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LdapQuery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLdapQuery)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppMembers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AppNonMembers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Members)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NonMembers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAppMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteAppMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddAppNonMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteAppNonMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddNonMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteNonMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Writable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Submit)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddMemberName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteMemberName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddNonMemberName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteNonMemberName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MembersName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().NonMembersName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzApplicationGroup2>();
            let _ = (interface.vtable().BizRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBizRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BizRuleLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBizRuleLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BizRuleImportedPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBizRuleImportedPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RoleAssignments)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzApplicationGroups>();
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzApplications>();
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzAuthorizationStore>();
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DomainTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDomainTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ScriptEngineTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetScriptEngineTimeout)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().MaxScriptEngines)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetMaxScriptEngines)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GenerateAudits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetGenerateAudits)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Writable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PolicyAdministrators)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyReaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPolicyAdministrator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyAdministrator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPolicyReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Initialize)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().UpdateCache)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Delete)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Applications)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenApplication)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateApplication)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteApplication)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ApplicationGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateApplicationGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenApplicationGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteApplicationGroup)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Submit)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DelegatedPolicyUsers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDelegatedPolicyUser)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteDelegatedPolicyUser)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().TargetMachine)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplyStoreSacl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplyStoreSacl)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyAdministratorsName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyReadersName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPolicyAdministratorName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyAdministratorName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPolicyReaderName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyReaderName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DelegatedPolicyUsersName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddDelegatedPolicyUserName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteDelegatedPolicyUserName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CloseApplication)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzAuthorizationStore2>();
            let _ = (interface.vtable().OpenApplication2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateApplication2)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzAuthorizationStore3>();
            let _ = (interface.vtable().IsUpdateNeeded)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BizruleGroupSupported)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UpgradeStoresFunctionalLevel)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsFunctionalLevelUpgradeSupported)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetSchemaVersion)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzBizRuleContext>();
            let _ = (interface.vtable().SetBusinessRuleResult)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBusinessRuleString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BusinessRuleString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetParameter)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzBizRuleInterfaces>();
            let _ = (interface.vtable().AddInterface)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddInterfaces)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetInterfaceValue)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAll)(interface.as_raw());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzBizRuleParameters>();
            let _ = (interface.vtable().AddParameter)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddParameters)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetParameterValue)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Remove)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RemoveAll)(interface.as_raw());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzClientContext>();
            let _ = (interface.vtable().AccessCheck)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetBusinessRuleString)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserDn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserSamCompat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserDisplay)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserGuid)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserCanonical)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserUpn)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().UserDnsSamCompat)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetRoles)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().RoleForAccessCheck)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRoleForAccessCheck)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzClientContext2>();
            let _ = (interface.vtable().GetAssignedScopesPage)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddRoles)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddApplicationGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddStringSids)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLDAPQueryDN)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().LDAPQueryDN)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzClientContext3>();
            let _ = (interface.vtable().AccessCheck2)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().IsInRoleAssignment)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().GetOperations)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().GetTasks)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().BizRuleParameters)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BizRuleInterfaces)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetGroups)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Sids)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzNameResolver>();
            let _ = (interface.vtable().NameFromSid)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().NamesFromSids)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzObjectPicker>();
            let _ = (interface.vtable().GetPrincipals)(interface.as_raw(), Default::default(), Default::default(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzOperation>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OperationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetOperationID)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Writable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Submit)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzOperation2>();
            let _ = (interface.vtable().RoleAssignments)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzOperations>();
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzPrincipalLocator>();
            let _ = (interface.vtable().NameResolver)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ObjectPicker)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzRole>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddAppMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteAppMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddTask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteTask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddOperation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteOperation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteMember)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Writable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AppMembers)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Members)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Operations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Tasks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Submit)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddMemberName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteMemberName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().MembersName)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzRoleAssignment>();
            let _ = (interface.vtable().AddRoleDefinition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteRoleDefinition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RoleDefinitions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Scope)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzRoleAssignments>();
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzRoleDefinition>();
            let _ = (interface.vtable().RoleAssignments)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddRoleDefinition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().DeleteRoleDefinition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RoleDefinitions)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzTask>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BizRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBizRule)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BizRuleLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBizRuleLanguage)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BizRuleImportedPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetBizRuleImportedPath)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsRoleDefinition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetIsRoleDefinition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Operations)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Tasks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddOperation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteOperation)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddTask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteTask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Writable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().Submit)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzRoleDefinitions>();
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzRoles>();
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzScope>();
            let _ = (interface.vtable().Name)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Description)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetDescription)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().ApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetApplicationData)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Writable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().SetProperty)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePropertyItem)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().PolicyAdministrators)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyReaders)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPolicyAdministrator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyAdministrator)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPolicyReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyReader)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().ApplicationGroups)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenApplicationGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateApplicationGroup)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteApplicationGroup)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Roles)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenRole)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateRole)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteRole)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Tasks)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().OpenTask)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().CreateTask)(interface.as_raw(), Default::default(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteTask)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Submit)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().CanBeDelegated)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().BizrulesWritable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyAdministratorsName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().PolicyReadersName)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AddPolicyAdministratorName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyAdministratorName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().AddPolicyReaderName)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeletePolicyReaderName)(interface.as_raw(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzScope2>();
            let _ = (interface.vtable().RoleDefinitions)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRoleDefinition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenRoleDefinition)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteRoleDefinition)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().RoleAssignments)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().CreateRoleAssignment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().OpenRoleAssignment)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().DeleteRoleAssignment)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzScopes>();
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzTask2>();
            let _ = (interface.vtable().RoleAssignments)(interface.as_raw(), Default::default(), Default::default(), Default::default());
        }
        {
            let interface = object.as_interface::<IAzTasks>();
            let _ = (interface.vtable().get_Item)(interface.as_raw(), Default::default(), Default::default());
            let _ = (interface.vtable().Count)(interface.as_raw(), Default::default());
            let _ = (interface.vtable()._NewEnum)(interface.as_raw(), Default::default());
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        372,
        "every cataloged Windows.Win32.Security.Authorization COM method and required base vtable slot was dispatched"
    );
}
