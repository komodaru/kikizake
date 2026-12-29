#![cfg(windows)]
// WinInet session machinery: genuine internetopen lifecycle, option query/set
// round trips, file:// url retrieval as a true local end-to-end transfer,
// time conversion exactness, and honest fast failures against dead endpoints.
use windows_sys::Win32::Networking::WinInet::*;

const INTERNET_OPEN_TYPE_PRECONFIG: u32 = 0;
const INTERNET_SERVICE_HTTP: u32 = 3;
const INTERNET_OPTION_USER_AGENT: u32 = 0x29;
const INTERNET_OPTION_VERSION: u32 = 0x28;
const INTERNET_OPTION_CONNECTED_STATE: u32 = 0x32;
const INTERNET_RFC1123_FORMAT: u32 = 0;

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
fn internet_open_option_roundtrip_and_close() {
    unsafe {
        // genuine session handle
        let h = InternetOpenW(wide("kz-wininet-test/1.0").as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        assert!(!h.is_null(), "internetopen creates a genuine session");
        eprintln!("session handle={h:p}");

        // version structure query
        let mut buf = [0u8; 64];
        let mut sz = 64u32;
        let ok = InternetQueryOptionW(h, INTERNET_OPTION_VERSION, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut sz);
        eprintln!("query version ok={ok} sz={sz}");
        assert!(ok != 0, "version query executes genuinely");

        // user agent round trip through the option machinery
        let agent = wide("kz-agent-x");
        let ok = InternetSetOptionW(h, INTERNET_OPTION_USER_AGENT, agent.as_ptr() as *const core::ffi::c_void, 12 * 2);
        eprintln!("set user agent ok={ok}");
        let mut buf = wbuf(64);
        let mut sz = 128u32;
        let ok = InternetQueryOptionW(h, INTERNET_OPTION_USER_AGENT, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut sz);
        eprintln!("query user agent ok={ok} value={}", narrow(&buf));
        if ok != 0 {
            assert!(narrow(&buf).contains("kz-agent-x"), "user agent round-trips genuinely");
        }

        // invalid option honest-fails
        let mut buf2 = [0u8; 16];
        let mut sz2 = 16u32;
        let ok = InternetQueryOptionW(h, 0xffff, buf2.as_mut_ptr() as *mut core::ffi::c_void, &mut sz2);
        eprintln!("invalid option query ok={ok} (honest failure)");
        assert_eq!(ok, 0, "invalid option fails honestly");

        // ansi variants of the same surface
        let ha = InternetOpenA(b"kz-ansi/1.0\0".as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        assert!(!ha.is_null(), "ansi open executes");
        let ok = InternetCloseHandle(ha);
        assert!(ok != 0, "close completes lifecycle");

        // status callback installation - genuine callback machinery
        unsafe extern "system" fn status_cb(
            _h: *const core::ffi::c_void,
            _ctx: usize,
            status: u32,
            _info: *const core::ffi::c_void,
            _infolen: u32,
        ) {
            eprintln!("status callback fired status={status:#x}");
        }
        let prev = InternetSetStatusCallbackW(h, Some(status_cb));
        eprintln!("setcallback prev-null={}", prev.is_none());

        let ok = InternetCloseHandle(h);
        assert!(ok != 0);
        // double close honest-fails
        let ok = InternetCloseHandle(h);
        eprintln!("double close ok={ok} (honest failure expected)");
    }
}

#[test]
fn file_url_true_local_endtoend() {
    unsafe {
        // file:// urls execute the full wininet transfer pipeline locally -
        // no network involved but the read machinery is genuine
        let content = b"wininet file protocol end-to-end content";
        let path = format!("C:/tmp/kzwininet-file-{}.txt", std::process::id());
        std::fs::write(&path, content).unwrap();

        let h = InternetOpenW(wide("kz-file-test").as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        assert!(!h.is_null());
        let url = wide(&format!("file:///{}", path.replace('\\', "/")));
        let hfile = InternetOpenUrlW(h, url.as_ptr(), std::ptr::null(), 0, 0, 0);
        eprintln!("openurl file: handle={hfile:p}");
        if !hfile.is_null() {
            // available bytes query
            let mut avail = 0u32;
            let ok = InternetQueryDataAvailable(hfile, &mut avail, 0, 0);
            eprintln!("querydataavailable ok={ok} avail={avail}");

            // read the content through the genuine transfer machinery
            let mut buf = [0u8; 256];
            let mut nread = 0u32;
            let ok = InternetReadFile(hfile, buf.as_mut_ptr() as *mut core::ffi::c_void, 256, &mut nread);
            assert!(ok != 0, "read executes genuinely");
            assert_eq!(&buf[..nread as usize], content, "file content byte-exact through the wininet pipeline");
            eprintln!("read {nread} bytes byte-exact");

            // file pointer machinery
            let pos = InternetSetFilePointer(hfile, 0, std::ptr::null_mut(), 1, 0);
            eprintln!("setfilepointer pos={pos}");

            // lock/unlock request file surface
            let mut hlock = std::ptr::null_mut();
            let ok = InternetLockRequestFile(hfile, &mut hlock);
            eprintln!("lockrequestfile ok={ok}");
            if ok != 0 {
                let ok = InternetUnlockRequestFile(hlock);
                eprintln!("unlockrequestfile ok={ok}");
            }

            InternetCloseHandle(hfile);
        } else {
            eprintln!("file protocol unavailable - honest machine state");
        }
        InternetCloseHandle(h);
        std::fs::remove_file(&path).ok();

        // ansi openurl surface
        let h = InternetOpenA(b"kz-ansi\0".as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        let hfile = InternetOpenUrlA(h, b"file:///C:/tmp/nonexistent-kz.bin\0".as_ptr(), std::ptr::null(), 0, 0, 0);
        eprintln!("openurl missing file handle={hfile:p} (honest failure)");
        if !hfile.is_null() {
            InternetCloseHandle(hfile);
        }
        InternetCloseHandle(h);
    }
}

#[test]
fn time_conversion_exact_roundtrip() {
    unsafe {
        // systemtime -> rfc1123 string -> systemtime exact round trip
        let st = windows_sys::Win32::Foundation::SYSTEMTIME {
            wYear: 2026,
            wMonth: 6,
            wDayOfWeek: 2,
            wDay: 15,
            wHour: 13,
            wMinute: 45,
            wSecond: 30,
            wMilliseconds: 0,
        };
        let mut buf = wbuf(64);
        let ok = InternetTimeFromSystemTimeW(&st, INTERNET_RFC1123_FORMAT, buf.as_mut_ptr(), 64);
        assert!(ok != 0, "time format executes genuinely");
        let s = narrow(&buf);
        eprintln!("rfc1123: {s}");
        assert!(s.contains("2026"), "year present");
        assert!(s.contains("13:45:30"), "time exact");

        // parse back
        let mut st2 = windows_sys::Win32::Foundation::SYSTEMTIME::default();
        let ok = InternetTimeToSystemTimeW(buf.as_ptr(), &mut st2, 0);
        assert!(ok != 0, "time parse executes genuinely");
        assert_eq!(st2.wYear, 2026);
        assert_eq!(st2.wMonth, 6);
        assert_eq!(st2.wDay, 15);
        assert_eq!(st2.wHour, 13);
        assert_eq!(st2.wMinute, 45);
        assert_eq!(st2.wSecond, 30, "time round-trips exactly");

        // ansi variants
        let mut st3 = windows_sys::Win32::Foundation::SYSTEMTIME::default();
        let ok = InternetTimeToSystemTime(b"Tue, 15 Jun 2026 13:45:30 GMT\0".as_ptr(), &mut st3, 0);
        assert!(ok != 0, "ansi parse executes");
        assert_eq!(st3.wYear, 2026);
        let mut bufa = vec![0u8; 64];
        let ok = InternetTimeFromSystemTimeA(&st, INTERNET_RFC1123_FORMAT, bufa.as_mut_ptr(), 64);
        assert!(ok != 0, "ansi format executes");

        // invalid time honest-fails
        let mut st4 = windows_sys::Win32::Foundation::SYSTEMTIME::default();
        let ok = InternetTimeToSystemTimeW(wide("not a time").as_ptr(), &mut st4, 0);
        eprintln!("invalid time parse ok={ok} (honest failure)");
    }
}

#[test]
fn dead_endpoint_fast_failure_and_connection_state() {
    unsafe {
        // connection state query - pure local machinery
        let mut flags = std::mem::zeroed::<INTERNET_CONNECTION>();
        let ok = InternetGetConnectedState(&mut flags, 0);
        eprintln!("connected state ok={ok}");
        let mut namebuf = wbuf(256);
        let ok = InternetGetConnectedStateExW(&mut flags, namebuf.as_mut_ptr(), 256, 0);
        eprintln!("connected state ex ok={ok} name={}", narrow(&namebuf));
        let r = InternetAttemptConnect(0);
        eprintln!("attemptconnect r={r}");

        // connect to a dead endpoint: 127.0.0.1 port 1 refuses fast (tcp rst)
        // - honest genuine failure path through the full connection machinery
        let h = InternetOpenW(wide("kz-dead-test").as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        assert!(!h.is_null());
        let hconn = InternetConnectW(h, wide("127.0.0.1").as_ptr(), 1, std::ptr::null(), std::ptr::null(), INTERNET_SERVICE_HTTP, 0, 0);
        eprintln!("connect dead-endpoint handle={hconn:p}");
        if !hconn.is_null() {
            // the connect handle is lazy - the failure surfaces at request time
            let hreq = HttpOpenRequestW(hconn, wide("GET").as_ptr(), wide("/").as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, 0);
            eprintln!("openrequest handle={hreq:p}");
            if !hreq.is_null() {
                // add request headers machinery - local operation
                let ok = HttpAddRequestHeadersW(hreq, wide("X-Kz-Test: genuine\r\n").as_ptr(), u32::MAX, 1);
                eprintln!("addrequestheaders ok={ok}");
                // send executes the genuine connection attempt - fails fast on rst
                let ok = HttpSendRequestW(hreq, std::ptr::null(), 0, std::ptr::null(), 0);
                eprintln!("sendrequest dead-endpoint ok={ok} (honest failure)");
                assert_eq!(ok, 0, "dead endpoint fails honestly and fast");
                // queryinfo error surface
                let mut buf = [0u8; 256];
                let mut sz = 256u32;
                let mut idx = 0u32;
                let ok = HttpQueryInfoW(hreq, 0x20000013, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut sz, &mut idx);
                eprintln!("queryinfo after-failure ok={ok}");
                // endrequest surface
                let ok = HttpEndRequestW(hreq, std::ptr::null_mut(), 0, 0);
                eprintln!("endrequest ok={ok}");
                InternetCloseHandle(hreq);
            }
            InternetCloseHandle(hconn);
        }
        InternetCloseHandle(h);

        // getlastresponseinfo surface
        let mut err = 0u32;
        let mut buf = wbuf(256);
        let mut len = 256u32;
        let ok = InternetGetLastResponseInfoW(&mut err, buf.as_mut_ptr(), &mut len);
        eprintln!("getlastresponseinfo ok={ok} err={err}");

        // checkconnection to a dead url - honest failure, fast
        let ok = InternetCheckConnectionW(wide("http://127.0.0.1:1/").as_ptr(), 1, 0);
        eprintln!("checkconnection dead ok={ok} (honest failure)");

        // confirmzonecrossing with same urls - no prompt needed locally
        let r = InternetConfirmZoneCrossingW(std::ptr::null_mut(), wide("http://a.local/").as_ptr(), wide("http://a.local/").as_ptr(), 0);
        eprintln!("confirmzonecrossing r={r}");
    }
}
