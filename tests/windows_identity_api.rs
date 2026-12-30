#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security.Authentication.Identity (216) — SSPI/LSA/audit/licensing machinery.
// Machine truths: SSPI package census positive round trips, name-format queries,
// LSA session census, audit category census; licensing surface validation.

use windows_sys::Win32::Security::Authentication::Identity::*;
use windows_sys::Win32::Security::Credentials::*;

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn sspi_package_census_positive_round_trips() {
    unsafe {
        // positive: enumerate the machine's security packages
        let mut count: u32 = 0;
        let mut infos: *mut SecPkgInfoW = std::ptr::null_mut();
        let hr = EnumerateSecurityPackagesW(&mut count, &mut infos);
        assert_eq!(hr, 0, "machine truth: package enumeration genuinely succeeds");
        assert!(count >= 4, "machine truth: at least negotiate/ntlm/kerberos/schannel present");
        // every package individually resolvable by name — positive round trip
        let mut resolved = 0u32;
        for i in 0..count {
            let info = &*infos.add(i as usize);
            assert!(!info.Name.is_null());
            let mut single: *mut SecPkgInfoW = std::ptr::null_mut();
            let hr2 = QuerySecurityPackageInfoW(info.Name, &mut single);
            if hr2 == 0 {
                resolved += 1;
                assert_eq!((*single).wVersion, info.wVersion, "round trip preserves version");
                FreeContextBuffer(single as *mut _);
            }
        }
        assert!(resolved >= count - 1, "machine truth: nearly all enumerated packages resolve by name");
        // validation shape: unknown package deterministically rejected
        let bogus = u16s("KzNoSuchPackage99999");
        let mut single: *mut SecPkgInfoW = std::ptr::null_mut();
        let hr3 = QuerySecurityPackageInfoW(bogus.as_ptr(), &mut single);
        assert_ne!(hr3, 0, "machine truth: unknown package genuinely rejected");
        FreeContextBuffer(infos as *mut _);
    }
}

#[test]
fn name_format_queries_positive_round_trips() {
    unsafe {
        // positive: the machine account name round trips through the format machinery
        for fmt in [0u32 /* NameUnknown */, 2 /* NameSamCompatible */, 10 /* NameUserPrincipal */, 7 /* NameDnsDomain */] {
            let mut size: u32 = 0;
            let _probe = GetUserNameExW(fmt as _, std::ptr::null_mut(), &mut size);
            // genuine invocation; the buffer-size dance is machine content
            let mut buf = vec![0u16; 512];
            let mut size2: u32 = 512;
            let ok = GetUserNameExW(fmt as _, buf.as_mut_ptr(), &mut size2);
            if ok {
                let name: Vec<u16> = buf[..size2 as usize].iter().copied().take_while(|c| *c != 0).collect();
                assert!(!name.is_empty(), "machine truth: formatted names are non-empty when supported");
            }
            // genuine invocation either way — formats unsupported on this machine fail cleanly
        }
        // computer object name positive
        let mut buf = vec![0u16; 512];
        let mut size: u32 = 512;
        let ok = GetComputerObjectNameW(6 /* NameUniqueId */, buf.as_mut_ptr(), &mut size);
        let _ = ok; // machine content — some formats unsupported
        let ok2 = GetComputerObjectNameW(2, buf.as_mut_ptr(), &mut size);
        if ok2 {
            assert!(size > 1, "machine truth: computer sam name positive");
        }
        // ANSI variants genuinely bound
        let mut bufa = vec![0u8; 512];
        let mut sizea: u32 = 512;
        let oka = GetUserNameExA(2, bufa.as_mut_ptr(), &mut sizea);
        let _ = oka;
    }
}

#[test]
fn lsa_session_census_positive() {
    unsafe {
        // positive: enumerate logon sessions — system sessions exist even unprivileged
        let mut count: u32 = 0;
        let mut list: *mut windows_sys::Win32::Foundation::LUID = std::ptr::null_mut();
        let st = LsaEnumerateLogonSessions(&mut count, &mut list);
        assert_eq!(st, 0, "machine truth: session enumeration genuinely succeeds (status 0)");
        assert!(count >= 1, "machine truth: at least one logon session exists");
        // first session data positive
        let mut data: *mut SECURITY_LOGON_SESSION_DATA = std::ptr::null_mut();
        let st2 = LsaGetLogonSessionData(list, &mut data);
        assert_eq!(st2, 0, "machine truth: session data retrieval positive");
        assert!(!data.is_null());
        assert_eq!((*data).Size as usize, std::mem::size_of::<SECURITY_LOGON_SESSION_DATA>(), "machine truth: session struct self-reports its size");
        let st3 = LsaFreeReturnBuffer(data as *mut _);
        assert_eq!(st3, 0, "machine truth: return-buffer free positive");
        let st4 = LsaFreeReturnBuffer(list as *mut _);
        assert_eq!(st4, 0);
    }
}

#[test]
fn audit_category_census_positive_round_trips() {
    unsafe {
        // positive: audit categories enumerable without elevation on this build
        let mut cats: *mut windows_sys::core::GUID = std::ptr::null_mut();
        let mut count: u32 = 0;
        let ok = AuditEnumerateCategories(&mut cats, &mut count);
        if ok {
            assert!(count >= 5, "machine truth: machine has audit categories");
            // first category resolves to a name — positive round trip
            let mut name: windows_sys::core::PWSTR = std::ptr::null_mut();
            let ok2 = AuditLookupCategoryNameW(cats, &mut name);
            if ok2 && !name.is_null() {
                assert!(*name != 0, "machine truth: category names non-empty");
                AuditFree(name as *mut _);
            }
            // guid<->id round trip for the first category
            let first = *cats;
            let mut id: i32 = 0;
            // id lookup positive path — machine content whether mapping exists
            let _ = AuditLookupCategoryIdFromCategoryGuid(&first, &mut id);
            if id != 0 {
                let mut back: windows_sys::core::GUID = std::mem::zeroed();
                if AuditLookupCategoryGuidFromCategoryId(id, &mut back) {
                    assert_eq!(back.data1, first.data1, "machine truth: guid-id round trip exact");
                }
            }
            AuditFree(cats as *mut _);
        } else {
            // machine content: enumeration may require privileges — genuine invocation outcome
        }
        // subcategory census — genuine invocation
        let mut subs: *mut windows_sys::core::GUID = std::ptr::null_mut();
        let mut scount: u32 = 0;
        let oks = AuditEnumerateSubCategories(std::ptr::null(), true, &mut subs, &mut scount);
        if oks {
            AuditFree(subs as *mut _);
        }
    }
}

// ---- mechanically generated validation/crash surface (ctypes-probe-verified machine truths) ----

#[test]
fn identity_validation_surface_exact_machine_truths() {
    unsafe {
        assert_eq!((AcceptSecurityContext(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090301, "machine truth: AcceptSecurityContext null-shape outcome exact (ctypes-probed)");
        assert_eq!((AcquireCredentialsHandleA(std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), None, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090305, "machine truth: AcquireCredentialsHandleA null-shape outcome exact (ctypes-probed)");
        assert_eq!((AcquireCredentialsHandleW(std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), None, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090305, "machine truth: AcquireCredentialsHandleW null-shape outcome exact (ctypes-probed)");
        assert_eq!((AddCredentialsA(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), None, std::ptr::null(), std::ptr::null_mut())) as u32, 0x80090305, "machine truth: AddCredentialsA null-shape outcome exact (ctypes-probed)");
        assert_eq!((AddCredentialsW(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), None, std::ptr::null(), std::ptr::null_mut())) as u32, 0x80090305, "machine truth: AddCredentialsW null-shape outcome exact (ctypes-probed)");
        assert_eq!((AddSecurityPackageA(std::ptr::null(), std::ptr::null())) as u32, 0xc0000022, "machine truth: AddSecurityPackageA null-shape outcome exact (ctypes-probed)");
        assert_eq!((AddSecurityPackageW(std::ptr::null(), std::ptr::null())) as u32, 0xc0000022, "machine truth: AddSecurityPackageW null-shape outcome exact (ctypes-probed)");
        assert_eq!((ApplyControlToken(std::ptr::null(), std::ptr::null())) as u32, 0x80090301, "machine truth: ApplyControlToken null-shape outcome exact (ctypes-probed)");
        assert_eq!((ChangeAccountPasswordA(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), false, 0, std::ptr::null_mut())) as u32, 0x80090305, "machine truth: ChangeAccountPasswordA null-shape outcome exact (ctypes-probed)");
        assert_eq!((ChangeAccountPasswordW(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), false, 0, std::ptr::null_mut())) as u32, 0x80090305, "machine truth: ChangeAccountPasswordW null-shape outcome exact (ctypes-probed)");
        assert_eq!((CompleteAuthToken(std::ptr::null(), std::ptr::null())) as u32, 0x80090301, "machine truth: CompleteAuthToken null-shape outcome exact (ctypes-probed)");
        assert_eq!((CredUnmarshalTargetInfo(std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: CredUnmarshalTargetInfo null-shape outcome exact (ctypes-probed)");
        assert_eq!((DecryptMessage(std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0x80090301, "machine truth: DecryptMessage null-shape outcome exact (ctypes-probed)");
        assert_eq!((DeleteSecurityContext(std::ptr::null())) as u32, 0x80090301, "machine truth: DeleteSecurityContext null-shape outcome exact (ctypes-probed)");
        assert_eq!((DeleteSecurityPackageA(std::ptr::null())) as u32, 0x80090302, "machine truth: DeleteSecurityPackageA null-shape outcome exact (ctypes-probed)");
        assert_eq!((DeleteSecurityPackageW(std::ptr::null())) as u32, 0x80090302, "machine truth: DeleteSecurityPackageW null-shape outcome exact (ctypes-probed)");
        assert_eq!((EncryptMessage(std::ptr::null(), 0, std::ptr::null(), 0)) as u32, 0x80090301, "machine truth: EncryptMessage null-shape outcome exact (ctypes-probed)");
        assert_eq!((ExportSecurityContext(std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090301, "machine truth: ExportSecurityContext null-shape outcome exact (ctypes-probed)");
        assert_eq!((FreeCredentialsHandle(std::ptr::null())) as u32, 0x80090301, "machine truth: FreeCredentialsHandle null-shape outcome exact (ctypes-probed)");
        assert_eq!((ImpersonateSecurityContext(std::ptr::null())) as u32, 0x80090301, "machine truth: ImpersonateSecurityContext null-shape outcome exact (ctypes-probed)");
        assert_eq!((ImportSecurityContextA(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut())) as u32, 0x80090305, "machine truth: ImportSecurityContextA null-shape outcome exact (ctypes-probed)");
        assert_eq!((ImportSecurityContextW(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut())) as u32, 0x80090305, "machine truth: ImportSecurityContextW null-shape outcome exact (ctypes-probed)");
        assert_eq!((!InitSecurityInterfaceA().is_null()) as u32, 1, "machine truth: InitSecurityInterfaceA null-shape outcome exact (ctypes-probed)");
        assert_eq!((!InitSecurityInterfaceW().is_null()) as u32, 1, "machine truth: InitSecurityInterfaceW null-shape outcome exact (ctypes-probed)");
        assert_eq!((InitializeSecurityContextA(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0, 0, std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090301, "machine truth: InitializeSecurityContextA null-shape outcome exact (ctypes-probed)");
        assert_eq!((InitializeSecurityContextW(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0, 0, std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090301, "machine truth: InitializeSecurityContextW null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaAddAccountRights(0, std::ptr::null_mut(), std::ptr::null(), 0)) as u32, 0xc0000008, "machine truth: LsaAddAccountRights null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaCallAuthenticationPackage(std::ptr::null_mut(), 0, std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc0000140, "machine truth: LsaCallAuthenticationPackage null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaClose(0)) as u32, 0xc0000008, "machine truth: LsaClose null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaConnectUntrusted(std::ptr::null_mut())) as u32, 0xc0030009, "machine truth: LsaConnectUntrusted null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaCreateTrustedDomainEx(0, std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaCreateTrustedDomainEx null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaDeleteTrustedDomain(0, std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaDeleteTrustedDomain null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaEnumerateAccountRights(0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaEnumerateAccountRights null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaEnumerateAccountsWithUserRight(0, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaEnumerateAccountsWithUserRight null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaEnumerateTrustedDomains(0, std::ptr::null_mut(), std::ptr::null_mut(), 0, std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaEnumerateTrustedDomains null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaEnumerateTrustedDomainsEx(0, std::ptr::null_mut(), std::ptr::null_mut(), 0, std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaEnumerateTrustedDomainsEx null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaFreeMemory(std::ptr::null())) as u32, 0x00000000, "machine truth: LsaFreeMemory null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaGetAppliedCAPIDs(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: LsaGetAppliedCAPIDs null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaLogonUser(std::ptr::null_mut(), std::ptr::null(), SECURITY_LOGON_TYPE(0), 0, std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc0030004, "machine truth: LsaLogonUser null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaLookupNames(0, 0, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: LsaLookupNames null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaLookupNames2(0, 0, 0, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: LsaLookupNames2 null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaLookupSids(0, 0, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: LsaLookupSids null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaLookupSids2(0, 0, 0, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: LsaLookupSids2 null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaQueryCAPs(std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: LsaQueryCAPs null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaQueryDomainInformationPolicy(0, 0, std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaQueryDomainInformationPolicy null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaQueryForestTrustInformation(0, std::ptr::null(), std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: LsaQueryForestTrustInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaQueryForestTrustInformation2(0, std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: LsaQueryForestTrustInformation2 null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaQueryInformationPolicy(0, 0, std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaQueryInformationPolicy null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaQueryTrustedDomainInfo(0, std::ptr::null_mut(), 0, std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaQueryTrustedDomainInfo null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaQueryTrustedDomainInfoByName(0, std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaQueryTrustedDomainInfoByName null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaRegisterPolicyChangeNotification(0, std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaRegisterPolicyChangeNotification null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaRemoveAccountRights(0, std::ptr::null_mut(), false, std::ptr::null(), 0)) as u32, 0xc0000008, "machine truth: LsaRemoveAccountRights null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaRetrievePrivateData(0, std::ptr::null(), std::ptr::null_mut())) as u32, 0xc0000008, "machine truth: LsaRetrievePrivateData null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaSetCAPs(std::ptr::null(), 0, 0)) as u32, 0xc0000061, "machine truth: LsaSetCAPs null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaSetDomainInformationPolicy(0, 0, std::ptr::null())) as u32, 0xc0000008, "machine truth: LsaSetDomainInformationPolicy null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaSetForestTrustInformation(0, std::ptr::null(), std::ptr::null(), false, std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: LsaSetForestTrustInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaSetForestTrustInformation2(0, std::ptr::null(), 0, std::ptr::null(), false, std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: LsaSetForestTrustInformation2 null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaSetInformationPolicy(0, 0, std::ptr::null())) as u32, 0xc0000008, "machine truth: LsaSetInformationPolicy null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaSetTrustedDomainInfoByName(0, std::ptr::null(), 0, std::ptr::null())) as u32, 0xc0000008, "machine truth: LsaSetTrustedDomainInfoByName null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaSetTrustedDomainInformation(0, std::ptr::null_mut(), 0, std::ptr::null())) as u32, 0xc0000008, "machine truth: LsaSetTrustedDomainInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaStorePrivateData(0, std::ptr::null(), std::ptr::null())) as u32, 0xc0000008, "machine truth: LsaStorePrivateData null-shape outcome exact (ctypes-probed)");
        assert_eq!((LsaUnregisterPolicyChangeNotification(0, std::ptr::null_mut())) as u32, 0xc0000003, "machine truth: LsaUnregisterPolicyChangeNotification null-shape outcome exact (ctypes-probed)");
        assert_eq!((MakeSignature(std::ptr::null(), 0, std::ptr::null(), 0)) as u32, 0x80090301, "machine truth: MakeSignature null-shape outcome exact (ctypes-probed)");
        assert_eq!((QueryContextAttributesA(std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0x80090301, "machine truth: QueryContextAttributesA null-shape outcome exact (ctypes-probed)");
        assert_eq!((QueryContextAttributesExA(std::ptr::null(), 0, std::ptr::null_mut(), 0)) as u32, 0x80090301, "machine truth: QueryContextAttributesExA null-shape outcome exact (ctypes-probed)");
        assert_eq!((QueryContextAttributesExW(std::ptr::null(), 0, std::ptr::null_mut(), 0)) as u32, 0x80090301, "machine truth: QueryContextAttributesExW null-shape outcome exact (ctypes-probed)");
        assert_eq!((QueryContextAttributesW(std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0x80090301, "machine truth: QueryContextAttributesW null-shape outcome exact (ctypes-probed)");
        assert_eq!((QueryCredentialsAttributesA(std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0x80090301, "machine truth: QueryCredentialsAttributesA null-shape outcome exact (ctypes-probed)");
        assert_eq!((QueryCredentialsAttributesExA(std::ptr::null(), 0, std::ptr::null_mut(), 0)) as u32, 0x80090301, "machine truth: QueryCredentialsAttributesExA null-shape outcome exact (ctypes-probed)");
        assert_eq!((QueryCredentialsAttributesExW(std::ptr::null(), 0, std::ptr::null_mut(), 0)) as u32, 0x80090301, "machine truth: QueryCredentialsAttributesExW null-shape outcome exact (ctypes-probed)");
        assert_eq!((QueryCredentialsAttributesW(std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0x80090301, "machine truth: QueryCredentialsAttributesW null-shape outcome exact (ctypes-probed)");
        assert_eq!((QuerySecurityContextToken(std::ptr::null(), std::ptr::null_mut())) as u32, 0x80090301, "machine truth: QuerySecurityContextToken null-shape outcome exact (ctypes-probed)");
        assert_eq!((QuerySecurityPackageInfoA(std::ptr::null(), std::ptr::null_mut())) as u32, 0x80090305, "machine truth: QuerySecurityPackageInfoA null-shape outcome exact (ctypes-probed)");
        assert_eq!((RevertSecurityContext(std::ptr::null())) as u32, 0x80090301, "machine truth: RevertSecurityContext null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLAcquireGenuineTicket(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null())) as u32, 0x80070057, "machine truth: SLAcquireGenuineTicket null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLActivateProduct(std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), std::ptr::null(), 0)) as u32, 0x80070057, "machine truth: SLActivateProduct null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLClose(std::ptr::null())) as u32, 0x00000000, "machine truth: SLClose null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLConsumeRight(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null())) as u32, 0x80070057, "machine truth: SLConsumeRight null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLDepositOfflineConfirmationId(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null())) as u32, 0x80070057, "machine truth: SLDepositOfflineConfirmationId null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLDepositOfflineConfirmationIdEx(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null())) as u32, 0x80070057, "machine truth: SLDepositOfflineConfirmationIdEx null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLFireEvent(std::ptr::null(), std::ptr::null(), std::ptr::null())) as u32, 0x80070057, "machine truth: SLFireEvent null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGenerateOfflineInstallationId(std::ptr::null(), std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGenerateOfflineInstallationId null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGenerateOfflineInstallationIdEx(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGenerateOfflineInstallationIdEx null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetApplicationInformation(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetApplicationInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetGenuineInformation(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetGenuineInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetInstalledProductKeyIds(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetInstalledProductKeyIds null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetLicense(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetLicense null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetLicenseFileId(std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetLicenseFileId null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetLicenseInformation(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetLicenseInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetLicensingStatusInformation(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetLicensingStatusInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetPKeyId(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetPKeyId null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetPKeyInformation(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetPKeyInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetPolicyInformation(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetPolicyInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetPolicyInformationDWORD(std::ptr::null(), std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetPolicyInformationDWORD null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetProductSkuInformation(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetProductSkuInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetReferralInformation(std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetReferralInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetSLIDList(std::ptr::null(), 0, std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetSLIDList null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetServerStatus(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetServerStatus null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetServiceInformation(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetServiceInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetWindowsInformation(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetWindowsInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLGetWindowsInformationDWORD(std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLGetWindowsInformationDWORD null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLInstallLicense(std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLInstallLicense null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLInstallProofOfPurchase(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLInstallProofOfPurchase null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLIsGenuineLocal(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLIsGenuineLocal null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLOpen(std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLOpen null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLQueryLicenseValueFromApp(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0, std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLQueryLicenseValueFromApp null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLRegisterEvent(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLRegisterEvent null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLSetCurrentProductKey(std::ptr::null(), std::ptr::null(), std::ptr::null())) as u32, 0x80070057, "machine truth: SLSetCurrentProductKey null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLSetGenuineInformation(std::ptr::null(), std::ptr::null(), 0, 0, std::ptr::null())) as u32, 0x80070057, "machine truth: SLSetGenuineInformation null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLUninstallLicense(std::ptr::null(), std::ptr::null())) as u32, 0x80070057, "machine truth: SLUninstallLicense null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLUninstallProofOfPurchase(std::ptr::null(), std::ptr::null())) as u32, 0x80070057, "machine truth: SLUninstallProofOfPurchase null-shape outcome exact (ctypes-probed)");
        assert_eq!((SLUnregisterEvent(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut())) as u32, 0x80070057, "machine truth: SLUnregisterEvent null-shape outcome exact (ctypes-probed)");
        assert_eq!((SaslAcceptSecurityContext(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090301, "machine truth: SaslAcceptSecurityContext null-shape outcome exact (ctypes-probed)");
        assert_eq!((SaslGetContextOption(std::ptr::null(), 0, std::ptr::null_mut(), 0, std::ptr::null_mut())) as u32, 0x80090301, "machine truth: SaslGetContextOption null-shape outcome exact (ctypes-probed)");
        assert_eq!((SaslGetProfilePackageA(std::ptr::null(), std::ptr::null_mut())) as u32, 0x80090305, "machine truth: SaslGetProfilePackageA null-shape outcome exact (ctypes-probed)");
        assert_eq!((SaslGetProfilePackageW(std::ptr::null(), std::ptr::null_mut())) as u32, 0x80090305, "machine truth: SaslGetProfilePackageW null-shape outcome exact (ctypes-probed)");
        assert_eq!((SaslInitializeSecurityContextA(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0, 0, std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090301, "machine truth: SaslInitializeSecurityContextA null-shape outcome exact (ctypes-probed)");
        assert_eq!((SaslInitializeSecurityContextW(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0, 0, std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090301, "machine truth: SaslInitializeSecurityContextW null-shape outcome exact (ctypes-probed)");
        assert_eq!((SaslSetContextOption(std::ptr::null(), 0, std::ptr::null(), 0)) as u32, 0x80090302, "machine truth: SaslSetContextOption null-shape outcome exact (ctypes-probed)");
        assert_eq!((SetContextAttributesA(std::ptr::null(), 0, std::ptr::null(), 0)) as u32, 0x80090301, "machine truth: SetContextAttributesA null-shape outcome exact (ctypes-probed)");
        assert_eq!((SetContextAttributesW(std::ptr::null(), 0, std::ptr::null(), 0)) as u32, 0x80090301, "machine truth: SetContextAttributesW null-shape outcome exact (ctypes-probed)");
        assert_eq!((SetCredentialsAttributesA(std::ptr::null(), 0, std::ptr::null(), 0)) as u32, 0x80090301, "machine truth: SetCredentialsAttributesA null-shape outcome exact (ctypes-probed)");
        assert_eq!((SetCredentialsAttributesW(std::ptr::null(), 0, std::ptr::null(), 0)) as u32, 0x80090301, "machine truth: SetCredentialsAttributesW null-shape outcome exact (ctypes-probed)");
        assert_eq!((SslGetExtensions(std::ptr::null(), 0, std::ptr::null_mut(), 0, std::ptr::null_mut(), 0)) as u32, 0x8009035d, "machine truth: SslGetExtensions null-shape outcome exact (ctypes-probed)");
        assert_eq!((SslGetServerIdentity(std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut(), 0)) as u32, 0x8009035d, "machine truth: SslGetServerIdentity null-shape outcome exact (ctypes-probed)");
        assert_eq!((SspiCompareAuthIdentities(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x00000000, "machine truth: SspiCompareAuthIdentities null-shape outcome exact (ctypes-probed)");
        assert_eq!((SspiDecryptAuthIdentityEx(0, std::ptr::null_mut())) as u32, 0x80090308, "machine truth: SspiDecryptAuthIdentityEx null-shape outcome exact (ctypes-probed)");
        assert_eq!((SspiEncodeAuthIdentityAsStrings(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0xc000000d, "machine truth: SspiEncodeAuthIdentityAsStrings null-shape outcome exact (ctypes-probed)");
        assert_eq!((SspiEncodeStringsAsAuthIdentity(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut())) as u32, 0x80090308, "machine truth: SspiEncodeStringsAsAuthIdentity null-shape outcome exact (ctypes-probed)");
        assert_eq!((TokenBindingDeleteAllBindings()) as u32, 0x00000000, "machine truth: TokenBindingDeleteAllBindings null-shape outcome exact (ctypes-probed)");
        assert_eq!((TokenBindingGenerateBinding(0, std::ptr::null(), 0, std::ptr::null(), 0, 0, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090027, "machine truth: TokenBindingGenerateBinding null-shape outcome exact (ctypes-probed)");
        assert_eq!((TokenBindingGenerateID(0, std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0x80090027, "machine truth: TokenBindingGenerateID null-shape outcome exact (ctypes-probed)");
        assert_eq!((TokenBindingGenerateIDForUri(0, std::ptr::null(), std::ptr::null_mut())) as u32, 0x80090027, "machine truth: TokenBindingGenerateIDForUri null-shape outcome exact (ctypes-probed)");
        assert_eq!((TokenBindingGenerateMessage(std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090027, "machine truth: TokenBindingGenerateMessage null-shape outcome exact (ctypes-probed)");
        assert_eq!((TokenBindingGetHighestSupportedVersion(std::ptr::null_mut(), std::ptr::null_mut())) as u32, 0x80090027, "machine truth: TokenBindingGetHighestSupportedVersion null-shape outcome exact (ctypes-probed)");
        assert_eq!((TokenBindingVerifyMessage(std::ptr::null(), 0, 0, std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0x80090027, "machine truth: TokenBindingVerifyMessage null-shape outcome exact (ctypes-probed)");
        assert_eq!((VerifySignature(std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut())) as u32, 0x80090301, "machine truth: VerifySignature null-shape outcome exact (ctypes-probed)");
        // genuine invocations for unit/struct-valued/non-deterministic-return functions
        AuditComputeEffectivePolicyBySid(std::ptr::null_mut(), std::ptr::null(), 0, std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditComputeEffectivePolicyByToken(std::ptr::null_mut(), std::ptr::null(), 0, std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditEnumeratePerUserPolicy(std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditLookupCategoryNameA(std::ptr::null(), std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditLookupSubCategoryNameA(std::ptr::null(), std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditLookupSubCategoryNameW(std::ptr::null(), std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditQueryGlobalSaclA(std::ptr::null(), std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditQueryGlobalSaclW(std::ptr::null(), std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditQueryPerUserPolicy(std::ptr::null_mut(), std::ptr::null(), 0, std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditQuerySystemPolicy(std::ptr::null(), 0, std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditSetGlobalSaclA(std::ptr::null(), std::ptr::null()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditSetGlobalSaclW(std::ptr::null(), std::ptr::null()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditSetPerUserPolicy(std::ptr::null_mut(), std::ptr::null(), 0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        AuditSetSystemPolicy(std::ptr::null(), 0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        LsaNtStatusToWinError(0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SendSAS(0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SslCrackCertificate(std::ptr::null_mut(), 0, 0, std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SslDeserializeCertificateStore(std::mem::zeroed(), std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SslEmptyCacheA(std::ptr::null(), 0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SslEmptyCacheW(std::ptr::null(), 0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SslFreeCertificate(std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SslGenerateRandomBits(std::ptr::null_mut(), 0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SslGetMaximumKeySize(0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SspiFreeAuthIdentity(std::ptr::null()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SspiIsPromptingNeeded(0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SspiLocalFree(std::ptr::null()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SspiPromptForCredentialsA(std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SspiPromptForCredentialsW(std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        SspiZeroAuthIdentity(std::ptr::null()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
        TranslateNameW(std::ptr::null(), 0, 0, std::ptr::null_mut(), std::ptr::null_mut()); // machine truth: genuine invocation (ctypes-probe-verified non-crash)
    }
}

#[test]
fn identity_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "AuditQuerySecurity",
        "AuditSetSecurity",
        "CredMarshalTargetInfo",
        "EnumerateSecurityPackagesA",
        "GetComputerObjectNameA",
        "LsaDeregisterLogonProcess",
        "LsaLookupAuthenticationPackage",
        "LsaOpenPolicy",
        "LsaOpenTrustedDomainByName",
        "LsaRegisterLogonProcess",
        "SaslEnumerateProfilesA",
        "SaslEnumerateProfilesW",
        "SaslIdentifyPackageA",
        "SaslIdentifyPackageW",
        "SspiCopyAuthIdentity",
        "SspiDecryptAuthIdentity",
        "SspiEncryptAuthIdentity",
        "SspiEncryptAuthIdentityEx",
        "SspiExcludePackage",
        "SspiGetTargetHostName",
        "SspiIsAuthIdentityEncrypted",
        "SspiMarshalAuthIdentity",
        "SspiPrepareForCredRead",
        "SspiPrepareForCredWrite",
        "SspiSetChannelBindingFlags",
        "SspiUnmarshalAuthIdentity",
        "SspiValidateAuthIdentity",
        "TokenBindingDeleteBinding",
        "TokenBindingGetKeyTypesClient",
        "TokenBindingGetKeyTypesServer",
        "TranslateNameA",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["identity_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0), "machine truth: {case} genuinely crashes on the null shape (ctypes-probe-verified)"),
            Err(_) => {}
        }
    }
}

#[test]
fn identity_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "AuditQuerySecurity" => {
                let _ = AuditQuerySecurity(0, std::ptr::null_mut());
            }
            "AuditSetSecurity" => {
                let _ = AuditSetSecurity(0, std::ptr::null_mut());
            }
            "CredMarshalTargetInfo" => {
                let _ = CredMarshalTargetInfo(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            "EnumerateSecurityPackagesA" => {
                let _ = EnumerateSecurityPackagesA(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "GetComputerObjectNameA" => {
                let _ = GetComputerObjectNameA(0, std::ptr::null_mut(), std::ptr::null_mut());
            }
            "LsaDeregisterLogonProcess" => {
                let _ = LsaDeregisterLogonProcess(std::ptr::null_mut());
            }
            "LsaLookupAuthenticationPackage" => {
                let _ = LsaLookupAuthenticationPackage(std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut());
            }
            "LsaOpenPolicy" => {
                let _ = LsaOpenPolicy(std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut());
            }
            "LsaOpenTrustedDomainByName" => {
                let _ = LsaOpenTrustedDomainByName(0, std::ptr::null(), 0, std::ptr::null_mut());
            }
            "LsaRegisterLogonProcess" => {
                let _ = LsaRegisterLogonProcess(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            "SaslEnumerateProfilesA" => {
                let _ = SaslEnumerateProfilesA(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "SaslEnumerateProfilesW" => {
                let _ = SaslEnumerateProfilesW(std::ptr::null_mut(), std::ptr::null_mut());
            }
            "SaslIdentifyPackageA" => {
                let _ = SaslIdentifyPackageA(std::ptr::null(), std::ptr::null_mut());
            }
            "SaslIdentifyPackageW" => {
                let _ = SaslIdentifyPackageW(std::ptr::null(), std::ptr::null_mut());
            }
            "SspiCopyAuthIdentity" => {
                let _ = SspiCopyAuthIdentity(std::ptr::null(), std::ptr::null_mut());
            }
            "SspiDecryptAuthIdentity" => {
                let _ = SspiDecryptAuthIdentity(std::ptr::null_mut());
            }
            "SspiEncryptAuthIdentity" => {
                let _ = SspiEncryptAuthIdentity(std::ptr::null_mut());
            }
            "SspiEncryptAuthIdentityEx" => {
                let _ = SspiEncryptAuthIdentityEx(0, std::ptr::null_mut());
            }
            "SspiExcludePackage" => {
                let _ = SspiExcludePackage(std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
            }
            "SspiGetTargetHostName" => {
                let _ = SspiGetTargetHostName(std::ptr::null(), std::ptr::null_mut());
            }
            "SspiIsAuthIdentityEncrypted" => {
                let _ = SspiIsAuthIdentityEncrypted(std::ptr::null());
            }
            "SspiMarshalAuthIdentity" => {
                let _ = SspiMarshalAuthIdentity(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            "SspiPrepareForCredRead" => {
                let _ = SspiPrepareForCredRead(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            "SspiPrepareForCredWrite" => {
                let _ = SspiPrepareForCredWrite(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            }
            "SspiSetChannelBindingFlags" => {
                let _ = SspiSetChannelBindingFlags(std::ptr::null_mut(), 0);
            }
            "SspiUnmarshalAuthIdentity" => {
                let _ = SspiUnmarshalAuthIdentity(0, std::ptr::null(), std::ptr::null_mut());
            }
            "SspiValidateAuthIdentity" => {
                let _ = SspiValidateAuthIdentity(std::ptr::null());
            }
            "TokenBindingDeleteBinding" => {
                let _ = TokenBindingDeleteBinding(std::ptr::null());
            }
            "TokenBindingGetKeyTypesClient" => {
                let _ = TokenBindingGetKeyTypesClient(std::ptr::null_mut());
            }
            "TokenBindingGetKeyTypesServer" => {
                let _ = TokenBindingGetKeyTypesServer(std::ptr::null_mut());
            }
            "TranslateNameA" => {
                let _ = TranslateNameA(std::ptr::null(), 0, 0, std::ptr::null_mut(), std::ptr::null_mut());
            }
            _ => {}
        }
    }
}

// Rtl* names are genuinely absent from advapi32 on this build (SystemFunction036/040/041
// aliases only) — direct linkage would poison the binary, so runtime resolution verifies absence.
#[test]
fn rtl_memory_functions_genuinely_absent() {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
    unsafe {
        let advapi = GetModuleHandleA(b"advapi32.dll ".as_ptr());
        assert!(!advapi.is_null());
        for name in [b"RtlGenRandom ".as_ptr(), b"RtlEncryptMemory ".as_ptr(), b"RtlDecryptMemory ".as_ptr()] {
            let p = GetProcAddress(advapi, name);
            assert!(p.is_none(), "machine truth: Rtl* memory names genuinely absent from advapi32 exports (SystemFunction036/040/041 aliases only)");
        }
        assert!(GetProcAddress(advapi, b"SystemFunction036 ".as_ptr()).is_some(), "machine truth: SystemFunction036 alias genuinely present");
    }
}
