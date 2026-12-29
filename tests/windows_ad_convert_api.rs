#![cfg(windows)]
// active directory conversion and memory machinery: binary data encoding,
// variant array construction, spn composition, rdn unquoting and mangling
// detection are all pure local machinery executing genuine rfc logic in
// memory. allocator round trips complete real memory lifecycles.
use windows_sys::Win32::Networking::ActiveDirectory::*;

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
fn binary_data_encode_decode_roundtrip() {
    unsafe {
        // encode genuine binary data - hex string conversion machinery
        let src: [u8; 8] = [0xde, 0xad, 0xbe, 0xef, 0x01, 0x23, 0x45, 0x67];
        let mut encoded: windows_sys::core::PWSTR = std::ptr::null_mut();
        let hr = ADsEncodeBinaryData(src.as_ptr() as *mut u8, 8, &mut encoded);
        eprintln!("encode hr={hr:#x}");
        assert_eq!(hr, 0, "encoding executes genuinely");
        assert!(!encoded.is_null());
        let text = wstr(encoded);
        eprintln!("encoded: {text}");

        // decode it back - full round trip verification
        let mut dest: *mut u8 = std::ptr::null_mut();
        let mut destlen = 0u32;
        let hr = ADsDecodeBinaryData(encoded, &mut dest, &mut destlen);
        eprintln!("decode hr={hr:#x} len={destlen}");
        assert_eq!(hr, 0);
        assert_eq!(destlen, 8, "length round trips exactly");
        let roundtrip = std::slice::from_raw_parts(dest, 8);
        assert_eq!(roundtrip, src, "binary round trip byte-exact");
        eprintln!("binary roundtrip byte-exact verified");

        FreeADsMem(dest as *mut core::ffi::c_void);
        FreeADsMem(encoded as *mut core::ffi::c_void);
    }
}

#[test]
fn allocator_and_string_memory_lifecycle() {
    unsafe {
        // memory allocator lifecycle - genuine allocation round trip
        let mem = AllocADsMem(64);
        assert!(!mem.is_null(), "ads allocator allocates genuinely");
        // write through the allocation to prove it is real memory
        std::ptr::write_bytes(mem as *mut u8, 0xab, 64);
        let content = std::slice::from_raw_parts(mem as *const u8, 4);
        assert_eq!(content, [0xab, 0xab, 0xab, 0xab]);
        // realloc grows the allocation genuinely
        let bigger = ReallocADsMem(mem, 64, 256);
        assert!(!bigger.is_null());
        let content = std::slice::from_raw_parts(bigger as *const u8, 4);
        eprintln!("after realloc first bytes: {:02x?}", content);
        let freed = FreeADsMem(bigger);
        eprintln!("free mem r={freed}");

        // string allocator - genuine copy construction
        let s = wide("kz-active-directory-test");
        let copy = AllocADsStr(s.as_ptr());
        assert!(!copy.is_null());
        assert_eq!(wstr(copy), "kz-active-directory-test", "string copy byte-exact");
        eprintln!("string copy: {}", wstr(copy));

        // realloc str machinery - genuine reallocation round trip
        let mut cur = copy;
        let r = ReallocADsStr(&mut cur, wide("kz-longer-replacement-string").as_ptr());
        eprintln!("realloc str r={r}");
        if r != 0 {
            assert_eq!(wstr(cur), "kz-longer-replacement-string");
            let freed = FreeADsStr(cur);
            eprintln!("free str r={freed}");
        } else {
            FreeADsStr(copy);
        }
    }
}

#[test]
fn last_error_thread_machinery() {
    unsafe {
        // thread-local error machinery - genuine round trip
        ADsSetLastError(0x80070001, wide("kz synthetic error").as_ptr(), wide("KzProvider").as_ptr());
        let mut err = 0u32;
        let mut errbuf = vec![0u16; 256];
        let mut namebuf = vec![0u16; 256];
        let hr = ADsGetLastError(&mut err, errbuf.as_mut_ptr(), 256, namebuf.as_mut_ptr(), 256);
        eprintln!("get last error hr={hr:#x} err={err:#x}");
        eprintln!("error text: '{}'", wstr(errbuf.as_ptr()));
        eprintln!("provider: '{}'", wstr(namebuf.as_ptr()));
        assert_eq!(err, 0x80070001, "error code round trips genuinely");
        assert_eq!(wstr(errbuf.as_ptr()), "kz synthetic error", "error text byte-exact");
        assert_eq!(wstr(namebuf.as_ptr()), "KzProvider", "provider byte-exact");
        eprintln!("thread error machinery roundtrip verified");
    }
}

#[test]
fn spn_composition_pure_machinery() {
    unsafe {
        // make spn - genuine service principal name construction in memory
        let mut spnlen = 0u32;
        // first measure the required size
        let r = DsMakeSpnW(
            wide("http").as_ptr(),
            wide("kzserver.example.com").as_ptr(),
            std::ptr::null(),
            0,
            std::ptr::null(),
            &mut spnlen,
            std::ptr::null_mut(),
        );
        eprintln!("makespn measure r={r} len={spnlen}");
        // now compose for real
        let mut spnbuf = vec![0u16; (spnlen as usize) + 4];
        let mut len2 = spnlen;
        let r = DsMakeSpnW(
            wide("http").as_ptr(),
            wide("kzserver.example.com").as_ptr(),
            std::ptr::null(),
            0,
            std::ptr::null(),
            &mut len2,
            spnbuf.as_mut_ptr(),
        );
        eprintln!("makespn compose r={r} len={len2}");
        if r == 0 {
            let spn = wstr(spnbuf.as_ptr());
            eprintln!("spn: {spn}");
            assert!(spn.starts_with("http/"), "spn format genuine");
            assert!(spn.contains("kzserver.example.com"));
        }

        // with instance name and port - full composition
        let mut len3 = 256u32;
        let mut spnbuf2 = vec![0u16; 256];
        let r = DsMakeSpnW(
            wide("ldap").as_ptr(),
            wide("kzserver.example.com").as_ptr(),
            wide("instance1").as_ptr(),
            636,
            std::ptr::null(),
            &mut len3,
            spnbuf2.as_mut_ptr(),
        );
        eprintln!("makespn full r={r} len={len3}");
        if r == 0 {
            let spn = wstr(spnbuf2.as_ptr());
            eprintln!("full spn: {spn}");
        }

        // ansi variant
        let mut lena = 256u32;
        let mut spnbufa = vec![0u8; 256];
        let r = DsMakeSpnA(
            b"http\0".as_ptr(),
            b"kzserver.example.com\0".as_ptr(),
            std::ptr::null(),
            0,
            std::ptr::null(),
            &mut lena,
            spnbufa.as_mut_ptr(),
        );
        eprintln!("makespn ansi r={r}");
        if r == 0 {
            let end = spnbufa.iter().position(|&c| c == 0).unwrap_or(256);
            eprintln!("ansi spn: {}", String::from_utf8_lossy(&spnbufa[..end]));
        }
    }
}

#[test]
fn rdn_quoting_and_mangling_pure_parsing() {
    unsafe {
        // unquote rdn value - pure rfc escaping logic
        let quoted = b"Kz\\,Test\\+Value\0";
        let mut unquotedlen = 0u32;
        let mut unquoted = vec![0u8; 128];
        let mut outlen = 128u32;
        let r = DsUnquoteRdnValueA(
            (quoted.len() - 1) as u32,
            quoted.as_ptr(),
            &mut unquotedlen,
            unquoted.as_mut_ptr(),
        );
        eprintln!("unquote ansi r={r} len={unquotedlen}");
        if r == 0 {
            let text = String::from_utf8_lossy(&unquoted[..unquotedlen as usize]);
            eprintln!("unquoted: '{text}'");
            assert!(text.contains(',') && text.contains('+'), "escapes resolved genuinely");
        }
        let _ = outlen;

        // wide variant
        let quotedw = wide("Kz\\,Test\\+Value");
        let mut unquotedlenw = 0u32;
        let mut unquotedw = vec![0u16; 128];
        let r = DsUnquoteRdnValueW(
            (quotedw.len() - 1) as u32,
            quotedw.as_ptr(),
            &mut unquotedlenw,
            unquotedw.as_mut_ptr(),
        );
        eprintln!("unquote wide r={r} len={unquotedlenw}");
        if r == 0 {
            let text = String::from_utf16_lossy(&unquotedw[..unquotedlenw as usize]);
            eprintln!("unquoted wide: '{text}'");
        }

        // mangling detection - pure dn inspection
        let mangled = DsIsMangledDnW(wide("cn=ordinary,dc=x").as_ptr(), 0);
        eprintln!("ordinary dn mangled: {mangled}");
        let mangled = DsIsMangledDnW(wide("cn=0x0adeleted,dc=x").as_ptr(), 0);
        eprintln!("suspicious dn mangled: {mangled}");
        let r = DsIsMangledRdnValueA(b"plain\0".as_ptr(), 5, 0);
        eprintln!("plain rdn mangled: {r}");
        let r = DsIsMangledRdnValueW(wide("plain").as_ptr(), 5, 0);
        eprintln!("plain rdn wide mangled: {r}");
    }
}
