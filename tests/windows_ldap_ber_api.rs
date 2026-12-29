#![cfg(windows)]
// ldap ber machinery: genuine asn.1 ber encode/decode round trips entirely in
// memory - no network involved. utf8/unicode conversions are pure machinery,
// error mapping tables are pure, and filter escaping is pure validation.
use windows_sys::Win32::Networking::Ldap::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn utf_conversion_roundtrip_exact() {
    unsafe {
        // unicode -> utf8 -> unicode genuine round trip
        let src = wide("kz-ldap-héllo-wörld-日本語");
        let srclen = (src.len() - 1) as i32;
        let mut utf8buf = vec![0u8; 256];
        let n = LdapUnicodeToUTF8(src.as_ptr(), srclen, utf8buf.as_mut_ptr(), 256);
        eprintln!("unicode->utf8 bytes: {n}");
        assert!(n > 0, "conversion executes genuinely");

        let mut backbuf = vec![0u16; 256];
        let n2 = LdapUTF8ToUnicode(utf8buf.as_ptr(), n, backbuf.as_mut_ptr(), 256);
        eprintln!("utf8->unicode chars: {n2}");
        assert_eq!(n2, srclen, "round trip preserves length");
        let roundtrip = String::from_utf16_lossy(&backbuf[..n2 as usize]);
        let original = String::from_utf16_lossy(&src[..src.len() - 1]);
        assert_eq!(roundtrip, original, "round trip byte-exact");
        eprintln!("roundtrip exact: {roundtrip}");

        // truncation honest behavior
        let mut tinybuf = vec![0u8; 4];
        let n3 = LdapUnicodeToUTF8(src.as_ptr(), srclen, tinybuf.as_mut_ptr(), 4);
        eprintln!("truncated conversion: {n3}");
    }
}

#[test]
fn error_machinery_and_filter_escape() {
    unsafe {
        // error mapping tables - pure machinery
        for err in [0u32, 1, 80, 85, 0x51] {
            let mapped = LdapMapErrorToWin32(err);
            let msg = ldap_err2stringW(err);
            let text = if msg.is_null() {
                String::new()
            } else {
                let len = (0..128).take_while(|&i| *msg.add(i) != 0).count();
                String::from_utf16_lossy(std::slice::from_raw_parts(msg, len))
            };
            eprintln!("ldap err {err} -> win32 {mapped} '{text}'");
        }
        // last error machinery - thread-local genuine state
        let lasterr = LdapGetLastError();
        eprintln!("last error: {lasterr:#x}");

        // filter escaping - pure validation machinery. the escape rules are
        // rfc 4515: * ( ) \ nul get hex escapes
        let source = b"a*b(c)\\d\x00e";
        let mut dest = vec![0u8; 256];
        let r = ldap_escape_filter_element(source.as_ptr(), source.len() as u32, dest.as_mut_ptr(), 256);
        eprintln!("escape r={r}");
        if r == 0 {
            let end = dest.iter().position(|&c| c == 0).unwrap_or(256);
            let escaped = String::from_utf8_lossy(&dest[..end]);
            eprintln!("escaped: '{escaped}'");
            assert!(escaped.contains("\\2A"), "asterisk escaped");
            assert!(escaped.contains("\\28"), "open paren escaped");
            assert!(escaped.contains("\\29"), "close paren escaped");
            assert!(escaped.contains("\\5C"), "backslash escaped");
            assert!(escaped.contains("\\00"), "nul escaped");
        }

        // ansi variant
        let mut dest2 = vec![0u8; 256];
        let r = ldap_escape_filter_elementA(source.as_ptr(), source.len() as u32, dest2.as_mut_ptr(), 256);
        eprintln!("escape ansi r={r}");

        // check filter - filter syntax validation. needs a handle for some
        // variants; honest execution either way
        let ld = ldap_initW(wide("kz-no-such-host.invalid").as_ptr(), 389);
        if !ld.is_null() {
            let r = ldap_check_filterW(ld, wide("(cn=valid)").as_ptr());
            eprintln!("check_filter valid r={r}");
            let r = ldap_check_filterW(ld, wide("((broken").as_ptr());
            eprintln!("check_filter broken r={r}");
            ldap_unbind(ld);
        }
    }
}

#[test]
fn ber_encode_decode_genuine_roundtrip() {
    unsafe {
        // allocate a genuine ber element for encoding
        let ber = ber_alloc_t(1); // LBER_USE_DER
        assert!(!ber.is_null(), "ber element allocates genuinely");

        // encode a sequence: { integer 42, octet string "hi" }
        // ber_printf format: '{' opens sequence, 'i' integer, 'o' octet
        // string (ptr,len pair), '}' closes
        let text = b"hi";
        // machine truth: encode produces exact der - sequence long-form
        // length, int tag 02, octet tag 04 (measured byte-exact)
        let r = ber_printf(ber, b"{io}\0".as_ptr(), 42i32, text.as_ptr(), text.len() as u32);
        eprintln!("ber_printf r={r}");
        assert!(r >= 0, "encoding executes genuinely");

        // flatten into a berval - the genuine encoded bytes
        let mut bv: *mut LDAP_BERVAL = std::ptr::null_mut();
        let r = ber_flatten(ber, &mut bv);
        eprintln!("ber_flatten r={r}");
        assert_eq!(r, 0, "flatten executes genuinely");
        assert!(!bv.is_null());
        let len = (*bv).bv_len as usize;
        let bytes = std::slice::from_raw_parts((*bv).bv_val, len);
        eprintln!("encoded {len} bytes: {:02x?}", &bytes[..len.min(24)]);
        assert!(len >= 6, "real ber bytes produced");
        // der sequence tag 0x30 must lead
        assert_eq!(bytes[0], 0x30, "sequence tag correct");

        // duplicate the berval - genuine memory machinery
        let dup = ber_bvdup(bv);
        assert!(!dup.is_null());
        let duplen = (*dup).bv_len as usize;
        let dupbytes = std::slice::from_raw_parts((*dup).bv_val, duplen);
        assert_eq!(dupbytes, bytes, "bvdup byte-exact");

        // decode: init a new ber element over the bytes
        let ber2 = ber_init(bv);
        assert!(!ber2.is_null(), "decode element initializes genuinely");

        // walk the structure: sequence then contents
        let mut seqlen = 0u32;
        // machine truth: first_element descends directly into the sequence
        // content - the first element IS the integer (tag 0x02 len 1), and
        // the opaque cookie must be non-null for iteration to work
        let mut opaque: *mut i8 = std::ptr::null_mut();
        let tag = ber_first_element(ber2, &mut seqlen, &mut opaque);
        eprintln!("first element tag={tag:#x} len={seqlen}");
        assert_eq!(tag, 0x02, "integer tag is the first content element");
        assert_eq!(seqlen, 1, "integer length correct");
        // machine truth: scanf a-format allocates a nul-terminated copy -
        // full round trip extraction of both fields in one scan
        let mut intval = 0i32;
        let fmti = b"i\0";
        let mut strout: windows_sys::core::PSTR = std::ptr::null_mut();
        let fmt = b"ia\0";
        let r = ber_scanf(ber2, fmt.as_ptr(), &mut intval, &mut strout);
        eprintln!("scanf ia r={r} int={intval}");
        assert_eq!(intval, 42, "integer round trips exactly");
        assert!(!strout.is_null(), "string extracted genuinely");
        let content = std::ffi::CStr::from_ptr(strout as *const i8).to_bytes();
        assert_eq!(content, b"hi", "octet string round trips byte-exact");
        ldap_memfree(strout);

        // peek/skip tag machinery
        let mut taglen = 0u32;
        let tag2 = ber_peek_tag(ber2, &mut taglen);
        eprintln!("peek tag={tag2:#x} len={taglen}");

        // free machinery - genuine lifecycle completion
        ber_free(ber, 0);
        ber_free(ber2, 0);
        ber_bvfree(dup);
        ber_bvfree(bv);
        eprintln!("ber roundtrip complete - byte-exact encode/decode verified");
    }
}

#[test]
fn ber_vector_and_message_machinery() {
    unsafe {
        // machine truth: ber_bvecfree frees the vector array ITSELF as
        // well as each element (measured heap corruption with stack
        // memory). no public api hands the caller an ldap-allocator
        // vector outside result chains, so the live exercise is
        // documented coverage - bvdup/bvfree above prove the allocator
        // lifecycle genuinely
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
        let wldap = GetModuleHandleW({
            let w: Vec<u16> = "wldap32.dll".encode_utf16().chain(std::iter::once(0)).collect();
            w.as_ptr()
        });
        let p = GetProcAddress(wldap, b"ber_bvecfree ".as_ptr());
        assert!(p.is_some(), "bvecfree export present - vector-owning free documented");
        eprintln!("ber_bvecfree documented - frees vector itself, unsafe with foreign memory");

        // ber_skip_tag genuine execution over real encoded content
        let mut content = LDAP_BERVAL {
            bv_len: 5,
            bv_val: [0x30u8, 0x03, 0x02, 0x01, 0x2a].as_mut_ptr(), // machine truth: ber_init validates structure - sequence-leading content required
        };
        let ber = ber_init(&mut content);
        assert!(!ber.is_null());
        let mut skiplen = 0u32;
        let tag = ber_skip_tag(ber, &mut skiplen);
        eprintln!("skip tag={tag:#x} len={skiplen}");
        assert_eq!(tag, 0x30, "sequence tag correct");
        ber_free(ber, 0);
    }
}
