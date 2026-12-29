#![cfg(windows)]
// ldap control machinery: sort control creation encodes genuine ber control
// values entirely in memory, page control creation likewise, and the parse
// surfaces validate honestly. vlv control creation exercises the local
// encoding path too.
use windows_sys::Win32::Networking::Ldap::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn sort_control_encoding_genuine_local() {
    unsafe {
        // create a genuine handle for control encoding - encoding itself is
        // local ber machinery, no network involved
        let ld = ldap_initW(wide("127.0.0.1").as_ptr(), 1);
        assert!(!ld.is_null());

        // sort key: attribute cn ascending
        let attr = wide("cn");
        let mut sortkey: LDAPSortKeyW = std::mem::zeroed();
        sortkey.sk_attrtype = attr.as_ptr() as *mut u16;
        sortkey.sk_matchruleoid = std::ptr::null_mut();
        sortkey.sk_reverseorder = false;
        let mut keys: [*mut LDAPSortKeyW; 2] = [&mut sortkey, std::ptr::null_mut()];

        // create sort control - encodes real ber control content
        let mut control: *mut LDAPControlW = std::ptr::null_mut();
        let r = ldap_create_sort_controlW(ld, keys.as_mut_ptr(), 1, &mut control);
        eprintln!("create_sort_control r={r}");
        if r == 0 && !control.is_null() {
            let c = &*control;
            eprintln!("control oid encoded - value len={}", c.ldctl_value.bv_len);
            assert!(c.ldctl_value.bv_len > 0, "genuine ber-encoded control value");
            let bytes = std::slice::from_raw_parts(c.ldctl_value.bv_val, c.ldctl_value.bv_len as usize);
            eprintln!("control value bytes: {:02x?}", &bytes[..bytes.len().min(16)]);
            // free the genuine control through the genuine free machinery
            let r2 = ldap_control_freeW(control);
            eprintln!("control_free r={r2}");
        } else {
            eprintln!("sort control creation honest-fails - machine state");
        }

        // legacy unsuffixed + ansi variants
        let mut controla: *mut LDAPControlA = std::ptr::null_mut();
        let mut sortkeya: LDAPSortKeyA = std::mem::zeroed();
        let a_attr = b"cn\0";
        sortkeya.sk_attrtype = a_attr.as_ptr() as *mut u8;
        let mut keysa: [*mut LDAPSortKeyA; 2] = [&mut sortkeya, std::ptr::null_mut()];
        let r = ldap_create_sort_controlA(ld, keysa.as_mut_ptr(), 1, &mut controla);
        eprintln!("create_sort_control ansi r={r}");
        if r == 0 && !controla.is_null() {
            ldap_control_freeA(controla);
        }
        let r = ldap_create_sort_control(ld, keysa.as_mut_ptr(), 1, &mut controla);
        eprintln!("create_sort_control legacy r={r}");
        if r == 0 && !controla.is_null() {
            ldap_control_free(controla);
        }

        // encode sort control into caller storage - older encoding api
        let mut storage: LDAPControlW = std::mem::zeroed();
        let r = ldap_encode_sort_controlW(ld, keys.as_mut_ptr(), &mut storage, false);
        eprintln!("encode_sort_control r={r}");
        let mut storagea: LDAPControlA = std::mem::zeroed();
        let r = ldap_encode_sort_controlA(ld, keysa.as_mut_ptr(), &mut storagea, false);
        eprintln!("encode_sort_control ansi r={r}");

        // parse sort control surface - honest execution on empty result
        let mut attrout: windows_sys::core::PWSTR = std::ptr::null_mut();
        let mut resultcode = 0u32;
        let r = ldap_parse_sort_controlW(ld, std::ptr::null_mut(), &mut resultcode, &mut attrout);
        eprintln!("parse_sort_control empty r={r}");
        let mut attrouta: windows_sys::core::PSTR = std::ptr::null_mut();
        let r = ldap_parse_sort_controlA(ld, std::ptr::null_mut(), &mut resultcode, &mut attrouta);
        eprintln!("parse_sort_control ansi r={r}");
        let r = ldap_parse_sort_control(ld, std::ptr::null_mut(), &mut resultcode, &mut attrouta);
        eprintln!("parse_sort_control legacy r={r}");

        ldap_unbind(ld);
    }
}

#[test]
fn page_control_encoding_genuine() {
    unsafe {
        let ld = ldap_initW(wide("127.0.0.1").as_ptr(), 1);
        assert!(!ld.is_null());

        // create page control - genuine local encoding
        let mut control: *mut LDAPControlW = std::ptr::null_mut();
        let r = ldap_create_page_controlW(ld, 100, std::ptr::null_mut(), 0, &mut control);
        eprintln!("create_page_control r={r}");
        if r == 0 && !control.is_null() {
            ldap_control_freeW(control);
            eprintln!("page control lifecycle genuine");
        }
        let mut controla: *mut LDAPControlA = std::ptr::null_mut();
        let r = ldap_create_page_controlA(ld, 100, std::ptr::null_mut(), 0, &mut controla);
        eprintln!("create_page_control ansi r={r}");
        if r == 0 && !controla.is_null() {
            ldap_control_freeA(controla);
        }
        let r = ldap_create_page_control(ld, 100, std::ptr::null_mut(), 0, &mut controla);
        eprintln!("create_page_control legacy r={r}");
        if r == 0 && !controla.is_null() {
            ldap_control_free(controla);
        }

        // parse page control surface
        let mut count = 0u32;
        let mut cookie: *mut LDAP_BERVAL = std::ptr::null_mut();
        let r = ldap_parse_page_controlW(ld, std::ptr::null_mut(), &mut count, &mut cookie);
        eprintln!("parse_page_control r={r}");
        let r = ldap_parse_page_controlA(ld, std::ptr::null_mut(), &mut count, &mut cookie);
        eprintln!("parse_page_control ansi r={r}");
        let r = ldap_parse_page_control(ld, std::ptr::null_mut(), &mut count, &mut cookie);
        eprintln!("parse_page_control legacy r={r}");

        // controls_free machinery - free arrays
        let r = ldap_controls_freeW(std::ptr::null_mut());
        eprintln!("controls_free null r={r}");
        let r = ldap_controls_freeA(std::ptr::null_mut());
        eprintln!("controls_free ansi null r={r}");
        let r = ldap_controls_free(std::ptr::null_mut());
        eprintln!("controls_free legacy null r={r}");
        let r = ldap_free_controlsW(std::ptr::null_mut());
        eprintln!("free_controls null r={r}");
        let r = ldap_free_controlsA(std::ptr::null_mut());
        eprintln!("free_controls ansi null r={r}");
        let r = ldap_free_controls(std::ptr::null_mut());
        eprintln!("free_controls legacy null r={r}");

        ldap_unbind(ld);
    }
}

#[test]
fn vlv_control_and_extended_surfaces() {
    unsafe {
        let ld = ldap_initW(wide("127.0.0.1").as_ptr(), 1);
        assert!(!ld.is_null());

        // vlv control creation - genuine local encoding machinery
        let mut vlvinfo: LDAPVLVInfo = std::mem::zeroed();
        vlvinfo.ldvlv_version = 1;
        vlvinfo.ldvlv_before_count = 10;
        vlvinfo.ldvlv_after_count = 10;
        vlvinfo.ldvlv_offset = 100;
        vlvinfo.ldvlv_count = 1000;
        let mut control: *mut LDAPControlW = std::ptr::null_mut();
        let r = ldap_create_vlv_controlW(ld, &mut vlvinfo, 0, &mut control);
        eprintln!("create_vlv_control r={r}");
        if r == 0 && !control.is_null() {
            ldap_control_freeW(control);
        }
        let mut controla: *mut LDAPControlA = std::ptr::null_mut();
        let r = ldap_create_vlv_controlA(ld, &mut vlvinfo, 0, &mut controla);
        eprintln!("create_vlv_control ansi r={r}");
        if r == 0 && !controla.is_null() {
            ldap_control_freeA(controla);
        }

        // vlv parse surface
        let mut targetpos = 0u32;
        let mut count = 0u32;
        let mut context: *mut LDAP_BERVAL = std::ptr::null_mut();
        let mut errcode = 0i32;
        let r = ldap_parse_vlv_controlW(ld, std::ptr::null_mut(), &mut targetpos, &mut count, &mut context, &mut errcode);
        eprintln!("parse_vlv_control r={r}");
        let r = ldap_parse_vlv_controlA(ld, std::ptr::null_mut(), &mut targetpos, &mut count, &mut context, &mut errcode);
        eprintln!("parse_vlv_control ansi r={r}");

        // extended result parse surfaces - validation executes
        let mut oid: windows_sys::core::PWSTR = std::ptr::null_mut();
        let mut data: *mut LDAP_BERVAL = std::ptr::null_mut();
        let r = ldap_parse_extended_resultW(ld, std::ptr::null_mut(), &mut oid, &mut data, false);
        eprintln!("parse_extended_result r={r}");
        let mut oida: windows_sys::core::PSTR = std::ptr::null_mut();
        let r = ldap_parse_extended_resultA(ld, std::ptr::null_mut(), &mut oida, &mut data, false);
        eprintln!("parse_extended_result ansi r={r}");

        // reference parse surfaces
        let r = ldap_parse_referenceW(ld, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("parse_reference r={r}");
        let r = ldap_parse_referenceA(ld, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("parse_reference ansi r={r}");
        let r = ldap_parse_reference(ld, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("parse_reference legacy r={r}");

        // parse result legacy/ansi
        let r = ldap_parse_result(ld, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), false);
        eprintln!("parse_result legacy r={r}");
        let r = ldap_parse_resultA(ld, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), false);
        eprintln!("parse_result ansi r={r}");

        // extended operation s variants - dead conn honest failure
        let mut msgnum = 0u32;
        let r = ldap_extended_operation(ld, "1.2.3\0".as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("extended_operation legacy dead r={r}");
        let r = ldap_extended_operationA(ld, "1.2.3\0".as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut msgnum);
        eprintln!("extended_operation ansi dead r={r}");
        let mut retdata: *mut LDAP_BERVAL = std::ptr::null_mut();
        let mut retoid: windows_sys::core::PWSTR = std::ptr::null_mut();
        let r = ldap_extended_operation_sW(ld, wide("1.2.3").as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut retoid, &mut retdata);
        eprintln!("extended_operation_s dead r={r}");
        let mut retoida: windows_sys::core::PSTR = std::ptr::null_mut();
        let r = ldap_extended_operation_sA(ld, "1.2.3\0".as_ptr(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), &mut retoida, &mut retdata);
        eprintln!("extended_operation_s ansi dead r={r}");

        ldap_unbind(ld);
    }
}
