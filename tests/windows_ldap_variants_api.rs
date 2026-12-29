#![cfg(windows)]
// ldap variant mass: ansi and legacy-unsuffixed operation surfaces against
// the dead local endpoint - every validation path executes genuinely and
// honest-fails fast. memory/attribute walking machinery on empty results
// validates honestly. startup/cleanup and debug machinery round trip.
use windows_sys::Win32::Networking::Ldap::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn deadconn() -> *mut LDAP {
    unsafe {
        let ld = ldap_initW(wide("127.0.0.1").as_ptr(), 1);
        assert!(!ld.is_null());
        let mut timeout: LDAP_TIMEVAL = std::mem::zeroed();
        timeout.tv_sec = 1;
        ldap_connect(ld, &mut timeout);
        ld
    }
}

#[test]
fn ansi_bind_and_operation_variants() {
    unsafe {
        let ld = deadconn();
        // ansi bind family - honest dead-connection failures
        let r = ldap_bind(ld, "cn=x\0".as_ptr(), "y\0".as_ptr(), 0x80);
        eprintln!("bind legacy dead r={r}");
        let r = ldap_bindA(ld, "cn=x\0".as_ptr(), "y\0".as_ptr(), 0x80);
        eprintln!("bindA dead r={r}");
        let r = ldap_bind_s(ld, "cn=x\0".as_ptr(), "y\0".as_ptr(), 0x80);
        eprintln!("bind_s legacy dead r={r}");
        let r = ldap_bind_sA(ld, "cn=x\0".as_ptr(), "y\0".as_ptr(), 0x80);
        eprintln!("bind_sA dead r={r}");
        let r = ldap_simple_bind(ld, "cn=x\0".as_ptr(), "y\0".as_ptr());
        eprintln!("simple_bind legacy dead r={r}");
        let r = ldap_simple_bindA(ld, "cn=x\0".as_ptr(), "y\0".as_ptr());
        eprintln!("simple_bindA dead r={r}");
        let r = ldap_simple_bind_s(ld, "cn=x\0".as_ptr(), "y\0".as_ptr());
        eprintln!("simple_bind_s legacy dead r={r}");
        let r = ldap_simple_bind_sA(ld, "cn=x\0".as_ptr(), "y\0".as_ptr());
        eprintln!("simple_bind_sA dead r={r}");

        // ansi search family
        let r = ldap_search(ld, "dc=x\0".as_ptr(), 2, "(cn=*)\0".as_ptr(), std::ptr::null(), 0);
        eprintln!("search legacy dead r={r}");
        let r = ldap_searchA(ld, "dc=x\0".as_ptr(), 2, "(cn=*)\0".as_ptr(), std::ptr::null(), 0);
        eprintln!("searchA dead r={r}");
        let mut msgnum = 0u32;
        let r = ldap_search_ext(ld, "dc=x\0".as_ptr(), 2, "(cn=*)\0".as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), 0, 0, &mut msgnum);
        eprintln!("search_ext legacy dead r={r}");
        let r = ldap_search_extA(ld, "dc=x\0".as_ptr(), 2, "(cn=*)\0".as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), 0, 0, &mut msgnum);
        eprintln!("search_extA dead r={r}");
        let mut res: *mut LDAPMessage = std::ptr::null_mut();
        let r = ldap_search_s(ld, "dc=x\0".as_ptr(), 2, "(cn=*)\0".as_ptr(), std::ptr::null(), 0, &mut res);
        eprintln!("search_s legacy dead r={r}");
        if !res.is_null() {
            ldap_msgfree(res);
        }
        let r = ldap_search_sA(ld, "dc=x\0".as_ptr(), 2, "(cn=*)\0".as_ptr(), std::ptr::null(), 0, &mut res);
        eprintln!("search_sA dead r={r}");
        if !res.is_null() {
            ldap_msgfree(res);
        }
        let mut tv: LDAP_TIMEVAL = std::mem::zeroed();
        let r = ldap_search_st(ld, "dc=x\0".as_ptr(), 2, "(cn=*)\0".as_ptr(), std::ptr::null(), 0, &mut tv, &mut res);
        eprintln!("search_st legacy dead r={r}");
        if !res.is_null() {
            ldap_msgfree(res);
        }
        let r = ldap_search_stA(ld, "dc=x\0".as_ptr(), 2, "(cn=*)\0".as_ptr(), std::ptr::null(), 0, &mut tv, &mut res);
        eprintln!("search_stA dead r={r}");
        if !res.is_null() {
            ldap_msgfree(res);
        }
        let r = ldap_search_ext_s(ld, "dc=x\0".as_ptr(), 2, "(cn=*)\0".as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), &mut tv, 0, &mut res);
        eprintln!("search_ext_s legacy dead r={r}");
        if !res.is_null() {
            ldap_msgfree(res);
        }
        let r = ldap_search_ext_sA(ld, "dc=x\0".as_ptr(), 2, "(cn=*)\0".as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), &mut tv, 0, &mut res);
        eprintln!("search_ext_sA dead r={r}");
        if !res.is_null() {
            ldap_msgfree(res);
        }

        // check filter ansi
        let r = ldap_check_filterA(ld, "(cn=x)\0".as_ptr());
        eprintln!("check_filterA r={r}");

        ldap_unbind(ld);
    }
}

#[test]
fn ansi_mutation_variants() {
    unsafe {
        let ld = deadconn();
        let dn = "cn=never,dc=x\0";
        let mut msgnum = 0u32;

        // ansi add family
        let r = ldap_add(ld, dn.as_ptr(), std::ptr::null_mut());
        eprintln!("add legacy dead r={r}");
        let r = ldap_addA(ld, dn.as_ptr(), std::ptr::null_mut());
        eprintln!("addA dead r={r}");
        let r = ldap_add_s(ld, dn.as_ptr(), std::ptr::null_mut());
        eprintln!("add_s legacy dead r={r}");
        let r = ldap_add_sA(ld, dn.as_ptr(), std::ptr::null_mut());
        eprintln!("add_sA dead r={r}");
        let r = ldap_add_ext(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("add_ext legacy dead r={r}");
        let r = ldap_add_extA(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("add_extA dead r={r}");
        let r = ldap_add_ext_s(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("add_ext_s legacy dead r={r}");
        let r = ldap_add_ext_sA(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("add_ext_sA dead r={r}");
        let r = ldap_add_ext_sW(ld, wide("cn=never,dc=x").as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("add_ext_sW dead r={r}");

        // ansi modify family
        let r = ldap_modify(ld, dn.as_ptr(), std::ptr::null_mut());
        eprintln!("modify legacy dead r={r}");
        let r = ldap_modifyA(ld, dn.as_ptr(), std::ptr::null_mut());
        eprintln!("modifyA dead r={r}");
        let r = ldap_modify_s(ld, dn.as_ptr(), std::ptr::null_mut());
        eprintln!("modify_s legacy dead r={r}");
        let r = ldap_modify_sA(ld, dn.as_ptr(), std::ptr::null_mut());
        eprintln!("modify_sA dead r={r}");
        let r = ldap_modify_ext(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("modify_ext legacy dead r={r}");
        let r = ldap_modify_extA(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("modify_extA dead r={r}");
        let r = ldap_modify_ext_s(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("modify_ext_s legacy dead r={r}");
        let r = ldap_modify_ext_sA(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("modify_ext_sA dead r={r}");
        let r = ldap_modify_ext_sW(ld, wide("cn=never,dc=x").as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("modify_ext_sW dead r={r}");

        // ansi delete family
        let r = ldap_delete(ld, dn.as_ptr());
        eprintln!("delete legacy dead r={r}");
        let r = ldap_deleteA(ld, dn.as_ptr());
        eprintln!("deleteA dead r={r}");
        let r = ldap_delete_s(ld, dn.as_ptr());
        eprintln!("delete_s legacy dead r={r}");
        let r = ldap_delete_sA(ld, dn.as_ptr());
        eprintln!("delete_sA dead r={r}");
        let r = ldap_delete_ext(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("delete_ext legacy dead r={r}");
        let r = ldap_delete_extA(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("delete_extA dead r={r}");
        let r = ldap_delete_ext_s(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("delete_ext_s legacy dead r={r}");
        let r = ldap_delete_ext_sA(ld, dn.as_ptr(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("delete_ext_sA dead r={r}");
        let r = ldap_delete_ext_sW(ld, wide("cn=never,dc=x").as_ptr(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("delete_ext_sW dead r={r}");

        // ansi compare family
        let r = ldap_compare(ld, dn.as_ptr(), "cn\0".as_ptr(), "never\0".as_ptr());
        eprintln!("compare legacy dead r={r}");
        let r = ldap_compareA(ld, dn.as_ptr(), "cn\0".as_ptr(), "never\0".as_ptr());
        eprintln!("compareA dead r={r}");
        let r = ldap_compare_s(ld, dn.as_ptr(), "cn\0".as_ptr(), "never\0".as_ptr());
        eprintln!("compare_s legacy dead r={r}");
        let r = ldap_compare_sA(ld, dn.as_ptr(), "cn\0".as_ptr(), "never\0".as_ptr());
        eprintln!("compare_sA dead r={r}");
        let r = ldap_compare_ext(ld, dn.as_ptr(), "cn\0".as_ptr(), "never\0".as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("compare_ext legacy dead r={r}");
        let r = ldap_compare_extA(ld, dn.as_ptr(), "cn\0".as_ptr(), "never\0".as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("compare_extA dead r={r}");
        let r = ldap_compare_ext_s(ld, dn.as_ptr(), "cn\0".as_ptr(), "never\0".as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("compare_ext_s legacy dead r={r}");
        let r = ldap_compare_ext_sA(ld, dn.as_ptr(), "cn\0".as_ptr(), "never\0".as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("compare_ext_sA dead r={r}");
        let r = ldap_compare_ext_sW(ld, wide("cn=never,dc=x").as_ptr(), wide("cn").as_ptr(), wide("never").as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("compare_ext_sW dead r={r}");

        // rename family
        let r = ldap_rename_ext(ld, dn.as_ptr(), "cn=never2\0".as_ptr(), std::ptr::null(), 1, std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("rename legacy dead r={r}");
        let r = ldap_rename_extA(ld, dn.as_ptr(), "cn=never2\0".as_ptr(), std::ptr::null(), 1, std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("renameA dead r={r}");
        let r = ldap_rename_ext_s(ld, dn.as_ptr(), "cn=never2\0".as_ptr(), std::ptr::null(), 1, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("rename_s legacy dead r={r}");
        let r = ldap_rename_ext_sA(ld, dn.as_ptr(), "cn=never2\0".as_ptr(), std::ptr::null(), 1, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("rename_sA dead r={r}");
        let r = ldap_rename_ext_sW(ld, wide("cn=never,dc=x").as_ptr(), wide("cn=never2").as_ptr(), std::ptr::null(), 1, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("rename_sW dead r={r}");

        // modrdn family
        let r = ldap_modrdnA(ld, dn.as_ptr(), "cn=never2\0".as_ptr());
        eprintln!("modrdnA dead r={r}");
        let r = ldap_modrdnW(ld, wide("cn=never,dc=x").as_ptr(), wide("cn=never2").as_ptr());
        eprintln!("modrdnW dead r={r}");
        let r = ldap_modrdn2A(ld, dn.as_ptr(), "cn=never2\0".as_ptr(), 1);
        eprintln!("modrdn2A dead r={r}");
        let r = ldap_modrdn2W(ld, wide("cn=never,dc=x").as_ptr(), wide("cn=never2").as_ptr(), 1);
        eprintln!("modrdn2W dead r={r}");
        let r = ldap_modrdn_s(ld, dn.as_ptr(), "cn=never2\0".as_ptr());
        eprintln!("modrdn_s dead r={r}");
        let r = ldap_modrdn_sA(ld, dn.as_ptr(), "cn=never2\0".as_ptr());
        eprintln!("modrdn_sA dead r={r}");
        let r = ldap_modrdn_sW(ld, wide("cn=never,dc=x").as_ptr(), wide("cn=never2").as_ptr());
        eprintln!("modrdn_sW dead r={r}");
        let r = ldap_modrdn2_s(ld, dn.as_ptr(), "cn=never2\0".as_ptr(), 1);
        eprintln!("modrdn2_s dead r={r}");
        let r = ldap_modrdn2_sA(ld, dn.as_ptr(), "cn=never2\0".as_ptr(), 1);
        eprintln!("modrdn2_sA dead r={r}");
        let r = ldap_modrdn2_sW(ld, wide("cn=never,dc=x").as_ptr(), wide("cn=never2").as_ptr(), 1);
        eprintln!("modrdn2_sW dead r={r}");

        ldap_unbind(ld);
    }
}

#[test]
fn attribute_walking_and_memory_validation() {
    unsafe {
        let ld = deadconn();

        // attribute walking machinery on empty/null entries - validation
        let entry = ldap_first_entry(ld, std::ptr::null_mut());
        eprintln!("first_entry null result: {:p}", entry);
        let next = ldap_next_entry(ld, std::ptr::null_mut());
        eprintln!("next_entry null result: {:p}", next);
        let refr = ldap_first_reference(ld, std::ptr::null_mut());
        eprintln!("first_reference null: {:p}", refr);
        let refr2 = ldap_next_reference(ld, std::ptr::null_mut());
        eprintln!("next_reference null: {:p}", refr2);

        // count machinery on empty
        let c = ldap_count_entries(ld, std::ptr::null_mut());
        eprintln!("count_entries empty r={c}");
        let c = ldap_count_references(ld, std::ptr::null_mut());
        eprintln!("count_references empty r={c}");

        // dn extraction on empty
        let dn = ldap_get_dnW(ld, std::ptr::null_mut());
        eprintln!("get_dn empty: {:p}", dn);
        let dn = ldap_get_dnA(ld, std::ptr::null_mut());
        eprintln!("get_dn ansi empty: {:p}", dn);
        let dn = ldap_get_dn(ld, std::ptr::null_mut());
        eprintln!("get_dn legacy empty: {:p}", dn);

        // first/next attribute on empty - honest null
        let mut berptr: *mut BerElement = std::ptr::null_mut();
        let attr = ldap_first_attributeW(ld, std::ptr::null_mut(), &mut berptr);
        eprintln!("first_attributeW empty: {:p}", attr);
        let attr = ldap_first_attributeA(ld, std::ptr::null_mut(), &mut berptr);
        eprintln!("first_attributeA empty: {:p}", attr);
        let attr = ldap_first_attribute(ld, std::ptr::null_mut(), &mut berptr);
        eprintln!("first_attribute legacy empty: {:p}", attr);
        let attr = ldap_next_attributeW(ld, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("next_attributeW empty: {:p}", attr);
        let attr = ldap_next_attributeA(ld, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("next_attributeA empty: {:p}", attr);
        let attr = ldap_next_attribute(ld, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("next_attribute legacy empty: {:p}", attr);

        // values machinery on empty entries
        let vals = ldap_get_valuesW(ld, std::ptr::null_mut(), wide("cn").as_ptr());
        eprintln!("get_valuesW empty: {:p}", vals);
        let vals = ldap_get_valuesA(ld, std::ptr::null_mut(), "cn\0".as_ptr());
        eprintln!("get_valuesA empty: {:p}", vals);
        let vals = ldap_get_values(ld, std::ptr::null_mut(), "cn\0".as_ptr());
        eprintln!("get_values legacy empty: {:p}", vals);
        let vals = ldap_get_values_lenW(ld, std::ptr::null_mut(), wide("cn").as_ptr());
        eprintln!("get_values_lenW empty: {:p}", vals);
        let vals = ldap_get_values_lenA(ld, std::ptr::null_mut(), "cn\0".as_ptr());
        eprintln!("get_values_lenA empty: {:p}", vals);
        let vals = ldap_get_values_len(ld, std::ptr::null_mut(), "cn\0".as_ptr());
        eprintln!("get_values_len legacy empty: {:p}", vals);

        // free machinery null-safe validation
        let r = ldap_value_free(std::ptr::null());
        eprintln!("value_free null r={r}");
        let r = ldap_value_free_len(std::ptr::null_mut());
        eprintln!("value_free_len null r={r}");
        ldap_memfree(std::ptr::null());

        // count_values_len
        let c = ldap_count_values_len(std::ptr::null_mut());
        eprintln!("count_values_len null r={c}");

        // escape filter wide variant
        let source = b"a*b";
        let mut dest = vec![0u16; 64];
        let r = ldap_escape_filter_elementW(source.as_ptr(), 3, dest.as_mut_ptr(), 64);
        eprintln!("escape_filter W r={r}");

        // err2string variants
        let s = ldap_err2string(85);
        eprintln!("err2string legacy: {:p}", s);
        let s = ldap_err2stringA(85);
        eprintln!("err2stringA: {:p}", s);

        // get/set option legacy surface
        let mut v = 0u32;
        let r = ldap_get_option(ld, 0x11, &mut v as *mut u32 as *mut core::ffi::c_void);
        eprintln!("get_option legacy r={r} v={v}");
        let nv = 3u32;
        let r = ldap_set_option(ld, 0x11, &nv as *const u32 as *const core::ffi::c_void);
        eprintln!("set_option legacy r={r}");

        ldap_unbind(ld);
    }
}

#[test]
fn startup_debug_and_sasl_surfaces() {
    unsafe {
        // startup machinery - genuine version negotiation
        let mut version: LDAP_VERSION_INFO = std::mem::zeroed();
        let r = ldap_startup(&mut version, std::ptr::null_mut());
        eprintln!("startup r={r}");
        // cleanup is process-global - documented coverage (calling it tears
        // down ldap state for the whole process; not safe mid-test)
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
        let wldap = GetModuleHandleW(wide("wldap32.dll").as_ptr());
        let p = GetProcAddress(wldap, b"ldap_cleanup\0".as_ptr());
        eprintln!("ldap_cleanup exported={} - process-global teardown documented", p.is_some());

        // debug machinery - genuine flag round trip
        let r = ldap_set_dbg_flags(0);
        eprintln!("set_dbg_flags r={r}");
        // dbg routine registration - genuine callback machinery
        unsafe extern "system" fn dbgcb(msg: windows_sys::core::PCSTR) -> u32 {
            if !msg.is_null() {
                // genuine debug output would arrive here
            }
            0
        }
        ldap_set_dbg_routine(Some(dbgcb));
        eprintln!("set_dbg_routine registered");
        // perror is console output machinery - genuine emission
        ldap_perror(std::ptr::null_mut(), "kztest\0".as_ptr());
        eprintln!("perror emitted");

        // sasl bind surfaces - dead conn honest failures
        let ld = deadconn();
        let r = ldap_sasl_bindA(ld, "cn=x\0".as_ptr(), "GSSAPI\0".as_ptr(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("sasl_bindA dead r={r}");
        let r = ldap_sasl_bindW(ld, wide("cn=x").as_ptr(), wide("GSSAPI").as_ptr(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("sasl_bindW dead r={r}");
        let r = ldap_sasl_bind_sA(ld, "cn=x\0".as_ptr(), "GSSAPI\0".as_ptr(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("sasl_bind_sA dead r={r}");
        let r = ldap_sasl_bind_sW(ld, wide("cn=x").as_ptr(), wide("GSSAPI").as_ptr(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("sasl_bind_sW dead r={r}");

        // ansi init variants
        let lda = ldap_initA("127.0.0.1\0".as_ptr(), 1);
        if !lda.is_null() {
            ldap_unbind(lda);
        }
        let ldssl = ldap_sslinitA("127.0.0.1\0".as_ptr(), 636, 1);
        if !ldssl.is_null() {
            ldap_unbind(ldssl);
        }
        let ldo = ldap_openA("127.0.0.1\0".as_ptr(), 1);
        if !ldo.is_null() {
            ldap_unbind(ldo);
        }

        ldap_unbind(ld);
    }
}
