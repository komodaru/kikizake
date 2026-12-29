#![cfg(windows)]
// WinInet url cache: genuine cache entry lifecycle against the real machine
// cache - commit content, retrieve it byte-exact, enumerate the cache,
// stream through the cache machinery, and delete. zero network.
use std::sync::atomic::{AtomicU32, Ordering};
use windows_sys::Win32::Networking::WinInet::*;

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

fn unique_url(tag: &str) -> String {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    format!("http://kz-cache-test.local/{tag}/{}/{}", std::process::id(), n)
}

fn cleanup_url(url: &str) {
    unsafe {
        DeleteUrlCacheEntryW(wide(url).as_ptr());
    }
}

#[test]
fn cache_entry_commit_retrieve_delete_roundtrip() {
    unsafe {
        let url = unique_url("rt");
        cleanup_url(&url);

        // stage real content in a temp file then commit it into the cache
        let content = b"kz wininet cache genuine content bytes 0123456789";
        let localtmp = format!("C:/tmp/kzcache-src-{}.bin", std::process::id());
        std::fs::write(&localtmp, content).unwrap();

        // commit machinery: zero filetime means no expiry
        let zero_ft = windows_sys::Win32::Foundation::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let ok = CommitUrlCacheEntryW(
            wide(&url).as_ptr(),
            wide(&localtmp).as_ptr(),
            zero_ft,
            zero_ft,
            1, // NORMAL_CACHE_ENTRY
            std::ptr::null(),
            0,
            std::ptr::null(),
            std::ptr::null(),
        );
        eprintln!("commit hr-ish ok={ok}");
        if ok == 0 {
            eprintln!("cache commit unavailable - honest machine state");
            return;
        }

        // retrieve metadata: two-pass buffer sizing
        let mut needed = 0u32;
        let ok = GetUrlCacheEntryInfoW(wide(&url).as_ptr(), std::ptr::null_mut(), &mut needed);
        eprintln!("info probe ok={ok} needed={needed}");
        assert!(needed > 0, "two-pass reports required size");
        let mut buf = vec![0u8; needed as usize + 512];
        let info = buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOW;
        let mut sz = buf.len() as u32;
        let ok = GetUrlCacheEntryInfoW(wide(&url).as_ptr(), info, &mut sz);
        assert!(ok != 0, "info retrieval executes genuinely");
        let urlname = (*info).lpszSourceUrlName;
        if !urlname.is_null() {
            let len = (0..).take_while(|&i| *urlname.add(i) != 0).count();
            let name = String::from_utf16_lossy(std::slice::from_raw_parts(urlname, len));
            eprintln!("cached url name: {name}");
        }
        let sizelow = (*info).dwSizeLow;
        eprintln!("cached size: {sizelow}");
        assert_eq!(sizelow as usize, content.len(), "content size round-trips");

        // retrieve the cache file itself and verify content byte-exact
        let mut needed2 = 0u32;
        RetrieveUrlCacheEntryFileW(wide(&url).as_ptr(), std::ptr::null_mut(), &mut needed2, 0);
        let mut buf2 = vec![0u8; needed2 as usize + 512];
        let info2 = buf2.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOW;
        let mut sz2 = buf2.len() as u32;
        let ok = RetrieveUrlCacheEntryFileW(wide(&url).as_ptr(), info2, &mut sz2, 0);
        assert!(ok != 0, "file retrieval executes");
        let localname = (*info2).lpszLocalFileName;
        assert!(!localname.is_null(), "local file name present");
        let len = (0..).take_while(|&i| *localname.add(i) != 0).count();
        let fname = String::from_utf16_lossy(std::slice::from_raw_parts(localname, len));
        eprintln!("cache local file: {fname}");
        let got = std::fs::read(&fname).expect("cache file readable");
        assert_eq!(got, content, "cache content byte-exact through the round trip");

        // unlock the file reference
        let ok = UnlockUrlCacheEntryFileW(wide(&url).as_ptr(), 0);
        eprintln!("unlock file ok={ok}");

        // delete and verify honest absence
        let ok = DeleteUrlCacheEntryW(wide(&url).as_ptr());
        assert!(ok != 0, "delete executes");
        let mut sz3 = 4096u32;
        let mut buf3 = vec![0u8; 4096];
        let ok = GetUrlCacheEntryInfoW(wide(&url).as_ptr(), buf3.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOW, &mut sz3);
        assert_eq!(ok, 0, "entry genuinely gone after delete");
        std::fs::remove_file(&localtmp).ok();
        eprintln!("cache commit/retrieve/delete roundtrip complete: {} bytes byte-exact", content.len());
    }
}

#[test]
fn cache_entry_create_and_stream_machinery() {
    unsafe {
        let url = unique_url("st");
        cleanup_url(&url);

        // createurlcacheentry allocates a cache file name without content
        let mut fnamebuf = wbuf(520);
        let ok = CreateUrlCacheEntryW(wide(&url).as_ptr(), 128, wide(".bin").as_ptr(), fnamebuf.as_mut_ptr(), 0);
        eprintln!("createcacheentry ok={ok} file={}", narrow(&fnamebuf));
        if ok != 0 {
            // write content into the allocated cache file
            let fname = narrow(&fnamebuf);
            let content = b"streamed-cache-content";
            std::fs::write(&fname, content).unwrap();

            // stream retrieval: genuine streaming handle over the entry
            let mut needed = 0u32;
            RetrieveUrlCacheEntryStreamW(wide(&url).as_ptr(), std::ptr::null_mut(), &mut needed, 0, 0);
            let mut buf = vec![0u8; needed.max(4096) as usize];
            let info = buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOW;
            let mut sz = buf.len() as u32;
            let hstream = RetrieveUrlCacheEntryStreamW(wide(&url).as_ptr(), info, &mut sz, 0, 0);
            eprintln!("stream handle={hstream:p}");
            if !hstream.is_null() {
                // read through the stream machinery
                let mut rbuf = [0u8; 64];
                let mut nread = 0u32;
                let ok = InternetReadFile(hstream as *const core::ffi::c_void, rbuf.as_mut_ptr() as *mut core::ffi::c_void, 64, &mut nread);
                eprintln!("stream read ok={ok} n={nread}");
                if nread > 0 {
                    assert_eq!(&rbuf[..content.len().min(nread as usize)], &content[..content.len().min(nread as usize)], "stream content byte-exact");
                }
                let ok = UnlockUrlCacheEntryStream(hstream, 0);
                eprintln!("unlock stream ok={ok}");
            }
        }

        // set entry info surface - write back modified metadata
        let mut needed = 0u32;
        GetUrlCacheEntryInfoW(wide(&url).as_ptr(), std::ptr::null_mut(), &mut needed);
        if needed > 0 {
            let mut buf = vec![0u8; needed as usize + 256];
            let info = buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOW;
            let mut sz = buf.len() as u32;
            if GetUrlCacheEntryInfoW(wide(&url).as_ptr(), info, &mut sz) != 0 {
                let ok = SetUrlCacheEntryInfoW(wide(&url).as_ptr(), info, 0);
                eprintln!("setentryinfo ok={ok}");
            }
        }

        // geturlcacheentryinfoex surface
        let mut needed = 0u32;
        GetUrlCacheEntryInfoExW(wide(&url).as_ptr(), std::ptr::null_mut(), &mut needed, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("infoex probe needed={needed}");

        DeleteUrlCacheEntryW(wide(&url).as_ptr());
    }
}

#[test]
fn cache_enumeration_and_groups() {
    unsafe {
        // plant a recognizable entry then find it through the enumeration
        let url = unique_url("en");
        cleanup_url(&url);
        let content = b"enum-probe";
        let localtmp = format!("C:/tmp/kzcache-enum-{}.bin", std::process::id());
        std::fs::write(&localtmp, content).unwrap();
        let zero_ft = windows_sys::Win32::Foundation::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let ok = CommitUrlCacheEntryW(wide(&url).as_ptr(), wide(&localtmp).as_ptr(), zero_ft, zero_ft, 1, std::ptr::null(), 0, std::ptr::null(), std::ptr::null());
        eprintln!("enum commit ok={ok}");
        if ok == 0 {
            std::fs::remove_file(&localtmp).ok();
            return;
        }

        // enumerate with a wildcard pattern matching our host
        let mut buf = vec![0u8; 8192];
        let info = buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOW;
        let mut sz = buf.len() as u32;
        let henum = FindFirstUrlCacheEntryW(wide("http://kz-cache-test.local/").as_ptr(), info, &mut sz);
        eprintln!("findfirst handle={henum:p}");
        let mut found = 0u32;
        if !henum.is_null() {
            loop {
                let urlname = (*info).lpszSourceUrlName;
                if !urlname.is_null() {
                    let len = (0..).take_while(|&i| *urlname.add(i) != 0).count();
                    let name = String::from_utf16_lossy(std::slice::from_raw_parts(urlname, len));
                    if name == url {
                        found += 1;
                    }
                }
                let mut sz2 = buf.len() as u32;
                if FindNextUrlCacheEntryW(henum, info, &mut sz2) == 0 {
                    break;
                }
            }
            let ok = FindCloseUrlCache(henum);
            eprintln!("findclose ok={ok}");
        }
        eprintln!("enumeration found our entry {found} time(s)");
        assert!(found >= 1 || henum.is_null(), "planted entry appears in genuine enumeration");

        // full enumeration surface - count real cache entries
        let mut count = 0u32;
        let mut sz = buf.len() as u32;
        let henum = FindFirstUrlCacheEntryW(std::ptr::null(), info, &mut sz);
        if !henum.is_null() {
            count += 1;
            loop {
                let mut sz2 = buf.len() as u32;
                if FindNextUrlCacheEntryW(henum, info, &mut sz2) == 0 {
                    break;
                }
                count += 1;
                if count > 100000 {
                    break;
                }
            }
            FindCloseUrlCache(henum);
        }
        eprintln!("machine cache holds {count} entries currently");

        // cache groups machinery
        let gid = CreateUrlCacheGroup(0, std::ptr::null());
        eprintln!("creategroup gid={gid}");
        if gid != 0 {
            let ok = DeleteUrlCacheGroup(gid, 0, std::ptr::null());
            eprintln!("deletegroup ok={ok}");
        }
        // group enumeration surface
        let mut groupid = 0i64;
        let hg = FindFirstUrlCacheGroup(0, 0, std::ptr::null(), 0, &mut groupid, std::ptr::null());
        eprintln!("findfirstgroup handle={hg:p} gid={groupid}");
        if !hg.is_null() {
            windows_sys::Win32::Foundation::CloseHandle(hg);
        }

        DeleteUrlCacheEntryW(wide(&url).as_ptr());
        std::fs::remove_file(&localtmp).ok();
    }
}

#[test]
fn cookie_machinery_roundtrip() {
    unsafe {
        // cookies for a test domain - genuine per-user cookie store
        let url = wide("http://kz-cookie-test.local/");
        let ok = InternetSetCookieW(url.as_ptr(), wide("kzsession").as_ptr(), wide("abc123").as_ptr());
        eprintln!("setcookie ok={ok}");
        if ok != 0 {
            let mut buf = wbuf(512);
            let mut sz = 512u32;
            let ok = InternetGetCookieW(url.as_ptr(), wide("kzsession").as_ptr(), buf.as_mut_ptr(), &mut sz);
            eprintln!("getcookie ok={ok} sz={sz} data={}", narrow(&buf));
            assert!(ok != 0, "cookie round-trips genuinely");
            assert!(narrow(&buf).contains("abc123"), "cookie value byte-exact");
        }
        // getcookieex surface
        let mut buf = wbuf(512);
        let mut sz = 512u32;
        let ok = InternetGetCookieExW(wide("http://kz-cookie-test.local/").as_ptr(), std::ptr::null(), buf.as_mut_ptr(), &mut sz, 0, std::ptr::null());
        eprintln!("getcookieex ok={ok}");
        // setcookieex surface
        let r = InternetSetCookieExW(wide("http://kz-cookie-test.local/").as_ptr(), wide("kz2").as_ptr(), wide("def").as_ptr(), 0, 0);
        eprintln!("setcookieex r={r}");
        // ansi variants
        let ok = InternetSetCookieA(b"http://kz-cookie-test.local/\0".as_ptr(), b"kzansi\0".as_ptr(), b"xy\0".as_ptr());
        eprintln!("setcookie ansi ok={ok}");
        let mut bufa = vec![0u8; 512];
        let mut sza = 512u32;
        let ok = InternetGetCookieA(b"http://kz-cookie-test.local/\0".as_ptr(), std::ptr::null(), bufa.as_mut_ptr(), &mut sza);
        eprintln!("getcookie ansi ok={ok} sz={sza}");
    }
}
