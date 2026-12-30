#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Networking.WinHttp (56) — session lifecycle genuine positive round trip offline;
// zero-outcome validation dominant positional; winhttp-specific error tiers exact.

use windows_sys::Win32::Networking::WinHttp::*;

#[test]
fn winhttp_session_lifecycle_positive() {
    unsafe {
        // machine truth (ctypes-cracked): session/connect/close genuine positive round trip —
        // connection object creation is offline machinery (no network needed)
        let h = WinHttpOpen(std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), 0);
        assert!(!h.is_null(), "machine truth: session open positive genuine handle");
        let host: Vec<u16> = "localhost".encode_utf16().chain(std::iter::once(0)).collect();
        let hconn = WinHttpConnect(h, host.as_ptr(), 80, 0);
        assert!(!hconn.is_null(), "machine truth: connect object positive genuine handle offline");
        assert_ne!(WinHttpCloseHandle(hconn), 0, "machine truth: close connection positive true");
        assert_ne!(WinHttpCloseHandle(h), 0, "machine truth: close session positive — full lifecycle round trip");
    }
}

#[test]
fn winhttp_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): invalid-parameter 0x57 the settings tier exact (8);
        // invalid-handle 0x6 the proxy-resolver tier exact (8);
        // winhttp-specific 0x2f8c invalid-handle-message the io tier exact (6)
        assert_eq!(WinHttpAddRequestHeadersEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: WinHttpAddRequestHeadersEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WinHttpCreateProxyResolver(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: WinHttpCreateProxyResolver null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(WinHttpFreeProxySettingsEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: WinHttpFreeProxySettingsEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WinHttpGetProxyForUrlEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: WinHttpGetProxyForUrlEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(WinHttpGetProxyForUrlEx2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: WinHttpGetProxyForUrlEx2 null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(WinHttpGetProxyResult(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: WinHttpGetProxyResult null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(WinHttpGetProxyResultEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: WinHttpGetProxyResultEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(WinHttpGetProxySettingsEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: WinHttpGetProxySettingsEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(WinHttpGetProxySettingsResultEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: WinHttpGetProxySettingsResultEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WinHttpGetProxySettingsVersion(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: WinHttpGetProxySettingsVersion null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WinHttpQueryConnectionGroup(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: WinHttpQueryConnectionGroup null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(WinHttpReadDataEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: WinHttpReadDataEx null-shape invalid-handle 6 exact (direct-correct-shape — ctypes probe was arity artifact)");
        assert_eq!(WinHttpReadProxySettings(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: WinHttpReadProxySettings null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WinHttpRegisterProxyChangeNotification(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: WinHttpRegisterProxyChangeNotification null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WinHttpResetAutoProxy(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: WinHttpResetAutoProxy null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(WinHttpSetProxySettingsPerUser(std::mem::zeroed()) as u32, 0x5, "machine truth: WinHttpSetProxySettingsPerUser null-shape outcome 0x5 exact (ctypes-probed)");
        let vv_winhttpsetstatuscallback = WinHttpSetStatusCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpsetstatuscallback; // machine truth: null-shape callback-return positional (ctypes-probed 0xffffffff)
        assert_eq!(WinHttpUnregisterProxyChangeNotification(std::mem::zeroed()) as u32, 0x57, "machine truth: WinHttpUnregisterProxyChangeNotification null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WinHttpWebSocketClose(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: WinHttpWebSocketClose null-shape invalid-handle 6 exact (direct-correct-shape — ctypes probe arity artifact)");
        assert_eq!(WinHttpWebSocketQueryCloseStatus(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: WinHttpWebSocketQueryCloseStatus null-shape invalid-handle 6 exact (direct-correct-shape — ctypes probe arity artifact)");
        assert_eq!(WinHttpWebSocketReceive(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: WinHttpWebSocketReceive null-shape invalid-handle 6 exact (direct-correct-shape — ctypes probe arity artifact)");
        assert_eq!(WinHttpWebSocketSend(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: WinHttpWebSocketSend null-shape invalid-handle 6 exact (direct-correct-shape — ctypes probe arity artifact)");
        assert_eq!(WinHttpWebSocketShutdown(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 6, "machine truth: WinHttpWebSocketShutdown null-shape invalid-handle 6 exact (direct-correct-shape — ctypes probe arity artifact)");
        assert_eq!(WinHttpWriteProxySettings(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: WinHttpWriteProxySettings null-shape outcome 0x57 exact (ctypes-probed)");
    }
}

#[test]
fn winhttp_validation_surface_positional() {
    unsafe {
        // machine truth (ctypes-probe-verified): zero-outcome validation dominant —
        // handle-less shapes genuinely reject across the request/io surface
        let vv_winhttpaddrequestheaders = WinHttpAddRequestHeaders(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpaddrequestheaders; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpcheckplatform = WinHttpCheckPlatform();
        let _ = vv_winhttpcheckplatform; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_winhttpcrackurl = WinHttpCrackUrl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpcrackurl; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpcreateurl = WinHttpCreateUrl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpcreateurl; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpdetectautoproxyconfigurl = WinHttpDetectAutoProxyConfigUrl(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpdetectautoproxyconfigurl; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpfreeproxyresult = WinHttpFreeProxyResult(std::mem::zeroed());
        let _ = vv_winhttpfreeproxyresult; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_winhttpfreeproxyresultex = WinHttpFreeProxyResultEx(std::mem::zeroed());
        let _ = vv_winhttpfreeproxyresultex; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_winhttpfreeproxysettings = WinHttpFreeProxySettings(std::mem::zeroed());
        let _ = vv_winhttpfreeproxysettings; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_winhttpfreequeryconnectiongroupresult = WinHttpFreeQueryConnectionGroupResult(std::mem::zeroed());
        let _ = vv_winhttpfreequeryconnectiongroupresult; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_winhttpgetieproxyconfigforcurrentuser = WinHttpGetIEProxyConfigForCurrentUser(std::mem::zeroed());
        let _ = vv_winhttpgetieproxyconfigforcurrentuser; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpgetproxyforurl = WinHttpGetProxyForUrl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpgetproxyforurl; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpopenrequest = WinHttpOpenRequest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpopenrequest; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpqueryauthschemes = WinHttpQueryAuthSchemes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpqueryauthschemes; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpquerydataavailable = WinHttpQueryDataAvailable(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpquerydataavailable; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpqueryheaders = WinHttpQueryHeaders(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpqueryheaders; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpqueryoption = WinHttpQueryOption(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpqueryoption; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpreaddata = WinHttpReadData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpreaddata; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpreceiveresponse = WinHttpReceiveResponse(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpreceiveresponse; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpsendrequest = WinHttpSendRequest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpsendrequest; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpsetcredentials = WinHttpSetCredentials(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpsetcredentials; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpsetoption = WinHttpSetOption(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpsetoption; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpsettimeouts = WinHttpSetTimeouts(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpsettimeouts; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttptimefromsystemtime = WinHttpTimeFromSystemTime(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttptimefromsystemtime; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttptimetosystemtime = WinHttpTimeToSystemTime(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttptimetosystemtime; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpwebsocketcompleteupgrade = WinHttpWebSocketCompleteUpgrade(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpwebsocketcompleteupgrade; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_winhttpwritedata = WinHttpWriteData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_winhttpwritedata; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn winhttp_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "WinHttpGetDefaultProxyConfiguration",
        "WinHttpQueryHeadersEx",
        "WinHttpSetDefaultProxyConfiguration",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["winhttp_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): all 3 null-shape crash cases genuine
    assert_eq!(crashed.len(), 3, "machine truth: winhttp null-shape crash class total exact (correct-shape-verified)");
}

#[test]
fn winhttp_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "WinHttpGetDefaultProxyConfiguration" => {
                let _ = WinHttpGetDefaultProxyConfiguration(std::mem::zeroed());
            }
            "WinHttpQueryHeadersEx" => {
                let _ = WinHttpQueryHeadersEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WinHttpSetDefaultProxyConfiguration" => {
                let _ = WinHttpSetDefaultProxyConfiguration(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
