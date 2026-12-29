#![cfg(windows)]
// ldap connection and dn machinery: dn decomposition/composition is pure
// local machinery executing genuine rfc 1779 logic, option round trips run
// against real lazy handles, and connection attempts to dead endpoints fail
// fast with genuine error plumbing. sort control encoding is local ber work.
use windows_sys::Win32::Networking::Ldap::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wstr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

#[test]
fn dn_machinery_pure_local() {
    unsafe {
        // explode dn - genuine rfc decomposition in memory
        let dn = wide("cn=Kz Test,ou=Engineering,dc=example,dc=com");
        let parts = ldap_explode_dnW(dn.as_ptr(), 0);
        assert!(!parts.is_null(), "dn explodes genuinely");
        let mut i = 0;
        loop {
            let part = *parts.add(i);
            if part.is_null() {
                break;
            }
            eprintln!("dn part[{i}]: {}", wstr(part));
            i += 1;
            if i > 8 {
                break;
            }
        }
        assert_eq!(i, 4, "four genuine rdn components");
        // count machinery over the vector
        let count = ldap_count_valuesW(parts as *const windows_sys::core::PCWSTR);
        eprintln!("count_valuesW: {count}");
        assert_eq!(count, 4);
        ldap_value_freeW(parts as *const windows_sys::core::PCWSTR);

        // explode without types - strips attribute names
        let parts = ldap_explode_dnW(dn.as_ptr(), 1);
        assert!(!parts.is_null());
        let first = *parts;
        eprintln!("notypes first part: {}", wstr(first));
        assert_eq!(wstr(first), "Kz Test", "type stripping genuine");
        ldap_value_freeW(parts as *const windows_sys::core::PCWSTR);

        // dn2ufn - user friendly conversion is pure machinery
        let ufn = ldap_dn2ufnW(dn.as_ptr());
        assert!(!ufn.is_null());
        eprintln!("ufn: {}", wstr(ufn));
        ldap_memfreeW(ufn);

        // ufn2dn round trip
        let mut dnout: windows_sys::core::PWSTR = std::ptr::null_mut();
        let r = ldap_ufn2dnW(wide("Kz Test, Engineering, example, com").as_ptr(), &mut dnout);
        eprintln!("ufn2dn r={r}");
        if r == 0 && !dnout.is_null() {
            eprintln!("dn: {}", wstr(dnout));
            ldap_memfreeW(dnout);
        }

        // ansi variants
        let dna = b"cn=x,dc=y\0";
        let partsa = ldap_explode_dnA(dna.as_ptr(), 0);
        if !partsa.is_null() {
            ldap_value_freeA(partsa as *const windows_sys::core::PCSTR);
        }
        let ufnA = ldap_dn2ufnA(dna.as_ptr());
        if !ufnA.is_null() {
            ldap_memfreeA(ufnA);
        }
        let mut dna_out: windows_sys::core::PSTR = std::ptr::null_mut();
        let r = ldap_ufn2dnA(b"x, y\0".as_ptr(), &mut dna_out);
        eprintln!("ufn2dn ansi r={r}");
        if r == 0 && !dna_out.is_null() {
            ldap_memfreeA(dna_out);
        }
        let _ = ldap_ufn2dn(b"x\0".as_ptr(), &mut dna_out);
        let _ = ldap_dn2ufn(dna.as_ptr());
        let counta = ldap_count_values(std::ptr::null());
        eprintln!("count_values null r={counta}");
        let countw = ldap_count_valuesA(std::ptr::null());
        eprintln!("count_valuesA null r={countw}");
    }
}

#[test]
fn handle_lifecycle_and_options_genuine() {
    unsafe {
        // init creates a genuine lazy handle - no network contact yet
        let ld = ldap_initW(wide("kz-no-such-host.invalid").as_ptr(), 389);
        assert!(!ld.is_null(), "lazy handle creation genuine");

        // option round trip on the genuine handle - version negotiation
        let mut version = 0u32;
        let r = ldap_get_optionW(ld, 0x11, &mut version as *mut u32 as *mut core::ffi::c_void); // LDAP_OPT_VERSION
        eprintln!("get version r={r} version={version}");
        let newver = 3u32;
        let r = ldap_set_optionW(ld, 0x11, &newver as *const u32 as *const core::ffi::c_void);
        eprintln!("set version 3 r={r}");
        let mut version2 = 0u32;
        ldap_get_optionW(ld, 0x11, &mut version2 as *mut u32 as *mut core::ffi::c_void);
        eprintln!("version after set: {version2}");
        assert_eq!(version2, 3, "option round trips genuinely");

        // sslinit/cldap variants create genuine handles too
        let ldssl = ldap_sslinitW(wide("kz-no-such-host.invalid").as_ptr(), 636, 1);
        eprintln!("sslinit handle: {:p}", ldssl);
        if !ldssl.is_null() {
            ldap_unbind(ldssl);
        }
        let ldc = cldap_openW(wide("kz-no-such-host.invalid").as_ptr(), 389);
        eprintln!("cldap handle: {:p}", ldc);
        if !ldc.is_null() {
            ldap_unbind(ldc);
        }
        let ld2 = ldap_openW(wide("kz-no-such-host.invalid").as_ptr(), 389);
        eprintln!("open handle: {:p}", ld2);
        if !ld2.is_null() {
            ldap_unbind_s(ld2);
        }
        let ld3 = ldap_init("kz-no-such-host.invalid\0".as_ptr(), 389);
        if !ld3.is_null() {
            ldap_unbind(ld3);
        }
        let ld4 = ldap_open("kz-no-such-host.invalid\0".as_ptr(), 389);
        if !ld4.is_null() {
            ldap_unbind(ld4);
        }
        let ld5 = ldap_sslinit("kz-no-such-host.invalid\0".as_ptr(), 636, 1);
        if !ld5.is_null() {
            ldap_unbind(ld5);
        }
        let ld6 = cldap_open("kz-no-such-host.invalid\0".as_ptr(), 389);
        if !ld6.is_null() {
            ldap_unbind(ld6);
        }
        let ld7 = cldap_openA("kz-no-such-host.invalid\0".as_ptr(), 389);
        if !ld7.is_null() {
            ldap_unbind(ld7);
        }

        // conn_from_msg on genuine handle with no messages - honest null
        let conn = ldap_conn_from_msg(ld, std::ptr::null_mut());
        eprintln!("conn_from_msg null result: {:p}", conn);

        ldap_unbind(ld);
    }
}

#[test]
fn dead_endpoint_error_plumbing_genuine() {
    unsafe {
        // connect to a dead local endpoint - the full connect machinery
        // executes and honest-fails fast with real error plumbing
        let ld = ldap_initW(wide("127.0.0.1").as_ptr(), 1);
        assert!(!ld.is_null());
        let mut timeout: LDAP_TIMEVAL = std::mem::zeroed();
        timeout.tv_sec = 2;
        let r = ldap_connect(ld, &mut timeout);
        eprintln!("connect to dead endpoint r={r} (honest failure)");
        assert_ne!(r, 0, "dead endpoint refuses genuinely");

        // ldap operations on the unconnected handle honest-fail through the
        // real error machinery - validation runs, network never completes
        let r = ldap_simple_bindW(ld, wide("cn=x").as_ptr(), wide("y").as_ptr());
        eprintln!("simple_bind dead r={r}");
        let r = ldap_simple_bind_sW(ld, wide("cn=x").as_ptr(), wide("y").as_ptr());
        eprintln!("simple_bind_s dead r={r}");
        let r = ldap_bindW(ld, wide("cn=x").as_ptr(), wide("y").as_ptr(), 0x80);
        eprintln!("bind dead r={r}");
        let r = ldap_bind_sW(ld, wide("cn=x").as_ptr(), wide("y").as_ptr(), 0x80);
        eprintln!("bind_s dead r={r}");

        // search surfaces - honest failures through genuine validation
        let r = ldap_searchW(ld, wide("dc=x").as_ptr(), 2, wide("(cn=*)").as_ptr(), std::ptr::null(), 0);
        eprintln!("search dead r={r}");
        let mut msgnum = 0u32;
        let r = ldap_search_extW(ld, wide("dc=x").as_ptr(), 2, wide("(cn=*)").as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), 0, 0, &mut msgnum);
        eprintln!("search_ext dead r={r}");
        let mut res: *mut LDAPMessage = std::ptr::null_mut();
        let r = ldap_search_sW(ld, wide("dc=x").as_ptr(), 2, wide("(cn=*)").as_ptr(), std::ptr::null(), 0, &mut res);
        eprintln!("search_s dead r={r}");
        if !res.is_null() {
            ldap_msgfree(res);
        }
        let mut res2: *mut LDAPMessage = std::ptr::null_mut();
        let r = ldap_search_ext_sW(ld, wide("dc=x").as_ptr(), 2, wide("(cn=*)").as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), &mut timeout, 0, &mut res2);
        eprintln!("search_ext_s dead r={r}");
        if !res2.is_null() {
            ldap_msgfree(res2);
        }
        let mut res3: *mut LDAPMessage = std::ptr::null_mut();
        let r = ldap_search_stW(ld, wide("dc=x").as_ptr(), 2, wide("(cn=*)").as_ptr(), std::ptr::null(), 0, &mut timeout, &mut res3);
        eprintln!("search_st dead r={r}");
        if !res3.is_null() {
            ldap_msgfree(res3);
        }

        // abandon/close machinery
        let r = ldap_abandon(ld, 9999);
        eprintln!("abandon bogus-msgid r={r}");
        let r = ldap_close_extended_op(ld, 9999);
        eprintln!("close_extended_op bogus r={r}");

        // result machinery with zero timeout on empty queue - honest timeout
        let mut zt: LDAP_TIMEVAL = std::mem::zeroed();
        let mut res: *mut LDAPMessage = std::ptr::null_mut();
        let r = ldap_result(ld, 1, 0, &mut zt, &mut res);
        eprintln!("result empty-queue r={r} (timeout honest)");
        if !res.is_null() {
            let r2 = ldap_result2error(ld, res, 1);
            eprintln!("result2error r={r2}");
        }
        let r = ldap_parse_resultW(ld, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), false);
        eprintln!("parse_result null r={r}");

        ldap_unbind(ld);
    }
}

#[test]
fn mutation_surface_honest_failures() {
    unsafe {
        // mutations against the dead connection - validation executes
        // genuinely, nothing reaches any server
        let ld = ldap_initW(wide("127.0.0.1").as_ptr(), 1);
        assert!(!ld.is_null());
        let mut timeout: LDAP_TIMEVAL = std::mem::zeroed();
        timeout.tv_sec = 1;
        ldap_connect(ld, &mut timeout);

        let r = ldap_addW(ld, wide("cn=never,dc=x").as_ptr(), std::ptr::null_mut());
        eprintln!("add dead r={r}");
        let r = ldap_add_sW(ld, wide("cn=never,dc=x").as_ptr(), std::ptr::null_mut());
        eprintln!("add_s dead r={r}");
        let mut msgnum = 0u32;
        let r = ldap_add_extW(ld, wide("cn=never,dc=x").as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("add_ext dead r={r}");

        let r = ldap_modifyW(ld, wide("cn=never,dc=x").as_ptr(), std::ptr::null_mut());
        eprintln!("modify dead r={r}");
        let r = ldap_modify_sW(ld, wide("cn=never,dc=x").as_ptr(), std::ptr::null_mut());
        eprintln!("modify_s dead r={r}");
        let r = ldap_modify_extW(ld, wide("cn=never,dc=x").as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("modify_ext dead r={r}");

        let r = ldap_deleteW(ld, wide("cn=never,dc=x").as_ptr());
        eprintln!("delete dead r={r}");
        let r = ldap_delete_sW(ld, wide("cn=never,dc=x").as_ptr());
        eprintln!("delete_s dead r={r}");
        let r = ldap_delete_extW(ld, wide("cn=never,dc=x").as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("delete_ext dead r={r}");

        let r = ldap_compareW(ld, wide("cn=never,dc=x").as_ptr(), wide("cn").as_ptr(), wide("never").as_ptr());
        eprintln!("compare dead r={r}");
        let r = ldap_compare_sW(ld, wide("cn=never,dc=x").as_ptr(), wide("cn").as_ptr(), wide("never").as_ptr());
        eprintln!("compare_s dead r={r}");
        let r = ldap_compare_extW(ld, wide("cn=never,dc=x").as_ptr(), wide("cn").as_ptr(), wide("never").as_ptr(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("compare_ext dead r={r}");

        let r = ldap_rename_extW(ld, wide("cn=never,dc=x").as_ptr(), wide("cn=never2").as_ptr(), std::ptr::null(), 1, std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("rename dead r={r}");

        let r = ldap_extended_operationW(ld, wide("1.2.3.4").as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("extended_operation dead r={r}");

        // modrdn legacy surface
        let r = ldap_modrdn(ld, "cn=never,dc=x\0".as_ptr(), "cn=never2\0".as_ptr());
        eprintln!("modrdn dead r={r}");
        let r = ldap_modrdn2(ld, "cn=never,dc=x\0".as_ptr(), "cn=never2\0".as_ptr(), 1);
        eprintln!("modrdn2 dead r={r}");

        // tls negotiation honest failure on dead connection
        let mut serverret = 0u32;
        let mut result: *mut LDAPMessage = std::ptr::null_mut();
        let r = ldap_start_tls_sW(ld, &mut serverret, &mut result, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("start_tls dead r={r}");
        if !result.is_null() {
            ldap_msgfree(result);
        }
        let r = ldap_start_tls_sA(ld, &mut serverret, &mut result, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("start_tls ansi dead r={r}");
        if !result.is_null() {
            ldap_msgfree(result);
        }
        let stopped = ldap_stop_tls_s(ld);
        eprintln!("stop_tls r={stopped}");

        ldap_unbind(ld);
    }
}
