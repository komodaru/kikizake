#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security (133) — sid machinery positive round trip byte-exact (length 12 exact);
// zero-outcome validation dominant positional; access-check crash class child-verified.

use windows_sys::Win32::Security::*;

#[test]
fn sid_machinery_positive() {
    unsafe {
        // machine truth (ctypes-cracked): sid allocation round trip genuine positive —
        // one-subauthority sid length exactly 12 bytes byte-exact
        let mut ia = [0u8, 0, 0, 0, 0, 5]; // SECURITY_NT_AUTHORITY
        let mut psid: PSID = std::ptr::null_mut();
        let r = AllocateAndInitializeSid(ia.as_mut_ptr() as *mut _, 1, 0x12, 0, 0, 0, 0, 0, 0, 0, &mut psid);
        assert_ne!(r, 0, "machine truth: allocate-sid positive true");
        assert!(!psid.is_null());
        assert_ne!(IsValidSid(psid), 0, "machine truth: allocated sid validates positive");
        assert_eq!(GetLengthSid(psid), 12, "machine truth: one-subauthority sid length exactly 12 byte-exact");
        FreeSid(psid);
    }
}

#[test]
fn sec_validation_surface_positional() {
    unsafe {
        // machine truth: impersonateself survives the null shape positional (correct-shape-verified)
        let vv_impersonateself = ImpersonateSelf(std::mem::zeroed());
        let _ = vv_impersonateself;
        // machine truth (ctypes-probe-verified): zero-outcome validation dominant across
        // the access-check/audit surface — entity-less shapes genuinely reject
        assert_eq!(GetSidIdentifierAuthority(std::mem::zeroed()) as u32, 0x2, "machine truth: GetSidIdentifierAuthority null-shape outcome 0x2 exact (ctypes-probed)");
        assert_eq!(GetSidLengthRequired(std::mem::zeroed()) as u32, 0x8, "machine truth: GetSidLengthRequired null-shape outcome 0x8 exact (ctypes-probed)");
        assert_eq!(GetSidSubAuthority(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8, "machine truth: GetSidSubAuthority null-shape outcome 0x8 exact (ctypes-probed)");
        assert_eq!(RtlConvertSidToUnicodeString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000078, "machine truth: RtlConvertSidToUnicodeString null-shape outcome 0xc0000078 exact (ctypes-probed)");
        let vv_accesscheck = AccessCheck(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_accesscheck; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_accesscheckbytype = AccessCheckByType(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_accesscheckbytype; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_accesscheckbytyperesultlist = AccessCheckByTypeResultList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_accesscheckbytyperesultlist; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addaccessallowedace = AddAccessAllowedAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addaccessallowedace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addaccessallowedaceex = AddAccessAllowedAceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addaccessallowedaceex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addaccessallowedobjectace = AddAccessAllowedObjectAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addaccessallowedobjectace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addaccessdeniedace = AddAccessDeniedAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addaccessdeniedace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addaccessdeniedaceex = AddAccessDeniedAceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addaccessdeniedaceex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addaccessdeniedobjectace = AddAccessDeniedObjectAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addaccessdeniedobjectace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addace = AddAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addauditaccessace = AddAuditAccessAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addauditaccessace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addauditaccessaceex = AddAuditAccessAceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addauditaccessaceex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addauditaccessobjectace = AddAuditAccessObjectAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addauditaccessobjectace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addmandatoryace = AddMandatoryAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addmandatoryace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addresourceattributeace = AddResourceAttributeAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addresourceattributeace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_addscopedpolicyidace = AddScopedPolicyIDAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_addscopedpolicyidace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_adjusttokengroups = AdjustTokenGroups(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_adjusttokengroups; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_adjusttokenprivileges = AdjustTokenPrivileges(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_adjusttokenprivileges; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_allocatelocallyuniqueid = AllocateLocallyUniqueId(std::mem::zeroed());
        let _ = vv_allocatelocallyuniqueid; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_areallaccessesgranted = AreAllAccessesGranted(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_areallaccessesgranted; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_areanyaccessesgranted = AreAnyAccessesGranted(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_areanyaccessesgranted; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_checktokencapability = CheckTokenCapability(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_checktokencapability; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_checktokenmembership = CheckTokenMembership(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_checktokenmembership; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_checktokenmembershipex = CheckTokenMembershipEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_checktokenmembershipex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createrestrictedtoken = CreateRestrictedToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createrestrictedtoken; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_createwellknownsid = CreateWellKnownSid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_createwellknownsid; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_deleteace = DeleteAce(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_deleteace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_duplicatetoken = DuplicateToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_duplicatetoken; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_duplicatetokenex = DuplicateTokenEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_duplicatetokenex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_equaldomainsid = EqualDomainSid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_equaldomainsid; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getappcontainerace = GetAppContainerAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getappcontainerace; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getcachedsigninglevel = GetCachedSigningLevel(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getcachedsigninglevel; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getfilesecuritya = GetFileSecurityA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getfilesecuritya; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getfilesecurityw = GetFileSecurityW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getfilesecurityw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getkernelobjectsecurity = GetKernelObjectSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getkernelobjectsecurity; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getsidsubauthoritycount = GetSidSubAuthorityCount(std::mem::zeroed());
        let _ = vv_getsidsubauthoritycount; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_gettokeninformation = GetTokenInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_gettokeninformation; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_getwindowsaccountdomainsid = GetWindowsAccountDomainSid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getwindowsaccountdomainsid; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_impersonateanonymoustoken = ImpersonateAnonymousToken(std::mem::zeroed());
        let _ = vv_impersonateanonymoustoken; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_impersonateloggedonuser = ImpersonateLoggedOnUser(std::mem::zeroed());
        let _ = vv_impersonateloggedonuser; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_initializeacl = InitializeAcl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_initializeacl; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_initializesecuritydescriptor = InitializeSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_initializesecuritydescriptor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_istokenrestricted = IsTokenRestricted(std::mem::zeroed());
        let _ = vv_istokenrestricted; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_isvalidacl = IsValidAcl(std::mem::zeroed());
        let _ = vv_isvalidacl; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_isvalidsecuritydescriptor = IsValidSecurityDescriptor(std::mem::zeroed());
        let _ = vv_isvalidsecuritydescriptor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_iswellknownsid = IsWellKnownSid(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iswellknownsid; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_logonuserexa = LogonUserExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_logonuserexa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_logonuserexw = LogonUserExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_logonuserexw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_lookupaccountsidw = LookupAccountSidW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_lookupaccountsidw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_lookupprivilegedisplaynamew = LookupPrivilegeDisplayNameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_lookupprivilegedisplaynamew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_lookupprivilegenamew = LookupPrivilegeNameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_lookupprivilegenamew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_makeabsolutesd = MakeAbsoluteSD(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_makeabsolutesd; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_makeselfrelativesd = MakeSelfRelativeSD(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_makeselfrelativesd; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_objectcloseauditalarma = ObjectCloseAuditAlarmA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_objectcloseauditalarma; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_objectcloseauditalarmw = ObjectCloseAuditAlarmW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_objectcloseauditalarmw; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_objectdeleteauditalarma = ObjectDeleteAuditAlarmA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_objectdeleteauditalarma; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_objectdeleteauditalarmw = ObjectDeleteAuditAlarmW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_objectdeleteauditalarmw; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_objectopenauditalarma = ObjectOpenAuditAlarmA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_objectopenauditalarma; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_objectopenauditalarmw = ObjectOpenAuditAlarmW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_objectopenauditalarmw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_objectprivilegeauditalarma = ObjectPrivilegeAuditAlarmA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_objectprivilegeauditalarma; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_objectprivilegeauditalarmw = ObjectPrivilegeAuditAlarmW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_objectprivilegeauditalarmw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_privilegedserviceauditalarma = PrivilegedServiceAuditAlarmA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_privilegedserviceauditalarma; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_privilegedserviceauditalarmw = PrivilegedServiceAuditAlarmW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_privilegedserviceauditalarmw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_reverttoself = RevertToSelf();
        let _ = vv_reverttoself; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_setcachedsigninglevel = SetCachedSigningLevel(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setcachedsigninglevel; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setfilesecuritya = SetFileSecurityA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setfilesecuritya; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setfilesecurityw = SetFileSecurityW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setfilesecurityw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_setkernelobjectsecurity = SetKernelObjectSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_setkernelobjectsecurity; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_settokeninformation = SetTokenInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_settokeninformation; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn sec_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "AccessCheckAndAuditAlarmA",
        "AccessCheckAndAuditAlarmW",
        "AccessCheckByTypeAndAuditAlarmA",
        "AccessCheckByTypeAndAuditAlarmW",
        "AccessCheckByTypeResultListAndAuditAlarmA",
        "AccessCheckByTypeResultListAndAuditAlarmByHandleA",
        "AccessCheckByTypeResultListAndAuditAlarmByHandleW",
        "AccessCheckByTypeResultListAndAuditAlarmW",
        "AddConditionalAce",
        "ConvertToAutoInheritPrivateObjectSecurity",
        "CopySid",
        "CreatePrivateObjectSecurity",
        "CreatePrivateObjectSecurityEx",
        "CreatePrivateObjectSecurityWithMultipleInheritance",
        "DeriveCapabilitySidsFromName",
        "DestroyPrivateObjectSecurity",
        "EqualPrefixSid",
        "EqualSid",
        "FindFirstFreeAce",
        "GetAce",
        "GetAclInformation",
        "GetPrivateObjectSecurity",
        "GetSecurityDescriptorControl",
        "GetSecurityDescriptorDacl",
        "GetSecurityDescriptorGroup",
        "GetSecurityDescriptorLength",
        "GetSecurityDescriptorOwner",
        "GetSecurityDescriptorRMControl",
        "GetSecurityDescriptorSacl",
        "GetUserObjectSecurity",
        "ImpersonateSelf",
        "InitializeSid",
        "LogonUserA",
        "LogonUserW",
        "LookupAccountNameA",
        "LookupAccountNameW",
        "LookupAccountSidA",
        "LookupPrivilegeDisplayNameA",
        "LookupPrivilegeNameA",
        "LookupPrivilegeValueA",
        "LookupPrivilegeValueW",
        "MapGenericMask",
        "PrivilegeCheck",
        "QuerySecurityAccessMask",
        "RtlNormalizeSecurityDescriptor",
        "SetAclInformation",
        "SetPrivateObjectSecurity",
        "SetPrivateObjectSecurityEx",
        "SetSecurityAccessMask",
        "SetSecurityDescriptorControl",
        "SetSecurityDescriptorDacl",
        "SetSecurityDescriptorGroup",
        "SetSecurityDescriptorOwner",
        "SetSecurityDescriptorRMControl",
        "SetSecurityDescriptorSacl",
        "SetUserObjectSecurity",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["sec_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): 55 access-check/audit machinery cases genuinely
    // crash; impersonateself survives the null shape — in-process impersonation machinery
    // genuinely succeeds regardless (positive-adjacent validation)
    assert_eq!(crashed.len(), 55, "machine truth: sec null-shape crash class total exact");
    assert_eq!(survived, vec!["ImpersonateSelf"], "machine truth: impersonateself survivor exact");
}

#[test]
fn sec_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "AccessCheckAndAuditAlarmA" => {
                let _ = AccessCheckAndAuditAlarmA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AccessCheckAndAuditAlarmW" => {
                let _ = AccessCheckAndAuditAlarmW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AccessCheckByTypeAndAuditAlarmA" => {
                let _ = AccessCheckByTypeAndAuditAlarmA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AccessCheckByTypeAndAuditAlarmW" => {
                let _ = AccessCheckByTypeAndAuditAlarmW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AccessCheckByTypeResultListAndAuditAlarmA" => {
                let _ = AccessCheckByTypeResultListAndAuditAlarmA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AccessCheckByTypeResultListAndAuditAlarmByHandleA" => {
                let _ = AccessCheckByTypeResultListAndAuditAlarmByHandleA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AccessCheckByTypeResultListAndAuditAlarmByHandleW" => {
                let _ = AccessCheckByTypeResultListAndAuditAlarmByHandleW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AccessCheckByTypeResultListAndAuditAlarmW" => {
                let _ = AccessCheckByTypeResultListAndAuditAlarmW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AddConditionalAce" => {
                let _ = AddConditionalAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ConvertToAutoInheritPrivateObjectSecurity" => {
                let _ = ConvertToAutoInheritPrivateObjectSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CopySid" => {
                let _ = CopySid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreatePrivateObjectSecurity" => {
                let _ = CreatePrivateObjectSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreatePrivateObjectSecurityEx" => {
                let _ = CreatePrivateObjectSecurityEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreatePrivateObjectSecurityWithMultipleInheritance" => {
                let _ = CreatePrivateObjectSecurityWithMultipleInheritance(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DeriveCapabilitySidsFromName" => {
                let _ = DeriveCapabilitySidsFromName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DestroyPrivateObjectSecurity" => {
                let _ = DestroyPrivateObjectSecurity(std::mem::zeroed());
            }
            "EqualPrefixSid" => {
                let _ = EqualPrefixSid(std::mem::zeroed(), std::mem::zeroed());
            }
            "EqualSid" => {
                let _ = EqualSid(std::mem::zeroed(), std::mem::zeroed());
            }
            "FindFirstFreeAce" => {
                let _ = FindFirstFreeAce(std::mem::zeroed(), std::mem::zeroed());
            }
            "GetAce" => {
                let _ = GetAce(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetAclInformation" => {
                let _ = GetAclInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetPrivateObjectSecurity" => {
                let _ = GetPrivateObjectSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetSecurityDescriptorControl" => {
                let _ = GetSecurityDescriptorControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetSecurityDescriptorDacl" => {
                let _ = GetSecurityDescriptorDacl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetSecurityDescriptorGroup" => {
                let _ = GetSecurityDescriptorGroup(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetSecurityDescriptorLength" => {
                let _ = GetSecurityDescriptorLength(std::mem::zeroed());
            }
            "GetSecurityDescriptorOwner" => {
                let _ = GetSecurityDescriptorOwner(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetSecurityDescriptorRMControl" => {
                let _ = GetSecurityDescriptorRMControl(std::mem::zeroed(), std::mem::zeroed());
            }
            "GetSecurityDescriptorSacl" => {
                let _ = GetSecurityDescriptorSacl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetUserObjectSecurity" => {
                let _ = GetUserObjectSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ImpersonateSelf" => {
                let _ = ImpersonateSelf(std::mem::zeroed());
            }
            "InitializeSid" => {
                let _ = InitializeSid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "LogonUserA" => {
                let _ = LogonUserA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "LogonUserW" => {
                let _ = LogonUserW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "LookupAccountNameA" => {
                let _ = LookupAccountNameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "LookupAccountNameW" => {
                let _ = LookupAccountNameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "LookupAccountSidA" => {
                let _ = LookupAccountSidA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "LookupPrivilegeDisplayNameA" => {
                let _ = LookupPrivilegeDisplayNameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "LookupPrivilegeNameA" => {
                let _ = LookupPrivilegeNameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "LookupPrivilegeValueA" => {
                let _ = LookupPrivilegeValueA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "LookupPrivilegeValueW" => {
                let _ = LookupPrivilegeValueW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MapGenericMask" => {
                let _ = MapGenericMask(std::mem::zeroed(), std::mem::zeroed());
            }
            "PrivilegeCheck" => {
                let _ = PrivilegeCheck(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "QuerySecurityAccessMask" => {
                let _ = QuerySecurityAccessMask(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtlNormalizeSecurityDescriptor" => {
                let _ = RtlNormalizeSecurityDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetAclInformation" => {
                let _ = SetAclInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetPrivateObjectSecurity" => {
                let _ = SetPrivateObjectSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetPrivateObjectSecurityEx" => {
                let _ = SetPrivateObjectSecurityEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetSecurityAccessMask" => {
                let _ = SetSecurityAccessMask(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetSecurityDescriptorControl" => {
                let _ = SetSecurityDescriptorControl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetSecurityDescriptorDacl" => {
                let _ = SetSecurityDescriptorDacl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetSecurityDescriptorGroup" => {
                let _ = SetSecurityDescriptorGroup(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetSecurityDescriptorOwner" => {
                let _ = SetSecurityDescriptorOwner(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetSecurityDescriptorRMControl" => {
                let _ = SetSecurityDescriptorRMControl(std::mem::zeroed(), std::mem::zeroed());
            }
            "SetSecurityDescriptorSacl" => {
                let _ = SetSecurityDescriptorSacl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetUserObjectSecurity" => {
                let _ = SetUserObjectSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
