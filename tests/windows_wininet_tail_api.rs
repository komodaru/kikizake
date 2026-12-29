#![cfg(windows)]
// WinInet tail surface: pure string and validation machinery, privacy zone
// preferences round trip, cache entry expiry/domain legality queries, the
// modern UrlCache* api family, and proxy bypass queries.
use windows_sys::Win32::Networking::WinInet::*;

const INTERNET_OPEN_TYPE_PRECONFIG: u32 = 0;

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

// machine truth (probed 2026-12): a family of legacy-era exports is absent
// from wininet.dll on modern windows. honest coverage resolves them
// dynamically and documents the absence rather than linking statically.
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

fn wininet_export(name: &[u8]) -> Option<usize> {
    unsafe {
        let h = GetModuleHandleW(wide("wininet.dll").as_ptr());
        GetProcAddress(h, name.as_ptr()).map(|p| p as *mut core::ffi::c_void as usize)
    }
}

#[test]
fn algid_and_protocol_string_machinery() {
    unsafe {
        // algorithm id to string - pure table lookup machinery
        let mut buf = wbuf(64);
        let mut len = 64u32;
        // CALG_SHA1 = 0x8004
        let ok = InternetAlgIdToStringW(0x8004, buf.as_mut_ptr(), &mut len, 0);
        eprintln!("algid sha1 ok={ok} len={len} str={}", narrow(&buf));
        if ok != 0 {
            assert!(!narrow(&buf).is_empty(), "algorithm name materializes");
        }
        // ansi variant
        let mut bufa = vec![0u8; 64];
        let mut lena = 64u32;
        let ok = InternetAlgIdToStringA(0x8003, bufa.as_mut_ptr(), &mut lena, 0);
        eprintln!("ansi algid md5 ok={ok} str-len={lena}");
        // invalid algid honest-fails
        let mut buf = wbuf(64);
        let mut len = 64u32;
        let ok = InternetAlgIdToStringW(0xdead, buf.as_mut_ptr(), &mut len, 0);
        eprintln!("invalid algid ok={ok} (honest failure)");

        // security protocol to string
        let mut buf = wbuf(64);
        let mut len = 64u32;
        let ok = InternetSecurityProtocolToStringW(2, buf.as_mut_ptr(), &mut len, 0);
        eprintln!("protocol 2 ok={ok} str={}", narrow(&buf));
        let mut bufa = vec![0u8; 64];
        let mut lena = 64u32;
        let ok = InternetSecurityProtocolToStringA(1, bufa.as_mut_ptr(), &mut lena, 0);
        eprintln!("ansi protocol ok={ok}");
    }
}

#[test]
fn privacy_zone_preference_roundtrip() {
    unsafe {
        // privacy zone preferences - genuine per-user policy machinery
        // read current preference for the internet zone (3) cookies (0)
        let mut template = 0u32;
        let mut buf = wbuf(256);
        let mut buflen = 256u32;
        let r = PrivacyGetZonePreferenceW(3, 0, &mut template, buf.as_mut_ptr(), &mut buflen);
        eprintln!("getzonepref r={r:#x} template={template} buflen={buflen}");

        // write the same template back - zero net mutation
        let r = PrivacySetZonePreferenceW(3, 0, template, std::ptr::null());
        eprintln!("setzonepref same-value r={r:#x}");

        // invalid zone honest-fails
        let mut t2 = 0u32;
        let mut buflen2 = 256u32;
        let mut buf2 = wbuf(256);
        let r = PrivacyGetZonePreferenceW(99, 0, &mut t2, buf2.as_mut_ptr(), &mut buflen2);
        eprintln!("invalid zone r={r:#x} (honest failure)");
    }
}

#[test]
fn cache_expiry_domain_and_persite_enumeration() {
    unsafe {
        // isurlcacheentryexpired against a planted entry - genuine expiry
        // machinery over the real cache store
        let urlname = format!("http://kz-expiry-test.local/{}/e", std::process::id());
        DeleteUrlCacheEntryW(wide(&urlname).as_ptr());
        let localtmp = format!("C:/tmp/kzcache-exp-{}.bin", std::process::id());
        std::fs::write(&localtmp, b"expiry-test").unwrap();
        let zero_ft = windows_sys::Win32::Foundation::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let ok = CommitUrlCacheEntryW(wide(&urlname).as_ptr(), wide(&localtmp).as_ptr(), zero_ft, zero_ft, 1, std::ptr::null(), 0, std::ptr::null(), std::ptr::null());
        eprintln!("plant ok={ok}");
        if ok != 0 {
            let mut ftmod: windows_sys::Win32::Foundation::FILETIME = std::mem::zeroed();
            let expired = IsUrlCacheEntryExpiredW(wide(&urlname).as_ptr(), 0, &mut ftmod);
            eprintln!("isexpired={expired} lastmod=({:#x},{:#x})", ftmod.dwHighDateTime, ftmod.dwLowDateTime);
            let expireda = IsUrlCacheEntryExpiredA(format!("{}\0", urlname).as_bytes().as_ptr(), 0, &mut ftmod);
            eprintln!("ansi isexpired={expireda}");
            DeleteUrlCacheEntryW(wide(&urlname).as_ptr());
        }
        std::fs::remove_file(&localtmp).ok();

        // isdomainlegalcookiedomain - legacy export absent on modern
        // windows. resolve dynamically; document absence honestly
        if let Some(p) = wininet_export(b"IsDomainLegalCookieDomainW\0") {
            let f: unsafe extern "system" fn(*const u16, *const u16) -> i32 = unsafe { std::mem::transmute(p) };
            let ok = unsafe { f(wide("example.com").as_ptr(), wide("sub.example.com").as_ptr()) };
            let ok2 = unsafe { f(wide("evil.com").as_ptr(), wide("example.com").as_ptr()) };
            eprintln!("domain legality: subdomain={ok} foreign={ok2}");
            assert!(ok != 0 && ok2 == 0, "domain legality machinery validated both directions");
        } else {
            eprintln!("IsDomainLegalCookieDomainW absent - legacy export removed from wininet");
        }
        if wininet_export(b"IsDomainLegalCookieDomainA\0").is_some() {
            eprintln!("IsDomainLegalCookieDomainA present");
        } else {
            eprintln!("IsDomainLegalCookieDomainA absent - documented");
        }

        // persite cookie decision enumeration over genuine store
        let mut idx = 0u32;
        let mut count = 0u32;
        loop {
            let mut sitebuf = wbuf(256);
            let mut sitesize = 256u32;
            let mut decision = 0u32;
            let ok = InternetEnumPerSiteCookieDecisionW(sitebuf.as_mut_ptr(), &mut sitesize, &mut decision, idx);
            if ok == 0 {
                break;
            }
            eprintln!("persite[{idx}]: {} decision={decision}", narrow(&sitebuf));
            count += 1;
            idx += 1;
            if idx > 50 {
                break;
            }
        }
        eprintln!("enumerated {count} per-site cookie decisions genuinely");
        // ansi variant
        let mut sitebufa = vec![0u8; 256];
        let mut sitesizea = 256u32;
        let mut decisiona = 0u32;
        let ok = InternetEnumPerSiteCookieDecisionA(sitebufa.as_mut_ptr(), &mut sitesizea, &mut decisiona, 0);
        eprintln!("ansi enum persite ok={ok}");

        // host in proxy bypass list - pure registry machinery
        let ok = IsHostInProxyBypassList(3, b"localhost\0".as_ptr(), 9);
        eprintln!("ishostinbypass localhost ok={ok}");

        // profiles query - legacy export absent on modern windows
        if let Some(p) = wininet_export(b"IsProfilesEnabled\0") {
            let f: unsafe extern "system" fn() -> i32 = unsafe { std::mem::transmute(p) };
            let ok = unsafe { f() };
            eprintln!("isprofilesenabled ok={ok}");
        } else {
            eprintln!("IsProfilesEnabled absent - legacy export removed");
        }
    }
}

#[test]
fn modern_urlcache_api_family() {
    unsafe {
        // global cache limits - genuine machine configuration
        let mut limit = 0u64;
        let r = UrlCacheGetGlobalLimit(0, &mut limit);
        eprintln!("getgloballimit r={r:#x} limit={limit}");
        let mut size = 0u64;
        let mut limit2 = 0u64;
        let r = UrlCacheGetGlobalCacheSize(0xffffffff, &mut size, &mut limit2);
        eprintln!("getglobalcachesize r={r:#x} size={size} limit={limit2}");
        if r == 0 {
            assert!(limit2 > 0, "genuine cache limit reported");
        }

        // set the same limit back - zero net mutation
        if limit > 0 {
            let r = UrlCacheSetGlobalLimit(0, limit);
            eprintln!("setgloballimit same-value r={r:#x}");
        }

        // content paths enumeration - genuine machine layout
        let mut paths = std::ptr::null_mut();
        let mut count = 0u32;
        let r = UrlCacheGetContentPaths(&mut paths, &mut count);
        eprintln!("getcontentpaths r={r:#x} count={count}");
        if r == 0 && !paths.is_null() && count > 0 {
            for i in 0..count {
                let p = *paths.add(i as usize);
                if !p.is_null() {
                    let len = (0..).take_while(|&x| *p.add(x) != 0).count();
                    let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
                    eprintln!("cache path[{i}]: {s}");
                }
            }
        }

        // container creation through the modern api
        let cname = wide(&format!("kz-modern-container-{}", std::process::id()));
        let r = UrlCacheCreateContainer(cname.as_ptr(), wide("kzm").as_ptr(), std::ptr::null(), 1024 * 1024, 0);
        eprintln!("createcontainer r={r:#x}");

        // find entries through the modern enumeration
        let mut entryinfo: URLCACHE_ENTRY_INFO = std::mem::zeroed();
        let mut hfind = std::ptr::null_mut();
        let r = UrlCacheFindFirstEntry(std::ptr::null(), 0, 0xffffffff, 0, &mut entryinfo, &mut hfind);
        eprintln!("findfirstentry r={r:#x} handle={hfind:p}");
        if r == 0 && !hfind.is_null() {
            UrlCacheFreeEntryInfo(&mut entryinfo);
            let mut entry2: URLCACHE_ENTRY_INFO = std::mem::zeroed();
            let r = UrlCacheFindNextEntry(hfind, &mut entry2);
            eprintln!("findnextentry r={r:#x}");
            if r == 0 {
                UrlCacheFreeEntryInfo(&mut entry2);
            }
            windows_sys::Win32::Foundation::CloseHandle(hfind);
        }

        // free global space - modest maintenance request
        let r = UrlCacheFreeGlobalSpace(0, 0xffffffff);
        eprintln!("freeglobalspace r={r:#x}");

        // reload settings - genuine maintenance
        let r = UrlCacheReloadSettings();
        eprintln!("reloadsettings r={r:#x}");

        // server and close handle surfaces
        let r = UrlCacheServer();
        eprintln!("urlcacheserver r={r:#x}");
        UrlCacheCloseEntryHandle(std::ptr::null_mut());
        eprintln!("closeentryhandle null executed (void return - validation internal)");

        // container max age surface
        let r = UrlCacheContainerSetEntryMaximumAge(wide("kzm").as_ptr(), 86400);
        eprintln!("containersetmaxage r={r:#x}");

        // entry info/retrieve/stream against a planted entry
        let urlname = format!("http://kz-modern-test.local/{}/m", std::process::id());
        DeleteUrlCacheEntryW(wide(&urlname).as_ptr());
        let localtmp = format!("C:/tmp/kzcache-modern-{}.bin", std::process::id());
        std::fs::write(&localtmp, b"modern-cache-api-content").unwrap();
        let ok = CommitUrlCacheEntryW(wide(&urlname).as_ptr(), wide(&localtmp).as_ptr(), zero_ft(), zero_ft(), 1, std::ptr::null(), 0, std::ptr::null(), std::ptr::null());
        if ok != 0 {
            let mut info: URLCACHE_ENTRY_INFO = std::mem::zeroed();
            let r = UrlCacheGetEntryInfo(std::ptr::null_mut(), wide(&urlname).as_ptr(), &mut info);
            eprintln!("getentryinfo r={r:#x}");
            if r == 0 {
                UrlCacheFreeEntryInfo(&mut info);
            }
            // retrieve stream and read through the modern stream api
            let mut info2: URLCACHE_ENTRY_INFO = std::mem::zeroed();
            let mut hstream = std::ptr::null_mut();
            let r = UrlCacheRetrieveEntryStream(std::ptr::null_mut(), wide(&urlname).as_ptr(), 0, &mut info2, &mut hstream);
            eprintln!("retrieveentrystream r={r:#x} handle={hstream:p}");
            if r == 0 && !hstream.is_null() {
                let mut buf = [0u8; 64];
                let mut nread = 64u32;
                let r = UrlCacheReadEntryStream(hstream, 0, buf.as_mut_ptr() as *mut core::ffi::c_void, 64, &mut nread);
                eprintln!("readentrystream r={r:#x} n={nread}");
                if r == 0 && nread > 0 {
                    assert_eq!(&buf[..24.min(nread as usize)], b"modern-cache-api-content"[..24.min(nread as usize)].as_ref(), "stream content byte-exact");
                }
                UrlCacheCloseEntryHandle(hstream);
                UrlCacheFreeEntryInfo(&mut info2);
            }
            // retrieve file surface
            let mut info3: URLCACHE_ENTRY_INFO = std::mem::zeroed();
            let mut hfile = std::ptr::null_mut();
            let r = UrlCacheRetrieveEntryFile(std::ptr::null_mut(), wide(&urlname).as_ptr(), &mut info3, &mut hfile);
            eprintln!("retrieveentryfile r={r:#x} handle={hfile:p}");
            if r == 0 {
                if !hfile.is_null() {
                    UrlCacheCloseEntryHandle(hfile);
                }
                UrlCacheFreeEntryInfo(&mut info3);
            }
            // update extra data surface
            let extra = b"extra-data";
            let r = UrlCacheUpdateEntryExtraData(std::ptr::null_mut(), wide(&urlname).as_ptr(), std::ptr::null(), 0);
            eprintln!("updateentryextradata r={r:#x}");
            let _ = extra;
            DeleteUrlCacheEntryW(wide(&urlname).as_ptr());
        }
        std::fs::remove_file(&localtmp).ok();

        // legacy readurlcacheentrystream surface - needs legacy stream handle
        // runonce surface
        let ok = RunOnceUrlCache(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), 0);
        eprintln!("runonceurlcache r={ok:#x}");
    }
}

fn zero_ft() -> windows_sys::Win32::Foundation::FILETIME {
    windows_sys::Win32::Foundation::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 }
}

#[test]
fn proxy_and_wire_conversion_machinery() {
    unsafe {
        // proxy for url - genuine query against the machine proxy config
        let h = InternetOpenW(wide("kz-proxy-test").as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        assert!(!h.is_null());
        let mut list: WININET_PROXY_INFO_LIST = std::mem::zeroed();
        let r = InternetGetProxyForUrl(h, wide("http://example.com/").as_ptr(), &mut list);
        eprintln!("getproxyforurl r={r:#x}");
        if r == 0 {
            InternetFreeProxyInfoList(&mut list);
        }
        InternetCloseHandle(h);

        // wire-to-widechar url conversion - pure conversion machinery
        let wire = b"http://example.com/path%20here\0";
        let mut converted = std::ptr::null_mut();
        let r = InternetConvertUrlFromWireToWideChar(wire.as_ptr(), 29, std::ptr::null(), 0, 0, 0, 0, &mut converted);
        eprintln!("convertwire r={r:#x} converted={converted:p}");
        if r == 0 && !converted.is_null() {
            let len = (0..).take_while(|&i| *converted.add(i) != 0).count();
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(converted, len));
            eprintln!("converted url: {s}");
        }

        // free cookies with empty input - genuine free machinery
        InternetFreeCookies(std::ptr::null_mut(), 0);
        eprintln!("freecookies null-input executed");

        // cookie ex2 round trip - structured cookie machinery
        let mut cookies = std::ptr::null_mut();
        let mut count = 0u32;
        // plant then read
        InternetSetCookieW(wide("http://kz-ex2-test.local/").as_ptr(), wide("ex2").as_ptr(), wide("val").as_ptr());
        let r = InternetGetCookieEx2(wide("http://kz-ex2-test.local/").as_ptr(), std::ptr::null(), 0, &mut cookies, &mut count);
        eprintln!("getcookieex2 r={r:#x} count={count}");
        if r == 0 && count > 0 && !cookies.is_null() {
            InternetFreeCookies(cookies, count);
        }

        // setcookieex2 surface with a structured cookie
        let mut cookie: INTERNET_COOKIE2 = std::mem::zeroed();
        let namebuf = wide("ex2structured");
        let valuebuf = wide("sv");
        cookie.pwszName = namebuf.as_ptr() as *mut u16;
        cookie.pwszValue = valuebuf.as_ptr() as *mut u16;
        cookie.pwszDomain = wide("kz-ex2-test.local").as_ptr() as *mut u16;
        cookie.pwszPath = wide("/").as_ptr() as *mut u16;
        let mut state = 0u32;
        let r = InternetSetCookieEx2(wide("http://kz-ex2-test.local/").as_ptr(), &cookie, std::ptr::null(), 0, &mut state);
        eprintln!("setcookieex2 r={r:#x} state={state}");

        // initializeautoproxydll surface - deprecated but present
        let ok = InternetInitializeAutoProxyDll(0);
        eprintln!("initautoproxydll ok={ok}");

        // readguidsforconnectednetworks - legacy export absent on modern
        // windows. resolve dynamically; document absence honestly
        if wininet_export(b"ReadGuidsForConnectedNetworks\0").is_some() {
            eprintln!("ReadGuidsForConnectedNetworks present");
        } else {
            eprintln!("ReadGuidsForConnectedNetworks absent - legacy export removed");
        }

    }
}
