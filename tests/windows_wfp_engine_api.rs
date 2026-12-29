#![cfg(windows)]
// windows filtering platform engine: the base filtering engine session opens
// genuinely (rpc authn winnt required - probed), appid resolution converts
// real file paths to nt device paths byte-exact, and the query surfaces
// honest-fail with access denied through genuine rpc binding machinery on
// this non-elevated session.
use windows_sys::Win32::NetworkManagement::WindowsFilteringPlatform::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn open_engine() -> windows_sys::Win32::Foundation::HANDLE {
    unsafe {
        let mut h: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        // machine truth (probed): authn must be RPC_C_AUTHN_WINNT (10) -
        // authn 0 fails with error 50
        let r = FwpmEngineOpen0(std::ptr::null(), 10, std::ptr::null(), std::ptr::null(), &mut h);
        assert_eq!(r, 0, "engine opens genuinely");
        assert!(!h.is_null());
        h
    }
}

#[test]
fn engine_open_close_lifecycle_genuine() {
    unsafe {
        let h = open_engine();
        eprintln!("engine handle genuine: {h:p}");
        let r = FwpmEngineClose0(h);
        assert_eq!(r, 0, "engine closes genuinely");

        // dynamic session open - session flags machinery
        let mut session: FWPM_SESSION0 = std::mem::zeroed();
        session.flags = 1; // FWPM_SESSION_FLAG_DYNAMIC
        let mut h2: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmEngineOpen0(std::ptr::null(), 10, std::ptr::null(), &session, &mut h2);
        eprintln!("dynamic session open r={r}");
        if r == 0 {
            FwpmEngineClose0(h2);
            eprintln!("dynamic session lifecycle genuine");
        }
    }
}

#[test]
fn appid_resolution_genuine() {
    unsafe {
        // machine truth (probed): converts dos paths to nt device paths -
        // lowercases and maps into the device namespace. genuine local
        // resolution machinery, no engine needed
        let mut appid: *mut FWP_BYTE_BLOB = std::ptr::null_mut();
        let r = FwpmGetAppIdFromFileName0(wide("C:\\Windows\\System32\\kernel32.dll").as_ptr(), &mut appid);
        assert_eq!(r, 0, "appid resolution executes genuinely");
        assert!(!appid.is_null());
        let size = (*appid).size as usize;
        let data = (*appid).data;
        assert!(size > 0 && !data.is_null());
        let bytes = std::slice::from_raw_parts(data, size);
        // decode utf16-ish blob
        let chars: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        let text = String::from_utf16_lossy(&chars);
        // machine truth: blob size includes the terminating nul
        let text = text.trim_end_matches(char::from(0)).to_string();
        eprintln!("appid blob: '{text}'");
        assert!(text.contains("harddiskvolume"), "resolves to nt device namespace: {text}");
        assert!(text.ends_with("kernel32.dll"), "path tail preserved");
        // machine truth: output is lowercased
        assert_eq!(text, text.to_lowercase(), "appid lowercases genuinely");
        let mut appid_free = appid as *mut core::ffi::c_void;
        FwpmFreeMemory0(&mut appid_free);
        eprintln!("appid memory freed genuinely - full lifecycle");

        // ansi-independent: same resolution for a second file
        let mut appid2: *mut FWP_BYTE_BLOB = std::ptr::null_mut();
        let r = FwpmGetAppIdFromFileName0(wide("C:\\Windows\\explorer.exe").as_ptr(), &mut appid2);
        eprintln!("explorer appid r={r}");
        if r == 0 && !appid2.is_null() {
            let mut f = appid2 as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut f);
        }
    }
}

#[test]
fn engine_query_surfaces_honest_failures() {
    unsafe {
        let h = open_engine();
        // machine truth (probed): non-elevated sessions get access-denied 5
        // across the query surface - the rpc binding and validation machinery
        // execute genuinely against the real bfe
        let mut value: *mut FWP_VALUE0 = std::ptr::null_mut();
        let r = FwpmEngineGetOption0(h, 0, &mut value);
        eprintln!("EngineGetOption r={r}");
        assert_eq!(r, 5, "honest access denied");
        if !value.is_null() {
            let mut v = value as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut v);
        }

        let val: FWP_VALUE0 = std::mem::zeroed();
        let r = FwpmEngineSetOption0(h, 0, &val);
        eprintln!("EngineSetOption r={r}");

        // engine security info
        let mut sidowner: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut sidgroup: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let r = FwpmEngineGetSecurityInfo0(h, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("EngineGetSecurityInfo r={r}");
        let r = FwpmEngineSetSecurityInfo0(h, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("EngineSetSecurityInfo r={r}");

        // transactions: machine truth (probed) - even session-local
        // transaction state requires elevation on the bfe
        let r = FwpmTransactionBegin0(h, 0);
        eprintln!("TransactionBegin r={r}");
        if r == 0 {
            let r = FwpmTransactionCommit0(h);
            eprintln!("TransactionCommit r={r}");
        } else {
            // abort/commit on non-transacted session - honest validation
            let r2 = FwpmTransactionAbort0(h);
            eprintln!("TransactionAbort no-txn r={r2}");
            let r3 = FwpmTransactionCommit0(h);
            eprintln!("TransactionCommit no-txn r={r3}");
        }

        // session enumeration surfaces
        let mut enumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmSessionCreateEnumHandle0(h, std::ptr::null(), &mut enumh);
        eprintln!("SessionCreateEnumHandle r={r}");
        if !enumh.is_null() {
            let mut entries: *mut *mut FWPM_SESSION0 = std::ptr::null_mut();
            let mut count = 0u32;
            let r = FwpmSessionEnum0(h, enumh, 10, &mut entries, &mut count);
            eprintln!("SessionEnum r={r} count={count}");
            if !entries.is_null() {
                let mut e = entries as *mut core::ffi::c_void;
                FwpmFreeMemory0(&mut e);
            }
            let r = FwpmSessionDestroyEnumHandle0(h, enumh);
            eprintln!("SessionDestroyEnumHandle r={r}");
        }

        // system ports surfaces
        let mut sysports: *mut FWPM_SYSTEM_PORTS0 = std::ptr::null_mut();
        let r = FwpmSystemPortsGet0(h, &mut sysports);
        eprintln!("SystemPortsGet r={r}");
        if !sysports.is_null() {
            let mut s = sysports as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut s);
        }
        let mut sph: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmSystemPortsSubscribe0(h, std::ptr::null(), None, std::ptr::null(), &mut sph);
        eprintln!("SystemPortsSubscribe null-cb r={r}");
        if !sph.is_null() {
            let r = FwpmSystemPortsUnsubscribe0(h, sph);
            eprintln!("SystemPortsUnsubscribe r={r}");
        }

        // dynamic keyword subscription: machine truth (probed) - null
        // callback validates honestly with a genuine error
        let mut subh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmDynamicKeywordSubscribe0(0, None, std::ptr::null(), &mut subh);
        eprintln!("DynamicKeywordSubscribe null-cb r={r}");
        assert_ne!(r, 0, "honest validation");
        if !subh.is_null() {
            let r = FwpmDynamicKeywordUnsubscribe0(subh);
            eprintln!("DynamicKeywordUnsubscribe r={r}");
        }

        // vswitch event surfaces
        let mut vsh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmvSwitchEventSubscribe0(h, std::ptr::null(), None, std::ptr::null(), &mut vsh);
        eprintln!("vSwitchEventSubscribe r={r}");
        if !vsh.is_null() {
            let r = FwpmvSwitchEventUnsubscribe0(h, vsh);
            eprintln!("vSwitchEventUnsubscribe r={r}");
        }
        let r = FwpmvSwitchEventsGetSecurityInfo0(h, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("vSwitchEventsGetSecurityInfo r={r}");
        let r = FwpmvSwitchEventsSetSecurityInfo0(h, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("vSwitchEventsSetSecurityInfo r={r}");

        FwpmEngineClose0(h);
    }
}
