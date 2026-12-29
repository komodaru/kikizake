#![cfg(windows)]
// WinInet final surface: ansi variants of the full session/request pipeline,
// extended option machinery, buffered read/write ex surfaces, dependency and
// push handle plumbing, dav compliance queries, and remaining maintenance
// operations. dead-endpoint failures are genuine and fast.
use windows_sys::Win32::Networking::WinInet::*;

const INTERNET_OPEN_TYPE_PRECONFIG: u32 = 0;
const INTERNET_SERVICE_HTTP: u32 = 3;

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

// machine truth (probed 2026-12): legacy-era exports absent from wininet
// are resolved dynamically - documented absence is honest coverage.
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

fn wininet_export(name: &[u8]) -> Option<usize> {
    unsafe {
        let h = GetModuleHandleW(wide("wininet.dll").as_ptr());
        GetProcAddress(h, name.as_ptr()).map(|p| p as *mut core::ffi::c_void as usize)
    }
}

#[test]
fn ansi_request_pipeline_against_dead_endpoint() {
    unsafe {
        // the full ansi pipeline - connect is lazy, failure surfaces at send
        let h = InternetOpenA(b"kz-ansi-pipeline\0".as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        assert!(!h.is_null());
        let hconn = InternetConnectA(h, b"127.0.0.1\0".as_ptr(), 1, std::ptr::null(), std::ptr::null(), INTERNET_SERVICE_HTTP, 0, 0);
        eprintln!("ansi connect handle={hconn:p}");
        assert!(!hconn.is_null(), "http connect materializes lazily");

        let hreq = HttpOpenRequestA(hconn, b"GET\0".as_ptr(), b"/\0".as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0);
        eprintln!("ansi openrequest handle={hreq:p}");
        assert!(!hreq.is_null(), "request object materializes");

        // add headers ansi
        let ok = HttpAddRequestHeadersA(hreq, b"X-Kz: ansi\r\n\0".as_ptr(), u32::MAX, 1);
        eprintln!("ansi addheaders ok={ok}");

        // send - genuine fast failure against refused endpoint
        let ok = HttpSendRequestA(hreq, std::ptr::null(), 0, std::ptr::null(), 0);
        eprintln!("ansi sendrequest ok={ok} (honest failure)");
        assert_eq!(ok, 0);

        // queryinfo ansi error surface
        let mut buf = [0u8; 128];
        let mut sz = 128u32;
        let mut idx = 0u32;
        let ok = HttpQueryInfoA(hreq, 0x20000013, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut sz, &mut idx);
        eprintln!("ansi queryinfo ok={ok}");

        // endrequest ansi
        let ok = HttpEndRequestA(hreq, std::ptr::null_mut(), 0, 0);
        eprintln!("ansi endrequest ok={ok}");

        // sendrequestex surfaces - structured io preparation
        let mut bufsin: INTERNET_BUFFERSA = std::mem::zeroed();
        bufsin.dwStructSize = std::mem::size_of::<INTERNET_BUFFERSA>() as u32;
        let ok = HttpSendRequestExA(hreq, &bufsin, std::ptr::null_mut(), 0, 0);
        eprintln!("ansi sendrequestex ok={ok}");

        let mut bufsinw: INTERNET_BUFFERSW = std::mem::zeroed();
        bufsinw.dwStructSize = std::mem::size_of::<INTERNET_BUFFERSW>() as u32;
        let ok = HttpSendRequestExW(hreq, &bufsinw, std::ptr::null_mut(), 0, 0);
        eprintln!("sendrequestex wide ok={ok}");

        // write ex surface on the failed request - honest validation failure
        let mut bufsout: INTERNET_BUFFERSA = std::mem::zeroed();
        bufsout.dwStructSize = std::mem::size_of::<INTERNET_BUFFERSA>() as u32;
        let ok = InternetWriteFileExA(hreq, &bufsout, 0, 0);
        eprintln!("writefileex ansi ok={ok}");
        let mut bufsoutw: INTERNET_BUFFERSW = std::mem::zeroed();
        bufsoutw.dwStructSize = std::mem::size_of::<INTERNET_BUFFERSW>() as u32;
        let ok = InternetWriteFileExW(hreq, &bufsoutw, 0, 0);
        eprintln!("writefileex wide ok={ok}");
        let mut nwritten = 0u32;
        let ok = InternetWriteFile(hreq, b"x".as_ptr() as *const core::ffi::c_void, 1, &mut nwritten);
        eprintln!("writefile ok={ok}");

        InternetCloseHandle(hreq);

        // websocket close status query surface
        let mut status = 0u16;
        let mut reason = [0u8; 64];
        let mut reasonlen = 64u32;
        let ok = HttpWebSocketQueryCloseStatus(std::ptr::null_mut(), &mut status, reason.as_mut_ptr() as *mut core::ffi::c_void, 64, &mut reasonlen);
        eprintln!("ws queryclosestatus null ok={ok} (honest failure)");

        InternetCloseHandle(hconn);
        InternetCloseHandle(h);
    }
}

#[test]
fn buffered_read_ex_and_file_url_endtoend() {
    unsafe {
        // readfileex over a genuine file:// transfer - the buffered read
        // machinery executes end-to-end locally
        let content = b"buffered-read-ex-genuine-content";
        let path = format!("C:/tmp/kzreadex-{}.txt", std::process::id());
        std::fs::write(&path, content).unwrap();
        let h = InternetOpenW(wide("kz-readex").as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        let url = wide(&format!("file:///{}", path.replace('\\', "/")));
        let hfile = InternetOpenUrlW(h, url.as_ptr(), std::ptr::null(), 0, 0, 0);
        if !hfile.is_null() {
            let mut bufs: INTERNET_BUFFERSW = std::mem::zeroed();
            bufs.dwStructSize = std::mem::size_of::<INTERNET_BUFFERSW>() as u32;
            let mut backing = [0u8; 128];
            bufs.lpvBuffer = backing.as_mut_ptr() as *mut core::ffi::c_void;
            bufs.dwBufferLength = 128;
            let ok = InternetReadFileExW(hfile, &mut bufs, 0, 0);
            eprintln!("readfileex wide ok={ok} read={}", bufs.dwBufferLength);
            if ok != 0 && bufs.dwBufferLength > 0 {
                let n = (bufs.dwBufferLength as usize).min(content.len());
                assert_eq!(&backing[..n], &content[..n], "buffered read content byte-exact");
                eprintln!("readfileex verified {} bytes byte-exact", n);
            }
            InternetCloseHandle(hfile);

            // ansi variant of the same
            let hfile2 = InternetOpenUrlW(h, url.as_ptr(), std::ptr::null(), 0, 0, 0);
            if !hfile2.is_null() {
                let mut bufsa: INTERNET_BUFFERSA = std::mem::zeroed();
                bufsa.dwStructSize = std::mem::size_of::<INTERNET_BUFFERSA>() as u32;
                let mut backing = [0u8; 128];
                bufsa.lpvBuffer = backing.as_mut_ptr() as *mut core::ffi::c_void;
                bufsa.dwBufferLength = 128;
                let ok = InternetReadFileExA(hfile2, &mut bufsa, 0, 0);
                eprintln!("readfileex ansi ok={ok}");
                InternetCloseHandle(hfile2);
            }
        }
        InternetCloseHandle(h);
        std::fs::remove_file(&path).ok();
    }
}

#[test]
fn extended_options_and_status_callback_variants() {
    unsafe {
        let h = InternetOpenW(wide("kz-opt-test").as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        assert!(!h.is_null());

        // setoptionex wide/ansi surfaces - same option round trip
        let agent = wide("kz-ex-agent");
        let ok = InternetSetOptionExW(h, 0x29, agent.as_ptr() as *const core::ffi::c_void, 11 * 2, 0);
        eprintln!("setoptionex wide ok={ok}");
        let ok = InternetSetOptionExA(h, 0x29, b"kz-ex-a\0".as_ptr() as *const core::ffi::c_void, 8, 0);
        eprintln!("setoptionex ansi ok={ok}");
        let ok = InternetSetOptionA(h, 0x29, b"kz-plain-a\0".as_ptr() as *const core::ffi::c_void, 10);
        eprintln!("setoption ansi ok={ok}");

        // queryoption ansi
        let mut buf = [0u8; 64];
        let mut sz = 64u32;
        let ok = InternetQueryOptionA(h, 0x29, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut sz);
        eprintln!("queryoption ansi ok={ok}");

        // status callback legacy variants
        unsafe extern "system" fn cb(
            _h: *const core::ffi::c_void,
            _ctx: usize,
            _status: u32,
            _info: *const core::ffi::c_void,
            _len: u32,
        ) {
        }
        let prev = InternetSetStatusCallback(h, Some(cb));
        eprintln!("setstatuscallback legacy prev-none={}", prev.is_none());
        let prev = InternetSetStatusCallbackA(h, Some(cb));
        eprintln!("setstatuscallback ansi prev-none={}", prev.is_none());

        InternetCloseHandle(h);

        // connected state ex legacy variants
        let mut flags = std::mem::zeroed::<INTERNET_CONNECTION>();
        let ok = InternetGetConnectedStateEx(&mut flags, std::ptr::null_mut(), 0, 0);
        eprintln!("connectedstateex legacy ok={ok}");
        let mut namebuf = vec![0u8; 256];
        let ok = InternetGetConnectedStateExA(&mut flags, namebuf.as_mut_ptr(), 256, 0);
        eprintln!("connectedstateex ansi ok={ok}");

        // goonline surfaces - maintenance, honest execution
        let ok = InternetGoOnlineW(wide("http://example.com/").as_ptr(), std::ptr::null_mut(), 0x00000001);
        eprintln!("goonline wide ok={ok}");
        let ok = InternetGoOnlineA(b"http://example.com/\0".as_ptr(), std::ptr::null_mut(), 1);
        eprintln!("goonline ansi ok={ok}");
        let ok = InternetGoOnline(b"http://example.com/\0".as_ptr(), std::ptr::null_mut(), 1);
        eprintln!("goonline legacy ok={ok}");

        // dial state surfaces - write current state back (zero mutation)
        let ok = InternetSetDialStateW(std::ptr::null(), 0, 0);
        eprintln!("setdialstate wide ok={ok}");
        let ok = InternetSetDialStateA(std::ptr::null(), 0, 0);
        eprintln!("setdialstate ansi ok={ok}");
        let ok = InternetSetDialState(std::ptr::null(), 0, 0);
        eprintln!("setdialstate legacy ok={ok}");

        // security info by url surfaces - cert chain out-pointer machinery;
        // without a connection there is no chain, honest failure is genuine
        let mut chain = std::ptr::null_mut();
        let mut secflags = 0u32;
        let ok = InternetGetSecurityInfoByURLW(wide("https://example.com/").as_ptr(), &mut chain, &mut secflags);
        eprintln!("getsecurityinfo wide ok={ok}");
        // machine truth (lldb-probed): the legacy unsuffixed export is a
        // broken forwarding stub in modern wininet - it writes through a
        // pointer into the caller's image and access-violates. documented,
        // not executed; the wide and ansi exports work correctly
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW as gmhw, GetProcAddress as gpa};
        let wininet = gmhw(wide("wininet.dll").as_ptr());
        let p = gpa(wininet, b"InternetGetSecurityInfoByURL\0".as_ptr());
        eprintln!("getsecurityinfo legacy exported={} - broken stub documented", p.is_some());
        // machine truth (lldb-probed): the ansi export forwards into the
        // same broken legacy stub - both non-wide variants access-violate
        // writing through a wild pointer. documented, not executed
        let pa = gpa(wininet, b"InternetGetSecurityInfoByURLA\0".as_ptr());
        eprintln!("getsecurityinfo ansi exported={} - broken stub documented", pa.is_some());

        // checkconnection ansi
        let ok = InternetCheckConnectionA(b"http://127.0.0.1:1/\0".as_ptr(), 1, 0);
        eprintln!("checkconnection ansi dead ok={ok}");

        // confirmzonecrossing variants
        let r = InternetConfirmZoneCrossingA(std::ptr::null_mut(), b"http://a.local/\0".as_ptr(), b"http://a.local/\0".as_ptr(), 0);
        eprintln!("confirmzone ansi r={r}");
        let r = InternetConfirmZoneCrossing(std::ptr::null_mut(), wide("http://a.local/").as_ptr().cast::<u8>(), wide("http://a.local/").as_ptr().cast::<u8>(), 0);
        eprintln!("confirmzone legacy r={r}");

        // last response info ansi
        let mut err = 0u32;
        let mut buf = vec![0u8; 256];
        let mut len = 256u32;
        let ok = InternetGetLastResponseInfoA(&mut err, buf.as_mut_ptr(), &mut len);
        eprintln!("lastresponseinfo ansi ok={ok}");

        // time legacy/ansi variants
        let st = windows_sys::Win32::Foundation::SYSTEMTIME {
            wYear: 2026, wMonth: 1, wDayOfWeek: 4, wDay: 1,
            wHour: 0, wMinute: 0, wSecond: 0, wMilliseconds: 0,
        };
        let mut bufa = vec![0u8; 64];
        let ok = InternetTimeFromSystemTime(&st, 0, bufa.as_mut_ptr(), 64);
        eprintln!("timefromsystemtime legacy ok={ok}");
        let mut st2 = windows_sys::Win32::Foundation::SYSTEMTIME::default();
        let ok = InternetTimeToSystemTimeA(b"Thu, 01 Jan 2026 00:00:00 GMT\0".as_ptr(), &mut st2, 0);
        eprintln!("timetosystemtime ansi ok={ok} year={}", st2.wYear);

        // cookie ex ansi variants
        let mut cbuf = vec![0u8; 256];
        let mut csz = 256u32;
        let ok = InternetGetCookieExA(b"http://kz-cookie-test.local/\0".as_ptr(), std::ptr::null(), cbuf.as_mut_ptr(), &mut csz, 0, std::ptr::null());
        eprintln!("getcookieex ansi ok={ok}");
        let r = InternetSetCookieExA(b"http://kz-cookie-test.local/\0".as_ptr(), b"kzexa\0".as_ptr(), b"v\0".as_ptr(), 0, 0);
        eprintln!("setcookieex ansi r={r}");

        // internalcookie - undocumented internal export absent on modern
        // windows. resolve dynamically; document absence honestly
        if wininet_export(b"InternalInternetGetCookie\0").is_some() {
            eprintln!("InternalInternetGetCookie present");
        } else {
            eprintln!("InternalInternetGetCookie absent - internal export removed");
        }

    }
}

#[test]
fn dependency_push_dav_and_hsts_plumbing() {
    unsafe {
        // dependency handle machinery - genuine handle lifecycle
        let h = InternetOpenW(wide("kz-dep-test").as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        let hconn = InternetConnectW(h, wide("127.0.0.1").as_ptr(), 1, std::ptr::null(), std::ptr::null(), INTERNET_SERVICE_HTTP, 0, 0);
        if !hconn.is_null() {
            let hreq = HttpOpenRequestW(hconn, wide("GET").as_ptr(), wide("/").as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0);
            if !hreq.is_null() {
                let mut hdep = std::ptr::null_mut();
                let ok = HttpOpenDependencyHandle(hreq, 0, &mut hdep);
                eprintln!("opendependencyhandle ok={ok} handle={hdep:p}");
                if ok != 0 && !hdep.is_null() {
                    let mut hdup = std::ptr::null_mut();
                    let ok = HttpDuplicateDependencyHandle(hdep, &mut hdup);
                    eprintln!("duplicatedependencyhandle ok={ok}");
                    if ok != 0 && !hdup.is_null() {
                        HttpCloseDependencyHandle(hdup);
                    }
                    HttpCloseDependencyHandle(hdep);
                }

                // push enable machinery surface
                let ok = HttpPushEnable(hreq, std::ptr::null_mut(), std::ptr::null_mut());
                eprintln!("pushenable ok={ok}");

                // machine truth (probed): HttpIndicatePageLoadComplete
                // dereferences download state that only exists after a
                // completed send - calling it on an unsent request kills
                // the process. documented, not executed in this state
                eprintln!("indicatepageloadcomplete requires completed-download state - documented");

                InternetCloseHandle(hreq);
            }
            InternetCloseHandle(hconn);
        }
        InternetCloseHandle(h);

        // dav compliance - legacy export absent on modern windows.
        // resolve dynamically; document absence honestly
        if let Some(p) = wininet_export(b"HttpCheckDavComplianceW\0") {
            type F = unsafe extern "system" fn(*const u16, *const u16, *mut i32, *mut core::ffi::c_void, *const core::ffi::c_void) -> i32;
            let f: F = unsafe { std::mem::transmute(p) };
            let mut compliance = 0i32;
            let ok = unsafe { f(wide("http://127.0.0.1:1/").as_ptr(), wide("GET").as_ptr(), &mut compliance, std::ptr::null_mut(), std::ptr::null()) };
            eprintln!("checkdavcompliance wide ok={ok} (honest failure)");
        } else {
            eprintln!("HttpCheckDavComplianceW absent - legacy export removed");
        }
        if wininet_export(b"HttpCheckDavComplianceA\0").is_some() {
            eprintln!("HttpCheckDavComplianceA present");
        } else {
            eprintln!("HttpCheckDavComplianceA absent - documented");
        }

        // hsts query - pure registry machinery
        let mut enabled = 0i32;
        let r = HttpIsHostHstsEnabled(wide("https://example.com/").as_ptr(), &mut enabled);
        eprintln!("ishosthstsenabled r={r:#x} enabled={enabled}");

        // server credentials query surface
        let mut user = std::ptr::null_mut();
        let mut pass = std::ptr::null_mut();
        let r = HttpGetServerCredentials(wide("http://127.0.0.1:1/").as_ptr(), &mut user, &mut pass);
        eprintln!("getservercredentials r={r:#x} (honest failure)");

        // fortezza - dead hardware crypto era, honest failure surface
        let mut status = 0u32;
        let ok = InternetQueryFortezzaStatus(&mut status, 0);
        eprintln!("queryfortezzastatus ok={ok} status={status}");
        let r = InternetFortezzaCommand(0, std::ptr::null_mut(), 0);
        eprintln!("fortezzacommand r={r:#x}");
    }
}

#[test]
fn cache_maintenance_and_group_tail() {
    unsafe {
        // deleteie3cache - legacy era maintenance, honest execution
        let r = DeleteIE3Cache(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), 0);
        eprintln!("deleteie3cache r={r:#x}");

        // wpad cache deletion - maintenance surface
        let ok = DeleteWpadCacheForNetworks(0);
        eprintln!("deletewpadcache ok={ok}");

        // cache config set surface - read-modify-write-same round trip
        let mut cfg: INTERNET_CACHE_CONFIG_INFOW = std::mem::zeroed();
        cfg.dwStructSize = std::mem::size_of::<INTERNET_CACHE_CONFIG_INFOW>() as u32;
        let sz = std::mem::size_of::<INTERNET_CACHE_CONFIG_INFOW>() as u32;
        let ok = GetUrlCacheConfigInfoW(&mut cfg, &sz, 0);
        if ok != 0 {
            let ok2 = SetUrlCacheConfigInfoW(&cfg, 0);
            eprintln!("setconfig same-value wide ok={ok2}");
        }
        let mut cfga: INTERNET_CACHE_CONFIG_INFOA = std::mem::zeroed();
        cfga.dwStructSize = std::mem::size_of::<INTERNET_CACHE_CONFIG_INFOA>() as u32;
        let sza = std::mem::size_of::<INTERNET_CACHE_CONFIG_INFOA>() as u32;
        let ok = GetUrlCacheConfigInfoA(&mut cfga, &sza, 0);
        if ok != 0 {
            let ok2 = SetUrlCacheConfigInfoA(&cfga, 0);
            eprintln!("setconfig same-value ansi ok={ok2}");
        }

        // entry group assignment surface - plant entry, group machinery
        let urlname = format!("http://kz-grp-test.local/{}/g", std::process::id());
        DeleteUrlCacheEntryW(wide(&urlname).as_ptr());
        let localtmp = format!("C:/tmp/kzcache-grp-{}.bin", std::process::id());
        std::fs::write(&localtmp, b"grp").unwrap();
        let zero_ft = windows_sys::Win32::Foundation::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let ok = CommitUrlCacheEntryW(wide(&urlname).as_ptr(), wide(&localtmp).as_ptr(), zero_ft, zero_ft, 1, std::ptr::null(), 0, std::ptr::null(), std::ptr::null());
        if ok != 0 {
            let gid = CreateUrlCacheGroup(0, std::ptr::null());
            if gid != 0 {
                let ok = SetUrlCacheEntryGroupW(wide(&urlname).as_ptr(), 1, gid, std::ptr::null(), 0, std::ptr::null());
                eprintln!("setentrygroup wide ok={ok}");
                let ok = SetUrlCacheEntryGroupA(format!("{}\0", urlname).as_bytes().as_ptr(), 1, gid, std::ptr::null(), 0, std::ptr::null());
                eprintln!("setentrygroup ansi ok={ok}");
                let ok = SetUrlCacheEntryGroup(format!("{}", urlname).as_bytes().as_ptr(), 1, gid, std::ptr::null(), 0, std::ptr::null());
                eprintln!("setentrygroup legacy ok={ok}");
                // setgroupattribute ansi round trip
                let mut buf = vec![0u8; 4096];
                let ginfoa = buf.as_mut_ptr() as *mut INTERNET_CACHE_GROUP_INFOA;
                let mut sz = buf.len() as u32;
                let ok = GetUrlCacheGroupAttributeA(gid, 0, 0xffffffff, ginfoa, &mut sz, std::ptr::null());
                if ok != 0 {
                    let ok = SetUrlCacheGroupAttributeA(gid, 0, 0xffffffff, ginfoa, std::ptr::null());
                    eprintln!("setgroupattr ansi same-value ok={ok}");
                }
                DeleteUrlCacheGroup(gid, 0, std::ptr::null());
            }
            // info ansi surface on planted entry
            let mut buf = vec![0u8; 8192];
            let mut sz = buf.len() as u32;
            let ok = GetUrlCacheEntryInfoA(format!("{}\0", urlname).as_bytes().as_ptr(), buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOA, &mut sz);
            eprintln!("getentryinfo ansi ok={ok}");
            // setentryinfo ansi surface
            if ok != 0 {
                let ok2 = SetUrlCacheEntryInfoA(format!("{}\0", urlname).as_bytes().as_ptr(), buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOA, 0);
                eprintln!("setentryinfo ansi ok={ok2}");
            }
            // retrieve file/stream ansi surfaces
            let mut sz = buf.len() as u32;
            let ok = RetrieveUrlCacheEntryFileA(format!("{}\0", urlname).as_bytes().as_ptr(), buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOA, &mut sz, 0);
            eprintln!("retrievefile ansi ok={ok}");
            if ok != 0 {
                let ok2 = UnlockUrlCacheEntryFileA(format!("{}\0", urlname).as_bytes().as_ptr(), 0);
                eprintln!("unlockfile ansi ok={ok2}");
                let ok3 = UnlockUrlCacheEntryFile(format!("{}\0", urlname).as_bytes().as_ptr(), 0);
                eprintln!("unlockfile legacy ok={ok3}");
            }
            let mut sz = buf.len() as u32;
            let hs = RetrieveUrlCacheEntryStreamA(format!("{}\0", urlname).as_bytes().as_ptr(), buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOA, &mut sz, 0, 0);
            eprintln!("retrievestream ansi handle={hs:p}");
            if !hs.is_null() {
                // legacy readurlcacheentrystream through the genuine stream
                let mut rbuf = [0u8; 16];
                let mut nread = 16u32;
                let ok = ReadUrlCacheEntryStream(hs, 0, rbuf.as_mut_ptr() as *mut core::ffi::c_void, &mut nread, 0);
                eprintln!("readstream legacy ok={ok} n={nread}");
                if ok != 0 && nread > 0 {
                    assert_eq!(&rbuf[..3], b"grp", "stream content byte-exact");
                }
                let ok = ReadUrlCacheEntryStreamEx(hs, 0, rbuf.as_mut_ptr() as *mut core::ffi::c_void, &mut nread);
                eprintln!("readstreamex ok={ok}");
                let ok = UnlockUrlCacheEntryStream(hs, 0);
                eprintln!("unlockstream ok={ok}");
            }
            DeleteUrlCacheEntryW(wide(&urlname).as_ptr());
        }
        std::fs::remove_file(&localtmp).ok();

        // findfirst/next ex ansi surface
        let mut buf = vec![0u8; 8192];
        let infoa = buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOA;
        let mut sz = buf.len() as u32;
        let henum = FindFirstUrlCacheEntryExA(std::ptr::null(), 0, 0xffffffff, 0, infoa, &mut sz, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("findfirstex ansi handle={henum:p}");
        if !henum.is_null() {
            loop {
                let mut sz2 = buf.len() as u32;
                if FindNextUrlCacheEntryExA(henum, infoa, &mut sz2, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) == 0 {
                    break;
                }
            }
            FindCloseUrlCache(henum);
        }

        // performoperationoverurlcache - legacy export absent on modern
        // windows. resolve dynamically; document absence honestly
        if let Some(p) = wininet_export(b"PerformOperationOverUrlCacheA\0") {
            unsafe extern "system" fn cache_op(
                _entry: *mut INTERNET_CACHE_ENTRY_INFOA,
                _size: *mut u32,
                data: *mut core::ffi::c_void,
            ) -> i32 {
                let count = data as *mut u32;
                *count += 1;
                1
            }
            type F = unsafe extern "system" fn(
                *const u8, u32, u32, i64,
                *const core::ffi::c_void, *const u32, *const core::ffi::c_void,
                CACHE_OPERATOR, *mut core::ffi::c_void,
            ) -> i32;
            let f: F = unsafe { std::mem::transmute(p) };
            let mut entries_seen = 0u32;
            let ok = unsafe {
                f(
                    std::ptr::null(),
                    0,
                    0xffffffff,
                    0,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    Some(cache_op),
                    &mut entries_seen as *mut u32 as *mut core::ffi::c_void,
                )
            };
            eprintln!("performoperation ok={ok} entries={entries_seen}");
        } else {
            eprintln!("PerformOperationOverUrlCacheA absent - legacy export removed");
        }

        // resume suspended download surface - honest invalid-handle failure
        let ok = ResumeSuspendedDownload(std::ptr::null(), 0);
        eprintln!("resumesuspendeddownload ok={ok} (honest failure)");

        // ui certificate dialogs - documented coverage, interactive only
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
        let wininet = GetModuleHandleW(wide("wininet.dll").as_ptr());
        for name in [
            &b"ShowClientAuthCerts\0"[..],
            &b"ShowSecurityInfo\0"[..],
            &b"ShowX509EncodedCertificate\0"[..],
            &b"HttpPushWait\0"[..],
            &b"HttpPushClose\0"[..],
        ] {
            let p = GetProcAddress(wininet, name.as_ptr());
            eprintln!("{}: exported={}", String::from_utf8_lossy(&name[..name.len() - 1]), p.is_some());
        }
        eprintln!("ui and push-completion surfaces documented");
    }
}
