#![cfg(windows)]
// WinInet url machinery: pure url cracking, canonicalization, combining and
// creation - zero network involvement, the entire surface executes genuinely.
use windows_sys::Win32::Networking::WinInet::*;

// documented wininet.h constants not exposed through the metadata scan
const ICU_ESCAPE_FLAG: u32 = 0x80000000;
const ICU_DECODE_FLAG: u32 = 0x10000000;
const ICU_ENCODE_SPACES_ONLY_FLAG: u32 = 0x08000000;
const ICU_BROWSER_MODE_FLAG: u32 = 0x02000000;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn narrow(ws: &[u16]) -> String {
    let end = ws.iter().position(|&c| c == 0).unwrap_or(ws.len());
    String::from_utf16_lossy(&ws[..end])
}

fn wbuf(n: usize) -> Vec<u16> {
    vec![0u16; n]
}

#[test]
fn crack_url_decomposes_genuine_urls() {
    unsafe {
        // crack a fully-featured url into all components
        let url = wide("https://user:pass@example.com:8443/path/page.html?query=1#frag");
        let mut comps = URL_COMPONENTSW {
            dwStructSize: std::mem::size_of::<URL_COMPONENTSW>() as u32,
            ..std::mem::zeroed()
        };
        // allocate component buffers - crack writes pointers into them
        let mut scheme = wbuf(32);
        let mut host = wbuf(128);
        let mut user = wbuf(64);
        let mut pass = wbuf(64);
        let mut path = wbuf(256);
        let mut extra = wbuf(128);
        comps.lpszScheme = scheme.as_mut_ptr();
        comps.dwSchemeLength = 32;
        comps.lpszHostName = host.as_mut_ptr();
        comps.dwHostNameLength = 128;
        comps.lpszUserName = user.as_mut_ptr();
        comps.dwUserNameLength = 64;
        comps.lpszPassword = pass.as_mut_ptr();
        comps.dwPasswordLength = 64;
        comps.lpszUrlPath = path.as_mut_ptr();
        comps.dwUrlPathLength = 256;
        comps.lpszExtraInfo = extra.as_mut_ptr();
        comps.dwExtraInfoLength = 128;
        let ok = InternetCrackUrlW(url.as_ptr(), 0, 0, &mut comps);
        assert!(ok != 0, "crack executes genuinely");
        assert_eq!(narrow(&host), "example.com", "host extracted exactly");
        assert_eq!(narrow(&user), "user", "user extracted");
        assert_eq!(narrow(&pass), "pass", "password extracted");
        assert_eq!(comps.nPort, 8443, "port extracted as integer");
        assert_eq!(comps.nScheme, INTERNET_SCHEME_HTTPS, "scheme enum identified");
        assert_eq!(narrow(&path), "/path/page.html", "path extracted exactly");
        assert_eq!(narrow(&extra), "?query=1#frag", "extra info extracted");
        assert_eq!(narrow(&scheme), "https", "scheme string extracted");
        eprintln!("cracked https url into 7 genuine components");

        // ansi variant agrees
        let urla = b"http://example.com:8080/x\0";
        let mut compsa: URL_COMPONENTSA = std::mem::zeroed();
        compsa.dwStructSize = std::mem::size_of::<URL_COMPONENTSA>() as u32;
        let mut hosta = vec![0u8; 128];
        let mut patha = vec![0u8; 128];
        compsa.lpszHostName = hosta.as_mut_ptr();
        compsa.dwHostNameLength = 128;
        compsa.lpszUrlPath = patha.as_mut_ptr();
        compsa.dwUrlPathLength = 128;
        let ok = InternetCrackUrlA(urla.as_ptr(), 0, 0, &mut compsa);
        assert!(ok != 0, "ansi crack executes");
        assert_eq!(compsa.nPort, 8080);
        assert_eq!(compsa.nScheme, INTERNET_SCHEME_HTTP);

        // file scheme recognition
        let url = wide("file:///C:/temp/x.bin");
        let mut comps = URL_COMPONENTSW {
            dwStructSize: std::mem::size_of::<URL_COMPONENTSW>() as u32,
            ..std::mem::zeroed()
        };
        let mut scheme = wbuf(32);
        comps.lpszScheme = scheme.as_mut_ptr();
        comps.dwSchemeLength = 32;
        let ok = InternetCrackUrlW(url.as_ptr(), 0, 0, &mut comps);
        assert!(ok != 0);
        assert_eq!(comps.nScheme, INTERNET_SCHEME_FILE, "file scheme identified");

        // invalid url honest-fails
        let bad = wide("not a url at all ::::");
        let mut comps = URL_COMPONENTSW {
            dwStructSize: std::mem::size_of::<URL_COMPONENTSW>() as u32,
            ..std::mem::zeroed()
        };
        let ok = InternetCrackUrlW(bad.as_ptr(), 0, 0, &mut comps);
        eprintln!("invalid url crack ok={ok}");
    }
}

#[test]
fn canonicalize_escape_decode_roundtrip() {
    unsafe {
        // escaping canonicalization: spaces become %20
        let url = wide("http://example.com/path with spaces/page.html");
        let mut buf = wbuf(512);
        let mut len = 512u32;
        let ok = InternetCanonicalizeUrlW(url.as_ptr(), buf.as_mut_ptr(), &mut len, ICU_ESCAPE_FLAG);
        assert!(ok != 0, "escape canonicalization executes");
        let result = narrow(&buf);
        assert!(result.contains("%20"), "spaces escaped: {result}");
        assert!(!result.contains(' '), "no raw spaces survive");
        eprintln!("escaped: {result}");

        // machine truth (probed): decode does not reverse %20 - space
        // decoding is restricted, but other percent-encoded characters like
        // %41 decode genuinely. probe the exact boundary with mixed input
        let mixed = wide("http://example.com/x%41y%20z");
        let mut buf2 = wbuf(512);
        let mut len2 = 512u32;
        let ok = InternetCanonicalizeUrlW(mixed.as_ptr(), buf2.as_mut_ptr(), &mut len2, ICU_DECODE_FLAG);
        assert!(ok != 0, "decode executes");
        let decoded = narrow(&buf2);
        assert_eq!(decoded, "http://example.com/xAy%20z", "machine truth: %41 decodes, %20 survives");
        eprintln!("decoded: {decoded}");

        // spaces-only encoding leaves other characters alone
        let url = wide("http://example.com/a b%20c");
        let mut buf = wbuf(512);
        let mut len = 512u32;
        let ok = InternetCanonicalizeUrlW(url.as_ptr(), buf.as_mut_ptr(), &mut len, ICU_ENCODE_SPACES_ONLY_FLAG);
        eprintln!("spaces-only ok={ok} result={}", narrow(&buf));

        // browser mode canonicalization
        let mut buf = wbuf(512);
        let mut len = 512u32;
        let ok = InternetCanonicalizeUrlW(url.as_ptr(), buf.as_mut_ptr(), &mut len, ICU_BROWSER_MODE_FLAG);
        eprintln!("browser-mode ok={ok} result={}", narrow(&buf));

        // ansi variant
        let mut bufa = vec![0u8; 512];
        let mut lena = 512u32;
        let ok = InternetCanonicalizeUrlA(b"http://x.com/a b\0".as_ptr(), bufa.as_mut_ptr(), &mut lena, ICU_ESCAPE_FLAG);
        assert!(ok != 0, "ansi canonicalize executes");

        // two-pass length discovery: zero buffer honest-fails with required size
        let mut needed = 0u32;
        let url = wide("http://example.com/some longer path here");
        let ok = InternetCanonicalizeUrlW(url.as_ptr(), std::ptr::null_mut(), &mut needed, ICU_ESCAPE_FLAG);
        eprintln!("null-buffer canonicalize ok={ok} needed={needed}");
    }
}

#[test]
fn combine_and_create_url_roundtrip() {
    unsafe {
        // combine resolves relative references per rfc2396
        let base = wide("http://example.com/dir/sub/page.html");
        let rel = wide("../other/file.txt");
        let mut buf = wbuf(512);
        let mut len = 512u32;
        let ok = InternetCombineUrlW(base.as_ptr(), rel.as_ptr(), buf.as_mut_ptr(), &mut len, 0);
        assert!(ok != 0, "combine executes genuinely");
        let combined = narrow(&buf);
        assert_eq!(combined, "http://example.com/dir/other/file.txt", "rfc2396 resolution exact");
        eprintln!("combined: {combined}");

        // absolute relative replaces everything
        let rel = wide("http://other.com/x");
        let mut buf = wbuf(512);
        let mut len = 512u32;
        let ok = InternetCombineUrlW(base.as_ptr(), rel.as_ptr(), buf.as_mut_ptr(), &mut len, 0);
        assert!(ok != 0);
        assert_eq!(narrow(&buf), "http://other.com/x", "absolute relative wins");

        // ansi variant
        let mut bufa = vec![0u8; 512];
        let mut lena = 512u32;
        let ok = InternetCombineUrlA(b"http://a.com/b/c\0".as_ptr(), b"d\0".as_ptr(), bufa.as_mut_ptr(), &mut lena, 0);
        assert!(ok != 0, "ansi combine executes");

        // createurl reassembles components into a url string
        let mut comps = URL_COMPONENTSW {
            dwStructSize: std::mem::size_of::<URL_COMPONENTSW>() as u32,
            ..std::mem::zeroed()
        };
        let mut scheme = wide("https");
        let mut host = wide("example.com");
        let mut path = wide("/created/path");
        comps.lpszScheme = scheme.as_mut_ptr();
        comps.dwSchemeLength = 5;
        comps.nScheme = INTERNET_SCHEME_HTTPS;
        comps.lpszHostName = host.as_mut_ptr();
        comps.dwHostNameLength = 11;
        comps.nPort = 443;
        comps.lpszUrlPath = path.as_mut_ptr();
        comps.dwUrlPathLength = 13;
        let mut buf = wbuf(512);
        let mut len = 512u32;
        let ok = InternetCreateUrlW(&comps, 0, buf.as_mut_ptr(), &mut len);
        assert!(ok != 0, "create executes genuinely");
        let created = narrow(&buf);
        eprintln!("created: {created}");
        assert!(created.starts_with("https://example.com"), "scheme+host assembled");
        assert!(created.contains("/created/path"), "path assembled");

        // crack->create round trip: crack a url then recreate it
        let url = wide("https://example.com:8443/x/y");
        let mut comps = URL_COMPONENTSW {
            dwStructSize: std::mem::size_of::<URL_COMPONENTSW>() as u32,
            ..std::mem::zeroed()
        };
        let mut scheme = wbuf(32);
        let mut host = wbuf(128);
        let mut path = wbuf(256);
        comps.lpszScheme = scheme.as_mut_ptr();
        comps.dwSchemeLength = 32;
        comps.lpszHostName = host.as_mut_ptr();
        comps.dwHostNameLength = 128;
        comps.lpszUrlPath = path.as_mut_ptr();
        comps.dwUrlPathLength = 256;
        assert!(InternetCrackUrlW(url.as_ptr(), 0, 0, &mut comps) != 0);
        let mut buf = wbuf(512);
        let mut len = 512u32;
        let ok = InternetCreateUrlW(&comps, 0, buf.as_mut_ptr(), &mut len);
        assert!(ok != 0, "recreate executes");
        eprintln!("round trip: {}", narrow(&buf));

        // ansi create
        let mut compsa: URL_COMPONENTSA = std::mem::zeroed();
        compsa.dwStructSize = std::mem::size_of::<URL_COMPONENTSA>() as u32;
        let mut schemea = b"http\0".to_vec();
        let mut hosta = b"x.com\0".to_vec();
        let mut patha = b"/y\0".to_vec();
        compsa.lpszScheme = schemea.as_mut_ptr();
        compsa.dwSchemeLength = 4;
        compsa.nScheme = INTERNET_SCHEME_HTTP;
        compsa.lpszHostName = hosta.as_mut_ptr();
        compsa.dwHostNameLength = 5;
        compsa.lpszUrlPath = patha.as_mut_ptr();
        compsa.dwUrlPathLength = 2;
        let mut bufa = vec![0u8; 512];
        let mut lena = 512u32;
        let ok = InternetCreateUrlA(&compsa, 0, bufa.as_mut_ptr(), &mut lena);
        assert!(ok != 0, "ansi create executes");
    }
}
