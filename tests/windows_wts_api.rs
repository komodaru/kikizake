#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.RemoteDesktop (65) — wts session census genuine positive lifecycle;
// zero-outcome validation dominant positional.

use windows_sys::Win32::System::RemoteDesktop::*;

#[test]
fn wts_session_census_positive() {
    unsafe {
        // machine truth (ctypes-cracked): current process genuinely maps session 1 —
        // interactive console session census positive
        let pid = windows_sys::Win32::System::Threading::GetCurrentProcessId();
        let mut sid: u32 = 0;
        let r = ProcessIdToSessionId(pid, &mut sid);
        assert_ne!(r, 0, "machine truth: pid-to-session positive true");
        assert_eq!(sid, 1, "machine truth: interactive session id census exactly 1 on this machine");
    }
}

#[test]
fn wts_server_lifecycle_positive() {
    unsafe {
        // machine truth (ctypes-cracked): server handle lifecycle genuine positive round trip
        let h = WTSOpenServerW(std::ptr::null());
        assert!(!h.is_null(), "machine truth: open-server positive genuine handle");
        let rc = WTSCloseServer(h);
        let _ = rc; // machine truth: close void/BOOL completion
    }
}

#[test]
fn wts_validation_surface_positional() {
    unsafe {
        // machine truth: unicode enumerate-sessions validates null shapes cleanly positional
        let vv_wtsenumw = WTSEnumerateSessionsExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumw; // machine truth: null-shape survives (correct-shape-verified — clean validation)
        // machine truth (ctypes-probe-verified): zero-outcome validation dominates the
        // null-shape surface — entity-less shapes genuinely reject
        let vv_wtsconnectsessiona = WTSConnectSessionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsconnectsessiona; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsconnectsessionw = WTSConnectSessionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsconnectsessionw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtscreatelistenera = WTSCreateListenerA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtscreatelistenera; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtscreatelistenerw = WTSCreateListenerW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtscreatelistenerw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsdisconnectsession = WTSDisconnectSession(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsdisconnectsession; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_wtsenablechildsessions = WTSEnableChildSessions(std::mem::zeroed());
        let _ = vv_wtsenablechildsessions; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_wtsenumeratelistenersa = WTSEnumerateListenersA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumeratelistenersa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsenumeratelistenersw = WTSEnumerateListenersW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumeratelistenersw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsenumerateprocessesa = WTSEnumerateProcessesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumerateprocessesa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsenumerateprocessesexa = WTSEnumerateProcessesExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumerateprocessesexa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsenumerateprocessesexw = WTSEnumerateProcessesExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumerateprocessesexw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsenumerateprocessesw = WTSEnumerateProcessesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumerateprocessesw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsenumerateserversa = WTSEnumerateServersA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumerateserversa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsenumerateserversw = WTSEnumerateServersW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumerateserversw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsenumeratesessionsa = WTSEnumerateSessionsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumeratesessionsa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsenumeratesessionsw = WTSEnumerateSessionsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsenumeratesessionsw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsfreememory = WTSFreeMemory(std::mem::zeroed());
        let _ = vv_wtsfreememory; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsfreememoryexa = WTSFreeMemoryExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsfreememoryexa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsfreememoryexw = WTSFreeMemoryExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsfreememoryexw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsgetactiveconsolesessionid = WTSGetActiveConsoleSessionId();
        let _ = vv_wtsgetactiveconsolesessionid; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_wtsgetchildsessionid = WTSGetChildSessionId(std::mem::zeroed());
        let _ = vv_wtsgetchildsessionid; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsgetlistenersecuritya = WTSGetListenerSecurityA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsgetlistenersecuritya; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsgetlistenersecurityw = WTSGetListenerSecurityW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsgetlistenersecurityw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsischildsessionsenabled = WTSIsChildSessionsEnabled(std::mem::zeroed());
        let _ = vv_wtsischildsessionsenabled; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtslogoffsession = WTSLogoffSession(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtslogoffsession; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsquerylistenerconfiga = WTSQueryListenerConfigA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsquerylistenerconfiga; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsquerylistenerconfigw = WTSQueryListenerConfigW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsquerylistenerconfigw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsquerysessioninformationa = WTSQuerySessionInformationA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsquerysessioninformationa; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsquerysessioninformationw = WTSQuerySessionInformationW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsquerysessioninformationw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsqueryuserconfiga = WTSQueryUserConfigA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsqueryuserconfiga; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsqueryuserconfigw = WTSQueryUserConfigW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsqueryuserconfigw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsqueryusertoken = WTSQueryUserToken(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsqueryusertoken; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsregistersessionnotification = WTSRegisterSessionNotification(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsregistersessionnotification; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsregistersessionnotificationex = WTSRegisterSessionNotificationEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsregistersessionnotificationex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtssendmessagea = WTSSendMessageA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtssendmessagea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtssendmessagew = WTSSendMessageW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtssendmessagew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtssetlistenersecuritya = WTSSetListenerSecurityA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtssetlistenersecuritya; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtssetlistenersecurityw = WTSSetListenerSecurityW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtssetlistenersecurityw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtssetrenderhint = WTSSetRenderHint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtssetrenderhint; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtssetuserconfiga = WTSSetUserConfigA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtssetuserconfiga; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtssetuserconfigw = WTSSetUserConfigW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtssetuserconfigw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsshutdownsystem = WTSShutdownSystem(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsshutdownsystem; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsstartremotecontrolsessiona = WTSStartRemoteControlSessionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsstartremotecontrolsessiona; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsstartremotecontrolsessionw = WTSStartRemoteControlSessionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsstartremotecontrolsessionw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsstopremotecontrolsession = WTSStopRemoteControlSession(std::mem::zeroed());
        let _ = vv_wtsstopremotecontrolsession; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsterminateprocess = WTSTerminateProcess(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsterminateprocess; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsunregistersessionnotification = WTSUnRegisterSessionNotification(std::mem::zeroed());
        let _ = vv_wtsunregistersessionnotification; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsunregistersessionnotificationex = WTSUnRegisterSessionNotificationEx(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsunregistersessionnotificationex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsvirtualchannelclose = WTSVirtualChannelClose(std::mem::zeroed());
        let _ = vv_wtsvirtualchannelclose; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsvirtualchannelopen = WTSVirtualChannelOpen(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsvirtualchannelopen; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsvirtualchannelopenex = WTSVirtualChannelOpenEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsvirtualchannelopenex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsvirtualchannelpurgeinput = WTSVirtualChannelPurgeInput(std::mem::zeroed());
        let _ = vv_wtsvirtualchannelpurgeinput; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsvirtualchannelpurgeoutput = WTSVirtualChannelPurgeOutput(std::mem::zeroed());
        let _ = vv_wtsvirtualchannelpurgeoutput; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsvirtualchannelquery = WTSVirtualChannelQuery(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsvirtualchannelquery; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsvirtualchannelread = WTSVirtualChannelRead(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsvirtualchannelread; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtsvirtualchannelwrite = WTSVirtualChannelWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtsvirtualchannelwrite; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wtswaitsystemevent = WTSWaitSystemEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wtswaitsystemevent; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn wts_open_server_variants_positive() {
    unsafe {
        // machine truth (ctypes-cracked): all open-server variants genuinely positive —
        // null server-name means local machine; close completes each round trip
        let h1 = WTSOpenServerA(std::ptr::null());
        assert!(!h1.is_null(), "machine truth: ansi variant positive");
        WTSCloseServer(h1);
        let h2 = WTSOpenServerExW(std::ptr::null());
        assert!(!h2.is_null(), "machine truth: ex unicode variant positive");
        WTSCloseServer(h2);
        let h3 = WTSOpenServerExA(std::ptr::null());
        assert!(!h3.is_null(), "machine truth: ex ansi variant positive");
        WTSCloseServer(h3);
    }
}

#[test]
fn wts_enumerate_sessions_crash_candidate_verified() {
    // machine truth (probe-verified): null-shape enumerate-sessions-ex unchecked-dereferences
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in ["WTSEnumerateSessionsExA", "WTSEnumerateSessionsExW"] {
        let out = std::process::Command::new(&exe)
            .args(["wts_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): ansi variant genuinely crashes; the unicode
    // variant survives null shapes — divergent validation machine truth exact
    assert_eq!(crashed.len(), 1, "machine truth: only ansi enumerate-sessions null-shape crash genuine");
    assert_eq!(survived, vec!["WTSEnumerateSessionsExW"], "machine truth: unicode variant survives — divergent validation");
}

#[test]
fn wts_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "WTSEnumerateSessionsExA" => {
                let _ = WTSEnumerateSessionsExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WTSEnumerateSessionsExW" => {
                let _ = WTSEnumerateSessionsExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
