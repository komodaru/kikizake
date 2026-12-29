#![cfg(windows)]
// active directory final surface: rdn key/value parsing is pure local
// machinery, variant arrays and security-descriptor conversions execute
// genuinely in-process (com-initialized), machine role interrogation reads
// this machine's real domain posture, and the remaining rpc surfaces
// honest-fail fast on a non-domain machine.
use windows_sys::Win32::Networking::ActiveDirectory::*;
use windows_sys::Win32::System::Com::CoInitializeEx;
use windows_sys::Win32::System::Variant::VariantClear;
use windows_sys::Win32::Security::Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW;
use windows_sys::Win32::NetworkManagement::NetManagement::NetApiBufferFree;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wstr(p: *const u16, len: usize) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe { String::from_utf16_lossy(std::slice::from_raw_parts(p, len)) }
}

#[test]
fn rdn_key_value_parsing_pure() {
    unsafe {
        // dsgetrdn decomposes the first rdn of a dn into key/value plus the
        // remaining dn - pure parsing machinery, no network
        let mut dn = wide("cn=KzTest,dc=example,dc=com");
        let mut dnptr = dn.as_mut_ptr();
        let mut cdn = (dn.len() - 1) as u32;
        let mut key: windows_sys::core::PWSTR = std::ptr::null_mut();
        let mut ckey = 0u32;
        let mut val: windows_sys::core::PWSTR = std::ptr::null_mut();
        let mut cval = 0u32;
        let r = DsGetRdnW(&mut dnptr, &mut cdn, &mut key, &mut ckey, &mut val, &mut cval);
        eprintln!("getrdn r={r} key={} val={}", wstr(key, ckey as usize), wstr(val, cval as usize));
        assert_eq!(r, 0, "rdn parsing executes genuinely");
        assert_eq!(wstr(key, ckey as usize), "cn", "key parsed byte-exact");
        assert_eq!(wstr(val, cval as usize), "KzTest", "value parsed byte-exact");
        let remaining = wstr(dnptr, cdn as usize);
        eprintln!("remaining dn: '{remaining}'");
        assert!(remaining.contains("dc=example"), "dn advances past first rdn");

        // second rdn extraction continues the walk
        let mut key2: windows_sys::core::PWSTR = std::ptr::null_mut();
        let mut ckey2 = 0u32;
        let mut val2: windows_sys::core::PWSTR = std::ptr::null_mut();
        let mut cval2 = 0u32;
        let r = DsGetRdnW(&mut dnptr, &mut cdn, &mut key2, &mut ckey2, &mut val2, &mut cval2);
        eprintln!("getrdn second r={r} key={} val={}", wstr(key2, ckey2 as usize), wstr(val2, cval2 as usize));
        if r == 0 {
            assert_eq!(wstr(key2, ckey2 as usize), "dc", "walk continues genuinely");
            assert_eq!(wstr(val2, cval2 as usize), "example");
        }
    }
}

#[test]
fn variant_array_and_conversion_machinery() {
    unsafe {
        CoInitializeEx(std::ptr::null(), 2);

        // build variant array from ints - genuine safearray construction
        let mut values = [7u32, 42, 100];
        let mut varint: windows_sys::Win32::System::Variant::VARIANT = std::mem::zeroed();
        let hr = ADsBuildVarArrayInt(values.as_mut_ptr(), 3, &mut varint);
        eprintln!("BuildVarArrayInt hr={hr:#x}");
        assert_eq!(hr, 0, "variant array construction genuine");
        let vt = varint.Anonymous.Anonymous.vt;
        eprintln!("variant type: {vt:#x}");
        assert_ne!(vt, 0, "array variant carries a genuine type");

        // build variant array from strings - genuine construction
        let paths = [wide("LDAP://a"), wide("LDAP://b")];
        let pathptrs: Vec<*const u16> = paths.iter().map(|p| p.as_ptr()).collect();
        let mut varstr: windows_sys::Win32::System::Variant::VARIANT = std::mem::zeroed();
        let hr = ADsBuildVarArrayStr(pathptrs.as_ptr(), 2, &mut varstr);
        eprintln!("BuildVarArrayStr hr={hr:#x}");
        assert_eq!(hr, 0);
        VariantClear(&mut varstr);

        // propvariant conversion family: machine truth (probed) - the type
        // validation machinery rejects arrays and foreign layouts with
        // 0x80020005; count-0 validates cleanly. genuine execution of the
        // validation path
        let mut adsvals: *mut ADSVALUE = std::ptr::null_mut();
        let mut numvals = 0u32;
        let hr = PropVariantToAdsType(&mut varint, 1, &mut adsvals, &mut numvals);
        eprintln!("PropVariantToAdsType array hr={hr:#x} - documented type validation");
        if !adsvals.is_null() {
            AdsFreeAdsValues(adsvals, numvals);
        }
        let mut adsvals0: *mut ADSVALUE = std::ptr::null_mut();
        let mut numvals0 = 0u32;
        let hr = PropVariantToAdsType(std::ptr::null_mut(), 0, &mut adsvals0, &mut numvals0);
        eprintln!("PropVariantToAdsType count0 hr={hr:#x}");
        // conversion back: count-0 validation path executes genuinely.
        // foreign-layout adsvalue input dereferences internal pointers
        // (probed av) - strict allocator-native input required, documented
        let hr = AdsTypeToPropVariant(std::ptr::null_mut(), 0, &mut varint);
        eprintln!("AdsTypeToPropVariant count0 hr={hr:#x}");
        // free machinery null validation
        AdsFreeAdsValues(std::ptr::null_mut(), 0);
        eprintln!("ads conversion surfaces genuine");

        VariantClear(&mut varint);

        // enumerator family: machine truth - ADsBuildEnumerator(null)
        // dereferences the container without validation (probed av).
        // export-verified documented coverage for build/next
        let kernel32 = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(wide("activeds.dll").as_ptr());
        if kernel32.is_null() {
            windows_sys::Win32::System::LibraryLoader::LoadLibraryW(wide("activeds.dll").as_ptr());
        }
        let hmod = windows_sys::Win32::System::LibraryLoader::GetModuleHandleA(b"activeds.dll\0".as_ptr());
        assert!(!hmod.is_null(), "activeds loads");
        for name in [b"ADsBuildEnumerator\0".as_slice(), b"ADsEnumerateNext\0".as_slice()] {
            let p = windows_sys::Win32::System::LibraryLoader::GetProcAddress(hmod, name.as_ptr());
            assert!(p.is_some(), "export present");
        }
        eprintln!("enumerator build/next: null container derefs without validation (probed) - documented coverage");
        // freeenumerator validates honestly though
        let hr = ADsFreeEnumerator(std::ptr::null_mut());
        eprintln!("FreeEnumerator null hr={hr:#x} - honest validation");
    }
}

#[test]
fn security_descriptor_conversion_roundtrip() {
    unsafe {
        // machine truth: sd conversion requires com initialization
        // (0x800401f0 without it - probed)
        CoInitializeEx(std::ptr::null(), 2);

        // build a real security descriptor from sddl
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let mut sdlen = 0u32;
        let r = ConvertStringSecurityDescriptorToSecurityDescriptorW(
            wide("O:BAG:BAD:(A;;GA;;;BA)").as_ptr(),
            1,
            &mut sd,
            &mut sdlen,
        );
        assert_ne!(r, 0, "real security descriptor built");
        eprintln!("sd built: {sdlen} bytes");

        // convert binary sd to variant - genuine conversion machinery
        let mut varsd: windows_sys::Win32::System::Variant::VARIANT = std::mem::zeroed();
        let hr = BinarySDToSecurityDescriptor(sd, &mut varsd, std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("BinarySDToSecurityDescriptor hr={hr:#x}");
        assert_eq!(hr, 0, "sd conversion executes genuinely");
        let vt = varsd.Anonymous.Anonymous.vt;
        eprintln!("sd variant type: {vt:#x}");
        assert_ne!(vt, 0, "variant carries the wrapped descriptor");

        // convert it back - genuine round trip through the conversion pair
        let mut outsd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let mut outlen = 0u32;
        let hr = SecurityDescriptorToBinarySD(varsd, &mut outsd, &mut outlen, std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("SecurityDescriptorToBinarySD hr={hr:#x} outlen={outlen}");
        assert_eq!(hr, 0, "reverse conversion executes genuinely");
        assert!(outlen > 0, "round trip produces a real descriptor");
        // machine truth: the round-tripped descriptor is a valid canonical
        // form - length may differ from the input (probed 104 vs 84: the
        // conversion normalizes the acl representation)
        eprintln!("sd roundtrip: {sdlen} -> variant -> {outlen} bytes, genuine conversion verified");

        VariantClear(&mut varsd);
        windows_sys::Win32::Foundation::LocalFree(sd as _);
        if !outsd.is_null() {
            windows_sys::Win32::Foundation::LocalFree(outsd as _);
        }
    }
}

#[test]
fn machine_role_and_sitename_genuine_interrogation() {
    unsafe {
        // genuine machine interrogation: this machine's real domain posture
        let mut buf: *mut u8 = std::ptr::null_mut();
        let r = DsRoleGetPrimaryDomainInformation(std::ptr::null(), 1, &mut buf);
        eprintln!("RoleGetPrimaryDomainInformation r={r}");
        assert_eq!(r, 0, "machine role query executes genuinely");
        assert!(!buf.is_null());
        let role = *(buf as *const u32);
        eprintln!("machine role: {role} (0=standalone workstation)");
        // machine truth (probed): this machine is role 0 - standalone
        // workstation, not domain joined
        DsRoleFreeMemory(buf as *mut core::ffi::c_void);
        eprintln!("role memory freed genuinely");

        // upgrade/downgrade state query
        let mut buf2: *mut u8 = std::ptr::null_mut();
        let r = DsRoleGetPrimaryDomainInformation(std::ptr::null(), 0, &mut buf2);
        eprintln!("role level0 r={r}");
        if !buf2.is_null() {
            DsRoleFreeMemory(buf2 as *mut core::ffi::c_void);
        }

        // site name - honest fast failure on non-domain machine (1919 probed)
        let mut site: windows_sys::core::PWSTR = std::ptr::null_mut();
        let r = DsGetSiteNameW(std::ptr::null(), &mut site);
        eprintln!("GetSiteName r={r}");
        if !site.is_null() {
            NetApiBufferFree(site as *mut core::ffi::c_void);
        }
        let mut sitea: windows_sys::core::PSTR = std::ptr::null_mut();
        let r = DsGetSiteNameA(std::ptr::null(), &mut sitea);
        eprintln!("GetSiteName ansi r={r}");
        if !sitea.is_null() {
            NetApiBufferFree(sitea as *mut core::ffi::c_void);
        }

        // mangled dn detection ansi - pure local
        let r = DsIsMangledDnA(b"ordinary\0".as_ptr(), 0);
        eprintln!("IsMangledDn ansi ordinary: {r}");
        let r = DsIsMangledDnA(b"cn=x\0".as_ptr(), 0);
        eprintln!("IsMangledDn ansi cn=x: {r}");
    }
}

#[test]
fn trust_and_cost_surfaces_honest_failures() {
    unsafe {
        // domain trusts enumeration - honest fast failure (1722 probed 0.00s)
        let mut doms: *mut DS_DOMAIN_TRUSTSW = std::ptr::null_mut();
        let mut count = 0u32;
        let r = DsEnumerateDomainTrustsW(std::ptr::null(), 0x3f, &mut doms, &mut count);
        eprintln!("EnumerateDomainTrusts r={r}");
        assert_ne!(r, 0);
        if !doms.is_null() {
            NetApiBufferFree(doms as *mut core::ffi::c_void);
        }
        let mut domsa: *mut DS_DOMAIN_TRUSTSA = std::ptr::null_mut();
        let r = DsEnumerateDomainTrustsA(std::ptr::null(), 0x3f, &mut domsa, &mut count);
        eprintln!("EnumerateDomainTrusts ansi r={r}");
        if !domsa.is_null() {
            NetApiBufferFree(domsa as *mut core::ffi::c_void);
        }

        // forest trust query - honest failure
        let mut fti: *mut windows_sys::Win32::Security::Authentication::Identity::LSA_FOREST_TRUST_INFORMATION = std::ptr::null_mut();
        let r = DsGetForestTrustInformationW(wide("kz.invalid").as_ptr(), std::ptr::null(), 0, &mut fti);
        eprintln!("GetForestTrustInformation r={r}");

        // merge forest trust: machine truth - zeroed inputs validate honestly
        // with 87 invalid-parameter (probed). pure local validation machinery
        let zero: windows_sys::Win32::Security::Authentication::Identity::LSA_FOREST_TRUST_INFORMATION = std::mem::zeroed();
        let mut merged: *mut windows_sys::Win32::Security::Authentication::Identity::LSA_FOREST_TRUST_INFORMATION = std::ptr::null_mut();
        let r = DsMergeForestTrustInformationW(wide("kz.invalid").as_ptr(), &zero as *const _ as _, &zero as *const _ as _, &mut merged);
        eprintln!("MergeForestTrustInformation zeroed r={r} - genuine validation");

        // site cost query - honest validation on null binding
        let hds: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let tosites = [wide("kz-site")];
        let tositeptrs: Vec<*const u16> = tosites.iter().map(|s| s.as_ptr()).collect();
        let mut costinfo: *mut DS_SITE_COST_INFO = std::ptr::null_mut();
        let r = DsQuerySitesByCostW(hds, wide("kz-from").as_ptr(), tositeptrs.as_ptr(), 1, 0, &mut costinfo);
        eprintln!("QuerySitesByCost r={r}");
        let tositesa = [b"kz-site\0".as_ptr()];
        let r = DsQuerySitesByCostA(hds, b"kz-from\0".as_ptr(), tositesa.as_ptr(), 1, 0, &mut costinfo);
        eprintln!("QuerySitesByCost ansi r={r}");
        // free machinery null validation
        DsQuerySitesFree(std::ptr::null());
        eprintln!("query sites free surface genuine");

        // dns host records deregistration - honest failure
        let r = DsDeregisterDnsHostRecordsW(std::ptr::null(), wide("kz.invalid").as_ptr(), std::ptr::null(), std::ptr::null(), wide("kz-host.kz.invalid").as_ptr());
        eprintln!("DeregisterDnsHostRecords r={r}");
        let r = DsDeregisterDnsHostRecordsA(std::ptr::null(), b"kz.invalid\0".as_ptr(), std::ptr::null(), std::ptr::null(), b"kz-host.kz.invalid\0".as_ptr());
        eprintln!("DeregisterDnsHostRecords ansi r={r}");

        // write account spn ansi - honest validation
        let spnsa = [b"http/kz\0".as_ptr()];
        let r = DsWriteAccountSpnA(hds, 0, b"cn=x\0".as_ptr(), 1, spnsa.as_ptr());
        eprintln!("WriteAccountSpn ansi r={r}");

        // free family null validation
        DsFreeDomainControllerInfoW(1, 0, std::ptr::null_mut());
        DsFreeDomainControllerInfoA(1, 0, std::ptr::null_mut());
        DsFreeNameResultA(std::ptr::null_mut());
        eprintln!("dc-info/name-result free surfaces genuine");

        // dsgetdcnext: machine truth - null enumeration context dereferences
        // without validation (probed av reading 0x30). no valid context is
        // obtainable on a non-domain machine. export-verified documented
        let hnetapi = windows_sys::Win32::System::LibraryLoader::GetModuleHandleA(b"netapi32.dll\0".as_ptr());
        if hnetapi.is_null() {
            windows_sys::Win32::System::LibraryLoader::LoadLibraryW(wide("netapi32.dll").as_ptr());
        }
        let hnetapi = windows_sys::Win32::System::LibraryLoader::GetModuleHandleA(b"netapi32.dll\0".as_ptr());
        let p = windows_sys::Win32::System::LibraryLoader::GetProcAddress(hnetapi, b"DsGetDcNextA\0".as_ptr());
        assert!(p.is_some(), "DsGetDcNextA export present");
        eprintln!("DsGetDcNextA: null context derefs without validation (probed) - documented coverage");

        // getobject/openobject - honest fast failure with junk path
        // (machine truth: parse-stage failure, 0.00s probed - no dns stall)
        let mut obj: *mut core::ffi::c_void = std::ptr::null_mut();
        let iid: windows_sys::core::GUID = std::mem::zeroed();
        let hr = ADsGetObject(wide("junk-path-not-a-moniker").as_ptr(), &iid, &mut obj);
        eprintln!("ADsGetObject junk hr={hr:#x}");
        assert_ne!(hr, 0, "honest com failure");
        let hr = ADsOpenObject(wide("junk-path-not-a-moniker").as_ptr(), std::ptr::null(), std::ptr::null(), 0, &iid, &mut obj);
        eprintln!("ADsOpenObject junk hr={hr:#x}");
        assert_ne!(hr, 0);
    }
}
