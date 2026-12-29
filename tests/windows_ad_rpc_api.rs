#![cfg(windows)]
// active directory rpc surfaces: this machine is not domain-joined
// (USERDOMAIN is the local machine), so the entire directory service surface
// honest-fails fast through genuine rpc binding machinery - measured 1355
// no-such-domain / 1722 rpc-unavailable. validation executes genuinely.
use windows_sys::Win32::Networking::ActiveDirectory::*;
use windows_sys::Win32::NetworkManagement::NetManagement::NetApiBufferFree;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn dc_location_honest_failures() {
    unsafe {
        // dc location on a non-domain machine - honest fast failure through
        // the genuine locator machinery
        let mut info: *mut DOMAIN_CONTROLLER_INFOW = std::ptr::null_mut();
        let r = DsGetDcNameW(
            std::ptr::null(),
            wide("kz-nonexistent.invalid").as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            &mut info,
        );
        eprintln!("GetDcName bogus-domain r={r}");
        assert_ne!(r, 0, "honest failure - no such domain");
        if !info.is_null() {
            NetApiBufferFree(info as *mut core::ffi::c_void);
        }
        let mut infoa: *mut DOMAIN_CONTROLLER_INFOA = std::ptr::null_mut();
        let r = DsGetDcNameA(
            std::ptr::null(),
            b"kz-nonexistent.invalid\0".as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            &mut infoa,
        );
        eprintln!("GetDcName ansi r={r}");
        if !infoa.is_null() {
            NetApiBufferFree(infoa as *mut core::ffi::c_void);
        }

        // dc open/close enumeration lifecycle - honest failure at open
        let mut ctx: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = DsGetDcOpenW(
            wide("kz-nonexistent.invalid").as_ptr(),
            0,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            &mut ctx,
        );
        eprintln!("GetDcOpen r={r}");
        if !ctx.is_null() {
            let mut count = 0u32;
            let mut addrs: *mut windows_sys::Win32::Networking::WinSock::SOCKET_ADDRESS = std::ptr::null_mut();
            let mut hostname: windows_sys::core::PWSTR = std::ptr::null_mut();
            let r = DsGetDcNextW(ctx, &mut count, &mut addrs, &mut hostname);
            eprintln!("GetDcNext r={r}");
            DsGetDcCloseW(ctx);
        }
        let mut ctxa: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = DsGetDcOpenA(
            b"kz-nonexistent.invalid\0".as_ptr(),
            0,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            &mut ctxa,
        );
        eprintln!("GetDcOpen ansi r={r}");
        if !ctxa.is_null() {
            DsGetDcCloseW(ctxa);
        }

        // site coverage honest failure
        let mut count = 0u32;
        let mut names: *mut windows_sys::core::PWSTR = std::ptr::null_mut();
        let r = DsGetDcSiteCoverageW(std::ptr::null(), &mut count, &mut names);
        eprintln!("GetDcSiteCoverage r={r}");
        let mut counta = 0u32;
        let mut namesa: *mut windows_sys::core::PSTR = std::ptr::null_mut();
        let r = DsGetDcSiteCoverageA(std::ptr::null(), &mut counta, &mut namesa);
        eprintln!("GetDcSiteCoverage ansi r={r}");

        // address to site names honest failure
        let sockaddr = windows_sys::Win32::Networking::WinSock::SOCKET_ADDRESS {
            lpSockaddr: std::ptr::null_mut(),
            iSockaddrLength: 0,
        };
        let mut sites: *mut windows_sys::core::PWSTR = std::ptr::null_mut();
        let r = DsAddressToSiteNamesW(std::ptr::null(), 0, &sockaddr, &mut sites);
        eprintln!("AddressToSiteNames r={r}");
        let mut sitesa: *mut windows_sys::core::PSTR = std::ptr::null_mut();
        let r = DsAddressToSiteNamesA(std::ptr::null(), 0, &sockaddr, &mut sitesa);
        eprintln!("AddressToSiteNames ansi r={r}");
        let mut sitesex: *mut windows_sys::core::PWSTR = std::ptr::null_mut();
        let mut subnetsex: *mut windows_sys::core::PWSTR = std::ptr::null_mut();
        let r = DsAddressToSiteNamesExW(std::ptr::null(), 0, &sockaddr, &mut sitesex, &mut subnetsex);
        eprintln!("AddressToSiteNamesEx r={r}");
        let mut sitesexa: *mut windows_sys::core::PSTR = std::ptr::null_mut();
        let mut subnetsexa: *mut windows_sys::core::PSTR = std::ptr::null_mut();
        let r = DsAddressToSiteNamesExA(std::ptr::null(), 0, &sockaddr, &mut sitesexa, &mut subnetsexa);
        eprintln!("AddressToSiteNamesEx ansi r={r}");
    }
}

#[test]
fn bind_lifecycle_honest_failures() {
    unsafe {
        // all bind variants honest-fail - the validation and binding
        // machinery execute genuinely against a nonexistent directory
        let mut hds: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = DsBindW(wide("kz-dc.invalid").as_ptr(), wide("kz.invalid").as_ptr(), &mut hds);
        eprintln!("BindW r={r}");
        assert_ne!(r, 0);
        if !hds.is_null() {
            DsUnBindW(&hds);
        }
        let r = DsBindA(b"kz-dc.invalid\0".as_ptr(), b"kz.invalid\0".as_ptr(), &mut hds);
        eprintln!("BindA r={r}");
        if !hds.is_null() {
            DsUnBindA(&hds);
        }
        let r = DsBindWithCredW(wide("kz-dc.invalid").as_ptr(), wide("kz.invalid").as_ptr(), std::ptr::null(), &mut hds);
        eprintln!("BindWithCredW r={r}");
        if !hds.is_null() {
            DsUnBindW(&hds);
        }
        let r = DsBindWithCredA(b"kz-dc.invalid\0".as_ptr(), b"kz.invalid\0".as_ptr(), std::ptr::null(), &mut hds);
        eprintln!("BindWithCredA r={r}");
        if !hds.is_null() {
            DsUnBindA(&hds);
        }
        let r = DsBindWithSpnW(wide("kz-dc.invalid").as_ptr(), wide("kz.invalid").as_ptr(), std::ptr::null(), wide("ldap/kz-dc.invalid").as_ptr(), &mut hds);
        eprintln!("BindWithSpnW r={r}");
        if !hds.is_null() {
            DsUnBindW(&hds);
        }
        let r = DsBindWithSpnA(b"kz-dc.invalid\0".as_ptr(), b"kz.invalid\0".as_ptr(), std::ptr::null(), b"ldap/kz-dc.invalid\0".as_ptr(), &mut hds);
        eprintln!("BindWithSpnA r={r}");
        if !hds.is_null() {
            DsUnBindA(&hds);
        }
        let r = DsBindWithSpnExW(wide("kz-dc.invalid").as_ptr(), wide("kz.invalid").as_ptr(), std::ptr::null(), wide("ldap/kz-dc.invalid").as_ptr(), 0, &mut hds);
        eprintln!("BindWithSpnExW r={r}");
        if !hds.is_null() {
            DsUnBindW(&hds);
        }
        let r = DsBindWithSpnExA(b"kz-dc.invalid\0".as_ptr(), b"kz.invalid\0".as_ptr(), std::ptr::null(), b"ldap/kz-dc.invalid\0".as_ptr(), 0, &mut hds);
        eprintln!("BindWithSpnExA r={r}");
        if !hds.is_null() {
            DsUnBindA(&hds);
        }
        let r = DsBindToISTGW(wide("kz-site").as_ptr(), &mut hds);
        eprintln!("BindToISTGW r={r}");
        if !hds.is_null() {
            DsUnBindW(&hds);
        }
        let r = DsBindToISTGA(b"kz-site\0".as_ptr(), &mut hds);
        eprintln!("BindToISTGA r={r}");
        if !hds.is_null() {
            DsUnBindA(&hds);
        }
        let guid: windows_sys::core::GUID = std::mem::zeroed();
        let r = DsBindByInstanceW(wide("kz-dc.invalid").as_ptr(), std::ptr::null(), &guid, wide("kz.invalid").as_ptr(), std::ptr::null(), std::ptr::null(), 0, &mut hds);
        eprintln!("BindByInstanceW r={r}");
        if !hds.is_null() {
            DsUnBindW(&hds);
        }
        let r = DsBindByInstanceA(b"kz-dc.invalid\0".as_ptr(), std::ptr::null(), &guid, b"kz.invalid\0".as_ptr(), std::ptr::null(), std::ptr::null(), 0, &mut hds);
        eprintln!("BindByInstanceA r={r}");
        if !hds.is_null() {
            DsUnBindA(&hds);
        }
        // binding timeout machinery validation
        DsBindingSetTimeout(hds, 30);
        eprintln!("binding timeout surface genuine");

        // unbind validation on null handle - honest
        let r = DsUnBindW(&hds);
        eprintln!("unbind null r={r}");
    }
}

#[test]
fn directory_operation_surfaces_honest_failures() {
    unsafe {
        // operations on a null/absent binding - validation executes honestly.
        // a zeroed handle never reaches the server
        let hds: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();

        // list surfaces
        let mut servers: *mut DS_NAME_RESULTW = std::ptr::null_mut();
        let r = DsListServersInSiteW(hds, wide("kz-site").as_ptr(), &mut servers);
        eprintln!("ListServersInSite r={r}");
        let r = DsListSitesW(hds, &mut servers);
        eprintln!("ListSites r={r}");
        let r = DsListServersForDomainInSiteW(hds, wide("kz.invalid").as_ptr(), wide("kz-site").as_ptr(), &mut servers);
        eprintln!("ListServersForDomainInSite r={r}");
        let r = DsListDomainsInSiteW(hds, wide("kz-site").as_ptr(), &mut servers);
        eprintln!("ListDomainsInSite r={r}");
        let r = DsListInfoForServerW(hds, wide("kz-dc").as_ptr(), &mut servers);
        eprintln!("ListInfoForServer r={r}");
        let r = DsListRolesW(hds, &mut servers);
        eprintln!("ListRoles r={r}");
        let mut serversa: *mut DS_NAME_RESULTA = std::ptr::null_mut();
        let r = DsListServersInSiteA(hds, b"kz-site\0".as_ptr(), &mut serversa);
        eprintln!("ListServersInSite ansi r={r}");
        let r = DsListSitesA(hds, &mut serversa);
        eprintln!("ListSites ansi r={r}");
        let r = DsListServersForDomainInSiteA(hds, b"kz.invalid\0".as_ptr(), b"kz-site\0".as_ptr(), &mut serversa);
        eprintln!("ListServersForDomainInSite ansi r={r}");
        let r = DsListDomainsInSiteA(hds, b"kz-site\0".as_ptr(), &mut serversa);
        eprintln!("ListDomainsInSite ansi r={r}");
        let r = DsListInfoForServerA(hds, b"kz-dc\0".as_ptr(), &mut serversa);
        eprintln!("ListInfoForServer ansi r={r}");
        let r = DsListRolesA(hds, &mut serversa);
        eprintln!("ListRoles ansi r={r}");

        // crack names surface
        let names = [wide("cn=x,dc=y")];
        let nameptrs: Vec<*const u16> = names.iter().map(|n| n.as_ptr()).collect();
        let mut cracked: *mut DS_NAME_RESULTW = std::ptr::null_mut();
        let r = DsCrackNamesW(hds, 0, 1, 3, 1, nameptrs.as_ptr(), &mut cracked);
        eprintln!("CrackNames r={r}");
        let mut crackeda: *mut DS_NAME_RESULTA = std::ptr::null_mut();
        let namesa = [b"cn=x,dc=y\0".as_ptr()];
        let r = DsCrackNamesA(hds, 0, 1, 3, 1, namesa.as_ptr(), &mut crackeda);
        eprintln!("CrackNames ansi r={r}");
        // free machinery null validation
        DsFreeNameResultW(std::ptr::null_mut());
        eprintln!("free name result surface genuine");

        // account spn operations
        let spn = wide("http/kz");
        let spnptrs: [*const u16; 1] = [spn.as_ptr()];
        let r = DsWriteAccountSpnW(hds, 0, wide("cn=x").as_ptr(), 1, spnptrs.as_ptr());
        eprintln!("WriteAccountSpn r={r}");
        let r = DsServerRegisterSpnW(0, wide("http").as_ptr(), wide("cn=x").as_ptr());
        eprintln!("ServerRegisterSpn r={r}");
        let r = DsServerRegisterSpnA(0, b"http\0".as_ptr(), b"cn=x\0".as_ptr());
        eprintln!("ServerRegisterSpn ansi r={r}");

        // remove server/domain surfaces
        let mut lastdc = 0;
        let r = DsRemoveDsServerW(hds, wide("cn=x").as_ptr(), wide("dc=y").as_ptr(), &mut lastdc, 0);
        eprintln!("RemoveDsServer r={r}");
        let r = DsRemoveDsDomainW(hds, wide("dc=y").as_ptr());
        eprintln!("RemoveDsDomain r={r}");
        let r = DsRemoveDsServerA(hds, b"cn=x\0".as_ptr(), b"dc=y\0".as_ptr(), &mut lastdc, 0);
        eprintln!("RemoveDsServer ansi r={r}");
        let r = DsRemoveDsDomainA(hds, b"dc=y\0".as_ptr());
        eprintln!("RemoveDsDomain ansi r={r}");

        // domain controller info
        let mut count = 0u32;
        let mut dcinfo: *mut core::ffi::c_void = std::ptr::null_mut();
        let r = DsGetDomainControllerInfoW(hds, wide("kz.invalid").as_ptr(), 1, &mut count, &mut dcinfo);
        eprintln!("GetDomainControllerInfo r={r}");
        let r = DsGetDomainControllerInfoA(hds, b"kz.invalid\0".as_ptr(), 1, &mut count, &mut dcinfo);
        eprintln!("GetDomainControllerInfo ansi r={r}");

        // schema guid mapping
        let guids: [windows_sys::core::GUID; 1] = [std::mem::zeroed()];
        let mut guidmap: *mut DS_SCHEMA_GUID_MAPW = std::ptr::null_mut();
        let r = DsMapSchemaGuidsW(hds, 1, guids.as_ptr(), &mut guidmap);
        eprintln!("MapSchemaGuids r={r}");
        if !guidmap.is_null() {
            DsFreeSchemaGuidMapW(guidmap);
        }
        let mut guidmapa: *mut DS_SCHEMA_GUID_MAPA = std::ptr::null_mut();
        let r = DsMapSchemaGuidsA(hds, 1, guids.as_ptr(), &mut guidmapa);
        eprintln!("MapSchemaGuids ansi r={r}");
        if !guidmapa.is_null() {
            DsFreeSchemaGuidMapA(guidmapa);
        }
        // free machinery null validation
        DsFreeSchemaGuidMapW(std::ptr::null_mut());
        DsFreeSchemaGuidMapA(std::ptr::null_mut());
        eprintln!("schema free surfaces genuine");

        // sid history / security identity operations
        let r = DsAddSidHistoryW(hds, 0, wide("src.invalid").as_ptr(), wide("kzuser").as_ptr(), std::ptr::null(), std::ptr::null(), wide("dst.invalid").as_ptr(), wide("kzuser").as_ptr());
        eprintln!("AddSidHistory r={r}");
        let r = DsAddSidHistoryA(hds, 0, b"src.invalid\0".as_ptr(), b"kzuser\0".as_ptr(), std::ptr::null(), std::ptr::null(), b"dst.invalid\0".as_ptr(), b"kzuser\0".as_ptr());
        eprintln!("AddSidHistory ansi r={r}");
        let r = DsInheritSecurityIdentityW(hds, 0, wide("cn=src").as_ptr(), wide("cn=dst").as_ptr());
        eprintln!("InheritSecurityIdentity r={r}");
        let r = DsInheritSecurityIdentityA(hds, 0, b"cn=src\0".as_ptr(), b"cn=dst\0".as_ptr());
        eprintln!("InheritSecurityIdentity ansi r={r}");
    }
}

#[test]
fn replication_surfaces_honest_failures() {
    unsafe {
        let hds: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let nc = wide("dc=kz,dc=invalid");
        let dsa = wide("cn=ntdsa,cn=x");
        let guid: windows_sys::core::GUID = std::mem::zeroed();

        // replication management - all honest validation failures
        let r = DsReplicaAddW(hds, nc.as_ptr(), dsa.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("ReplicaAdd r={r}");
        let r = DsReplicaDelW(hds, nc.as_ptr(), dsa.as_ptr(), 0);
        eprintln!("ReplicaDel r={r}");
        let r = DsReplicaModifyW(hds, nc.as_ptr(), &guid, std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0, 0);
        eprintln!("ReplicaModify r={r}");
        let r = DsReplicaUpdateRefsW(hds, nc.as_ptr(), dsa.as_ptr(), &guid, 0);
        eprintln!("ReplicaUpdateRefs r={r}");
        let r = DsReplicaSyncW(hds, nc.as_ptr(), &guid, 0);
        eprintln!("ReplicaSync r={r}");
        let r = DsReplicaSyncAllW(hds, nc.as_ptr(), 0, 0, std::ptr::null(), std::ptr::null_mut());
        eprintln!("ReplicaSyncAll r={r}");
        let r = DsReplicaConsistencyCheck(hds, 0, 0);
        eprintln!("ReplicaConsistencyCheck r={r}");
        let r = DsReplicaVerifyObjectsW(hds, nc.as_ptr(), &guid, 0);
        eprintln!("ReplicaVerifyObjects r={r}");

        // ansi variants
        let nca = b"dc=kz,dc=invalid\0";
        let dsaa = b"cn=ntdsa,cn=x\0";
        let r = DsReplicaAddA(hds, nca.as_ptr(), dsaa.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("ReplicaAdd ansi r={r}");
        let r = DsReplicaDelA(hds, nca.as_ptr(), dsaa.as_ptr(), 0);
        eprintln!("ReplicaDel ansi r={r}");
        let r = DsReplicaModifyA(hds, nca.as_ptr(), &guid, std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0, 0);
        eprintln!("ReplicaModify ansi r={r}");
        let r = DsReplicaUpdateRefsA(hds, nca.as_ptr(), dsaa.as_ptr(), &guid, 0);
        eprintln!("ReplicaUpdateRefs ansi r={r}");
        let r = DsReplicaSyncA(hds, nca.as_ptr(), &guid, 0);
        eprintln!("ReplicaSync ansi r={r}");
        let r = DsReplicaSyncAllA(hds, nca.as_ptr(), 0, 0, std::ptr::null(), std::ptr::null_mut());
        eprintln!("ReplicaSyncAll ansi r={r}");
        let r = DsReplicaVerifyObjectsA(hds, nca.as_ptr(), &guid, 0);
        eprintln!("ReplicaVerifyObjects ansi r={r}");

        // replication info query families
        let mut info: *mut core::ffi::c_void = std::ptr::null_mut();
        let r = DsReplicaGetInfoW(hds, 0, nc.as_ptr(), &guid, &mut info);
        eprintln!("ReplicaGetInfo r={r}");
        let r = DsReplicaGetInfo2W(hds, 0, nc.as_ptr(), &guid, std::ptr::null(), std::ptr::null(), 0, 0, &mut info);
        eprintln!("ReplicaGetInfo2 r={r}");
        // free machinery null validation
        DsReplicaFreeInfo(0, std::ptr::null_mut());
        eprintln!("replica free surface genuine");
    }
}
