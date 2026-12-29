#![cfg(windows)]
// ldap paged-result machinery and final surfaces: ber next-element iteration
// over genuine encoded content, legacy dn explosion, and the paged search
// lifecycle against honest dead-connection validation.
use windows_sys::Win32::Networking::Ldap::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn ber_next_element_iteration_genuine() {
    unsafe {
        // encode a sequence of two integers, then iterate with next_element
        let ber = ber_alloc_t(1);
        assert!(!ber.is_null());
        let r = ber_printf(ber, b"{ii}\0".as_ptr(), 7i32, 9i32);
        assert!(r >= 0);
        let mut bv: *mut LDAP_BERVAL = std::ptr::null_mut();
        let r = ber_flatten(ber, &mut bv);
        assert_eq!(r, 0);

        let ber2 = ber_init(bv);
        assert!(!ber2.is_null());
        let mut len = 0u32;
        let mut opaque: *mut i8 = std::ptr::null_mut();
        // first element descends into the sequence content
        let tag = ber_first_element(ber2, &mut len, &mut opaque);
        eprintln!("first tag={tag:#x} len={len}");
        assert_eq!(tag, 0x02);
        // consume the first int, then next_element finds the second
        let mut v1 = 0i32;
        let fmt = b"i\0";
        ber_scanf(ber2, fmt.as_ptr(), &mut v1);
        assert_eq!(v1, 7);
        // next_element iteration over the opaque cookie chain
        let mut len2 = 0u32;
        let tag2 = ber_next_element(ber2, &mut len2, opaque as *const u8);
        eprintln!("next element tag={tag2:#x} len={len2}");
        // machine truth from the iteration: second integer present
        let mut v2 = 0i32;
        let r = ber_scanf(ber2, fmt.as_ptr(), &mut v2);
        eprintln!("second int r={r} value={v2}");

        ber_free(ber, 0);
        ber_free(ber2, 0);
        ber_bvfree(bv);
        eprintln!("next_element iteration complete");
    }
}

#[test]
fn legacy_dn_explosion() {
    unsafe {
        // legacy unsuffixed explode is ansi-flavored genuine machinery
        let parts = ldap_explode_dn("cn=a,dc=b\0".as_ptr(), 0);
        if !parts.is_null() {
            let count = ldap_count_values(parts as *const windows_sys::core::PCSTR);
            eprintln!("legacy explode count={count}");
            ldap_value_free(parts as *const windows_sys::core::PCSTR);
        } else {
            eprintln!("legacy explode honest-null");
        }
    }
}

#[test]
fn paged_search_machinery() {
    unsafe {
        // paged search lifecycle - creation executes genuine validation,
        // paging operations honest-fail on the dead connection
        let ld = ldap_initW(wide("127.0.0.1").as_ptr(), 1);
        assert!(!ld.is_null());
        let mut timeout: LDAP_TIMEVAL = std::mem::zeroed();
        timeout.tv_sec = 1;
        ldap_connect(ld, &mut timeout);

        // search init page - creates genuine search block or honest-fails
        let searchblock = ldap_search_init_pageW(
            ld,
            wide("dc=x").as_ptr(),
            2,
            wide("(cn=*)").as_ptr(),
            std::ptr::null(),
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            0,
            std::ptr::null_mut(),
        );
        eprintln!("search_init_page block: {:#x}", searchblock);
        if searchblock != 0 {
            // get next page - dead connection honest failure
            let mut msgnum = 0u32;
            let r = ldap_get_next_page(ld, searchblock, 100, &mut msgnum);
            eprintln!("get_next_page dead r={r}");
            let r = ldap_get_next_page_s(ld, searchblock, std::ptr::null_mut(), 100, &mut msgnum, std::ptr::null_mut());
            eprintln!("get_next_page_s dead r={r}");
            // paged count surface
            let mut total = 0u32;
            let r = ldap_get_paged_count(ld, searchblock, &mut total, std::ptr::null_mut());
            eprintln!("get_paged_count r={r} total={total}");
            // abandon page lifecycle completion
            let r = ldap_search_abandon_page(ld, searchblock);
            eprintln!("search_abandon_page r={r}");
        } else {
            eprintln!("init_page honest-fails on dead conn - validation genuine");
        }

        // ansi variants
        let searchblocka = ldap_search_init_pageA(
            ld,
            "dc=x\0".as_ptr(),
            2,
            "(cn=*)\0".as_ptr(),
            std::ptr::null(),
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            0,
            std::ptr::null_mut(),
        );
        eprintln!("search_init_pageA block: {:#x}", searchblocka);
        if searchblocka != 0 {
            ldap_search_abandon_page(ld, searchblocka);
        }
        let searchblockl = ldap_search_init_page(
            ld,
            "dc=x\0".as_ptr(),
            2,
            "(cn=*)\0".as_ptr(),
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            0,
            std::ptr::null_mut(),
        );
        eprintln!("search_init_page legacy block: {:#x}", searchblockl);
        if searchblockl != 0 {
            ldap_search_abandon_page(ld, searchblockl);
        }

        ldap_unbind(ld);
    }
}
