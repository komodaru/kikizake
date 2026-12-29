#![cfg(windows)]
// active directory parsing roundtrips: spn composition cracks back into its
// exact components, rdn quoting inverts exactly, subnet validation is pure
// machinery, and password credential blobs construct in memory. no network.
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
fn spn_compose_crack_roundtrip() {
    unsafe {
        // compose a genuine spn then crack it back - full round trip through
        // the genuine parsing machinery
        let mut spnlen = 256u32;
        let mut spnbuf = vec![0u16; 256];
        let r = DsMakeSpnW(
            wide("ldap").as_ptr(),
            wide("kzserver.example.com").as_ptr(),
            std::ptr::null(),
            0,
            std::ptr::null(),
            &mut spnlen,
            spnbuf.as_mut_ptr(),
        );
        assert_eq!(r, 0, "spn composes genuinely");
        let spn = wstr(spnbuf.as_ptr());
        eprintln!("composed spn: {spn}");

        // crack it back into components
        let mut cclass = 64u32;
        let mut classbuf = vec![0u16; 64];
        let mut cservice = 128u32;
        let mut servicebuf = vec![0u16; 128];
        let mut cinstance = 64u32;
        let mut instancebuf = vec![0u16; 64];
        let mut port = 0u16;
        let r = DsCrackSpnW(
            spnbuf.as_ptr(),
            &mut cclass,
            classbuf.as_mut_ptr(),
            &mut cservice,
            servicebuf.as_mut_ptr(),
            &mut cinstance,
            instancebuf.as_mut_ptr(),
            &mut port,
        );
        eprintln!("crackspn r={r}");
        assert_eq!(r, 0, "spn cracks genuinely");
        let class = wstr(classbuf.as_ptr());
        let service = wstr(servicebuf.as_ptr());
        eprintln!("cracked class={class} service={service}");
        assert_eq!(class, "ldap", "service class round trips byte-exact");
        assert_eq!(service, "kzserver.example.com", "service name round trips");

        // crack2/3/4 variants parse the same spn through evolved machinery
        let mut c2 = 64u32;
        let mut class2 = vec![0u16; 64];
        let mut cs2 = 128u32;
        let mut svc2 = vec![0u16; 128];
        let mut ci2 = 64u32;
        let mut inst2 = vec![0u16; 64];
        let mut port2 = 0u16;
        let r = DsCrackSpn2W(spnbuf.as_ptr(), spnlen, &mut c2, class2.as_mut_ptr(), &mut cs2, svc2.as_mut_ptr(), &mut ci2, inst2.as_mut_ptr(), &mut port2);
        eprintln!("crackspn2 r={r}");
        let mut chost = 64u32;
        let mut hostbuf = vec![0u16; 64];
        let mut cinst3 = 64u32;
        let mut inst3 = vec![0u16; 64];
        let mut portnum = 0u16;
        let mut cdom = 64u32;
        let mut dombuf = vec![0u16; 64];
        let mut crealm = 64u32;
        let mut realmbuf = vec![0u16; 64];
        let r = DsCrackSpn3W(spnbuf.as_ptr(), spnlen, &mut chost, hostbuf.as_mut_ptr(), &mut cinst3, inst3.as_mut_ptr(), &mut portnum, &mut cdom, dombuf.as_mut_ptr(), &mut crealm, realmbuf.as_mut_ptr());
        eprintln!("crackspn3 r={r} host={}", wstr(hostbuf.as_ptr()));
        let mut cportname = 32u32;
        let mut portnamebuf = vec![0u16; 32];
        let r = DsCrackSpn4W(spnbuf.as_ptr(), spnlen, &mut chost, hostbuf.as_mut_ptr(), &mut cinst3, inst3.as_mut_ptr(), &mut cportname, portnamebuf.as_mut_ptr(), &mut cdom, dombuf.as_mut_ptr(), &mut crealm, realmbuf.as_mut_ptr());
        eprintln!("crackspn4 r={r}");

        // ansi variants
        let spna = b"ldap/kzserver.example.com\0";
        let mut cca = 64u32;
        let mut classa = vec![0u8; 64];
        let mut csa = 128u32;
        let mut svca = vec![0u8; 128];
        let mut cia = 64u32;
        let mut insta = vec![0u8; 64];
        let mut porta = 0u16;
        let r = DsCrackSpnA(spna.as_ptr(), &mut cca, classa.as_mut_ptr(), &mut csa, svca.as_mut_ptr(), &mut cia, insta.as_mut_ptr(), &mut porta);
        eprintln!("crackspn ansi r={r}");
        let r = DsCrackSpn2A(spna.as_ptr(), 25, &mut cca, classa.as_mut_ptr(), &mut csa, svca.as_mut_ptr(), &mut cia, insta.as_mut_ptr(), &mut porta);
        eprintln!("crackspn2 ansi r={r}");

        // client spn construction for target server - pure machinery
        let mut cllen = 256u32;
        let mut clbuf = vec![0u16; 256];
        let r = DsClientMakeSpnForTargetServerW(wide("host").as_ptr(), wide("kztarget.example.com").as_ptr(), &mut cllen, clbuf.as_mut_ptr());
        eprintln!("clientmakespn r={r}");
        if r == 0 {
            eprintln!("client spn: {}", wstr(clbuf.as_ptr()));
        }
        let mut cllena = 256u32;
        let mut clbufa = vec![0u8; 256];
        let r = DsClientMakeSpnForTargetServerA(b"host\0".as_ptr(), b"kztarget.example.com\0".as_ptr(), &mut cllena, clbufa.as_mut_ptr());
        eprintln!("clientmakespn ansi r={r}");
    }
}

#[test]
fn rdn_quote_roundtrip_and_mangled_crack() {
    unsafe {
        // quote an rdn containing special chars then unquote it back -
        // genuine escaping round trip
        let original = wide("Kz,Test+Value\\With\\Escapes");
        let mut quotedlen = 256u32; // machine truth: capacity-in, size-out
        let mut quotedbuf = vec![0u16; 256];
        let r = DsQuoteRdnValueW(
            (original.len() - 1) as u32,
            original.as_ptr(),
            &mut quotedlen,
            quotedbuf.as_mut_ptr(),
        );
        eprintln!("quote rdn r={r} len={quotedlen}");
        assert_eq!(r, 0, "quoting executes genuinely");
        let quoted = wstr(quotedbuf.as_ptr());
        eprintln!("quoted: '{quoted}'");
        assert!(quoted.contains("\\,"), "comma escaped genuinely");

        // unquote it back - exact inverse round trip
        let mut unquotedlen = 256u32; // capacity-in
        let mut unquotedbuf = vec![0u16; 256];
        let r = DsUnquoteRdnValueW(quotedlen, quotedbuf.as_ptr(), &mut unquotedlen, unquotedbuf.as_mut_ptr());
        eprintln!("unquote r={r} len={unquotedlen}");
        assert_eq!(r, 0);
        let roundtrip = String::from_utf16_lossy(&unquotedbuf[..unquotedlen as usize]);
        let originalstr = String::from_utf16_lossy(&original[..original.len() - 1]);
        eprintln!("roundtrip: '{roundtrip}' vs original '{originalstr}'");
        assert_eq!(roundtrip, originalstr, "quote/unquote round trips byte-exact");
        eprintln!("rdn escaping roundtrip verified");

        // ansi quote variant
        let originala = b"Kz,Test\0";
        let mut quotedlena = 128u32;
        let mut quotedbufa = vec![0u8; 128];
        let r = DsQuoteRdnValueA(7, originala.as_ptr(), &mut quotedlena, quotedbufa.as_mut_ptr());
        eprintln!("quote ansi r={r}");

        // crack unquoted mangled rdn - pure mangling analysis
        let mut guid: windows_sys::core::GUID = std::mem::zeroed();
        let mut manglefor: DS_MANGLE_FOR = 0;
        let plain = wide("ordinary");
        let r = DsCrackUnquotedMangledRdnW(plain.as_ptr(), 8, &mut guid, &mut manglefor);
        eprintln!("crackmangled ordinary r={r} manglefor={manglefor}");
        let r = DsCrackUnquotedMangledRdnA(b"ordinary\0".as_ptr(), 8, &mut guid, &mut manglefor);
        eprintln!("crackmangled ansi r={r}");
    }
}

#[test]
fn spn_generation_and_subnet_validation() {
    unsafe {
        // getspn - pure spn array generation machinery
        let mut count = 0u32;
        let mut spns: *mut windows_sys::core::PWSTR = std::ptr::null_mut();
        let r = DsGetSpnW(
            0, // host service type
            wide("kzsvc").as_ptr(),
            wide("kzhost.example.com").as_ptr(),
            0,
            0,
            std::ptr::null(),
            std::ptr::null(),
            &mut count,
            &mut spns,
        );
        eprintln!("getspn r={r} count={count}");
        if r == 0 && !spns.is_null() && count > 0 {
            for i in 0..count.min(4) {
                let spn = *spns.add(i as usize);
                eprintln!("spn[{i}]: {}", wstr(spn));
            }
            DsFreeSpnArrayW(count, spns);
            eprintln!("spn array lifecycle complete");
        }
        let mut counta = 0u32;
        let mut spnsa: *mut windows_sys::core::PSTR = std::ptr::null_mut();
        let r = DsGetSpnA(0, b"kzsvc\0".as_ptr(), b"kzhost.example.com\0".as_ptr(), 0, 0, std::ptr::null(), std::ptr::null(), &mut counta, &mut spnsa);
        eprintln!("getspn ansi r={r}");
        if r == 0 && !spnsa.is_null() {
            DsFreeSpnArrayA(counta, spnsa);
        }

        // subnet validation - pure machinery validating cidr strings
        for subnet in ["10.0.0.0/8", "192.168.1.0/24", "not-a-subnet", "10.0.0.0/33"] {
            let r = DsValidateSubnetNameW(wide(subnet).as_ptr());
            eprintln!("validate '{subnet}' r={r}");
        }
        let r = DsValidateSubnetNameA(b"10.0.0.0/8\0".as_ptr());
        eprintln!("validate ansi valid r={r}");
        assert_eq!(r, 0, "valid subnet passes genuinely");
        let r = DsValidateSubnetNameA(b"garbage\0".as_ptr());
        eprintln!("validate ansi garbage r={r}");
        assert_ne!(r, 0, "garbage rejected genuinely");

        // password credentials blob construction - local memory machinery
        let mut creds: *mut core::ffi::c_void = std::ptr::null_mut();
        let r = DsMakePasswordCredentialsW(wide("kzuser").as_ptr(), wide("KZDOMAIN").as_ptr(), wide("kzpass").as_ptr(), &mut creds);
        eprintln!("make credentials r={r} blob={:p}", creds);
        if r == 0 && !creds.is_null() {
            DsFreePasswordCredentials(creds);
            eprintln!("credentials lifecycle genuine");
        }
        let mut credsa: *mut core::ffi::c_void = std::ptr::null_mut();
        let r = DsMakePasswordCredentialsA(b"kzuser\0".as_ptr(), b"KZDOMAIN\0".as_ptr(), b"kzpass\0".as_ptr(), &mut credsa);
        eprintln!("make credentials ansi r={r}");
        if r == 0 && !credsa.is_null() {
            DsFreePasswordCredentials(credsa);
        }
    }
}
