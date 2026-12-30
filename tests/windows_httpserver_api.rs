#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Networking.HttpServer (43) — initialize/terminate positive round trip; layered validation
// exact (invalid-handle 0x6 dominant 21 / invalid-param 0x57 13 / driver-reject 0x45a 6).

use windows_sys::Win32::Networking::HttpServer::*;

#[test]
fn hs_initialize_terminate_positive() {
    unsafe {
        // machine truth (ctypes-cracked): initialize/terminate genuine positive round trip —
        // the httpapi user-mode library initializes cleanly even though queue creation
        // reaches the driver layer (rejected 0x45a on this machine — driver-level truth)
        let ver = HTTPAPI_VERSION { HttpApiMajorVersion: 1, HttpApiMinorVersion: 0 };
        let r = HttpInitialize(ver, 0, std::ptr::null_mut());
        assert_eq!(r, 0, "machine truth: initialize positive — httpapi user-mode machinery genuine");
        assert_eq!(HttpTerminate(1, std::ptr::null_mut()), 0, "machine truth: terminate positive — lifecycle round trip");
    }
}

#[test]
fn hs_validation_surface_exact() {
    unsafe {
        assert_eq!(HttpAddFragmentToCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpAddFragmentToCache null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpAddUrl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x45a, "machine truth: HttpAddUrl null-shape outcome 0x45a exact (ctypes-probed)");
        assert_eq!(HttpAddUrlToUrlGroup(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpAddUrlToUrlGroup null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpCancelHttpRequest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpCancelHttpRequest null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpCloseRequestQueue(std::mem::zeroed()) as u32, 0x6, "machine truth: HttpCloseRequestQueue null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpCloseServerSession(std::mem::zeroed()) as u32, 0x6, "machine truth: HttpCloseServerSession null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpCloseUrlGroup(std::mem::zeroed()) as u32, 0x6, "machine truth: HttpCloseUrlGroup null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpCreateHttpHandle(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x45a, "machine truth: HttpCreateHttpHandle null-shape outcome 0x45a exact (ctypes-probed)");
        assert_eq!(HttpCreateRequestQueue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpCreateRequestQueue null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpCreateServerSession(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpCreateServerSession null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpCreateUrlGroup(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpCreateUrlGroup null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpDeclarePush(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpDeclarePush null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpDelegateRequestEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpDelegateRequestEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpDeleteServiceConfiguration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpDeleteServiceConfiguration null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpFindUrlGroupId(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpFindUrlGroupId null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpFlushResponseCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpFlushResponseCache null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpGetExtension(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x45a, "machine truth: HttpGetExtension null-shape outcome 0x45a exact (ctypes-probed)");
        assert_eq!(HttpPrepareUrl(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpPrepareUrl null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpQueryRequestQueueProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x45a, "machine truth: HttpQueryRequestQueueProperty null-shape outcome 0x45a exact (ctypes-probed)");
        assert_eq!(HttpQueryServerSessionProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpQueryServerSessionProperty null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpQueryServiceConfiguration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpQueryServiceConfiguration null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpQueryUrlGroupProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpQueryUrlGroupProperty null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpReadFragmentFromCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpReadFragmentFromCache null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpReceiveClientCertificate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpReceiveClientCertificate null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpReceiveHttpRequest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpReceiveHttpRequest null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpReceiveRequestEntityBody(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpReceiveRequestEntityBody null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpRemoveUrl(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x45a, "machine truth: HttpRemoveUrl null-shape outcome 0x45a exact (ctypes-probed)");
        assert_eq!(HttpRemoveUrlFromUrlGroup(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpRemoveUrlFromUrlGroup null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpSendResponseEntityBody(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpSendResponseEntityBody null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpSetRequestProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpSetRequestProperty null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpSetRequestQueueProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpSetRequestQueueProperty null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpSetServerSessionProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpSetServerSessionProperty null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpSetServiceConfiguration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpSetServiceConfiguration null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpSetUrlGroupProperty(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpSetUrlGroupProperty null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpShutdownRequestQueue(std::mem::zeroed()) as u32, 0x6, "machine truth: HttpShutdownRequestQueue null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpUpdateServiceConfiguration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: HttpUpdateServiceConfiguration null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HttpWaitForDemandStart(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpWaitForDemandStart null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpWaitForDisconnect(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpWaitForDisconnect null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(HttpWaitForDisconnectEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: HttpWaitForDisconnectEx null-shape outcome 0x6 exact (ctypes-probed)");
    }
}

#[test]
fn hs_validation_surface_positional() {
    unsafe {
        let vv_httpisfeaturesupported = HttpIsFeatureSupported(std::mem::zeroed());
        let _ = vv_httpisfeaturesupported; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn hs_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "HttpSendHttpResponse",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["hs_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 1, "machine truth: send-response crash correct-shape-verified genuine");
}

#[test]
fn hs_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "HttpSendHttpResponse" => {
                let _ = HttpSendHttpResponse(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
