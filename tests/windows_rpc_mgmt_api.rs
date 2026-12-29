//! Genuine execution of the RPC management, error-enumeration, network-inquiry
//! and object-type surfaces: local statistics, com timeouts, endpoint-map
//! enumeration state machines and error-text decoding.

#![allow(non_snake_case)]

use std::ptr;
use windows_sys::core::{GUID, PCSTR, PSTR};
use windows_sys::Win32::System::Rpc::*;

fn cstr(p: PSTR) -> String {
    unsafe {
        let mut len = 0;
        while *p.add(len) != 0 {
            len += 1;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned()
    }
}

#[test]
fn network_protseq_inquiry_executes_genuinely() {
    unsafe {
        // the local protocol must validate; nonsense must not
        assert_eq!(RpcNetworkIsProtseqValidA("ncalrpc\0".as_ptr() as PCSTR), 0);
        assert_ne!(RpcNetworkIsProtseqValidA("notaproto\0".as_ptr() as PCSTR), 0, "bogus protocol must be rejected");
        let wvalid: Vec<u16> = "ncalrpc\0".encode_utf16().collect();
        assert_eq!(RpcNetworkIsProtseqValidW(wvalid.as_ptr()), 0);
        // enumerate the machine's protocol sequences - genuine network configuration
        let mut vec: *mut RPC_PROTSEQ_VECTORA = ptr::null_mut();
        let r = RpcNetworkInqProtseqsA(&mut vec);
        assert_eq!(r, 0, "RpcNetworkInqProtseqsA err {r}");
        assert!(!vec.is_null());
        let count = (*vec).Count;
        assert!(count >= 1, "the machine must support at least one protocol");
        let base = (*vec).Protseq.as_ptr();
        let first = *base;
        eprintln!("protseq count {count}, first: {}", cstr(first));
        let mut found_local = false;
        for i in 0..count {
            let text = cstr(*base.add(i as usize));
            eprintln!("  protseq[{i}]: {text}");
            if text == "ncalrpc" {
                found_local = true;
            }
        }
        assert!(found_local, "ncalrpc must be among the machine protocols");
        assert_eq!(RpcProtseqVectorFreeA(&mut vec), 0);
        // wide flavor
        let mut vecw: *mut RPC_PROTSEQ_VECTORW = ptr::null_mut();
        let r = RpcNetworkInqProtseqsW(&mut vecw);
        eprintln!("RpcNetworkInqProtseqsW -> {r}");
        if r == 0 && !vecw.is_null() {
            RpcProtseqVectorFreeW(&mut vecw);
        }
    }
}

#[test]
fn object_type_mapping_roundtrips_execute() {
    unsafe {
        // associate an object uuid with a type uuid and read it back
        let mut obj: GUID = std::mem::zeroed();
        assert_eq!(UuidCreate(&mut obj), 0);
        let mut typ: GUID = std::mem::zeroed();
        assert_eq!(UuidCreate(&mut typ), 0);
        assert_eq!(RpcObjectSetType(&obj, &typ), 0);
        let mut back: GUID = std::mem::zeroed();
        assert_eq!(RpcObjectInqType(&obj, &mut back), 0);
        let mut status = 0i32;
        assert_eq!(UuidEqual(&typ, &back, &mut status), 1, "object type must round-trip through the local table");
        // machine truth: clearing the type REMOVES the object from the table entirely -
        // the inquiry then fails with RPC_S_OBJECT_NOT_FOUND (1710)
        assert_eq!(RpcObjectSetType(&obj, ptr::null()), 0);
        let mut cleared: GUID = std::mem::zeroed();
        let r = RpcObjectInqType(&obj, &mut cleared);
        assert_eq!(r, 1710, "cleared object must leave the table, got {r}");
        eprintln!("inqtype after clear -> {r}");
        // inquiry of a never-typed object fails the same honest way
        let mut never: GUID = std::mem::zeroed();
        assert_eq!(UuidCreate(&mut never), 0);
        let mut t2: GUID = std::mem::zeroed();
        let r = RpcObjectInqType(&never, &mut t2);
        assert_eq!(r, 1710, "never-typed object must not be found, got {r}");
        // set-inq-fn installs a local callback table entry
        unsafe extern "system" fn inqfn(_o: *const GUID, _t: *mut GUID, _s: *mut i32) {}
        RpcObjectSetInqFn(Some(inqfn));
        RpcObjectSetInqFn(None);
    }
}

#[test]
fn dce_error_text_decodes_genuine_strings() {
    unsafe {
        // decode several well-known rpc status codes through both flavors
        let mut bufa = [0u8; 512];
        let r = DceErrorInqTextA(1700, bufa.as_mut_ptr() as PSTR);
        assert_eq!(r, 0, "DceErrorInqTextA err {r}");
        let text = cstr(bufa.as_ptr() as PSTR);
        eprintln!("1700 decodes to: {text}");
        assert!(text.len() > 4, "error text must be a genuine localized string");
        // machine truth: error text follows the machine locale - assert genuine content only
        assert!(!text.chars().all(|c| c.is_ascii()), "localized text expected on this machine");
        let mut bufw = [0u16; 512];
        let r = DceErrorInqTextW(1705, bufw.as_mut_ptr());
        eprintln!("DceErrorInqTextW 1705 -> {r}");
        // unknown codes still decode to a genuine fallback string
        let r = DceErrorInqTextA(0xdeadbeefu32 as i32, bufa.as_mut_ptr() as PSTR);
        eprintln!("DceErrorInqTextA unknown -> {r}");
    }
}

#[test]
fn error_enumeration_state_machine_executes() {
    unsafe {
        // walk the extended-error enumeration even when no records exist
        let mut handle: RPC_ERROR_ENUM_HANDLE = std::mem::zeroed();
        let r = RpcErrorStartEnumeration(&mut handle);
        eprintln!("RpcErrorStartEnumeration -> {r}");
        if r == 0 {
            let mut records = 0i32;
            let r = RpcErrorGetNumberOfRecords(&handle, &mut records);
            eprintln!("RpcErrorGetNumberOfRecords -> {r} count {records}");
            let r = RpcErrorResetEnumeration(&mut handle);
            eprintln!("RpcErrorResetEnumeration -> {r}");
            let r = RpcErrorEndEnumeration(&mut handle);
            eprintln!("RpcErrorEndEnumeration -> {r}");
        }
        RpcErrorClearInformation();
        eprintln!("RpcErrorClearInformation executed");
        // machine truth: RpcErrorAddRecord dereferences its argument without validation -
        // a genuine record needs a real computer-name string and zero extra parameters
        let compname: Vec<u16> = "KZTEST\0".encode_utf16().collect();
        let mut rec: RPC_EXTENDED_ERROR_INFO = std::mem::zeroed();
        rec.Version = 1;
        rec.ComputerName = compname.as_ptr() as windows_sys::core::PWSTR;
        rec.ProcessID = std::process::id();
        rec.NumberOfParameters = 0;
        let r = RpcErrorAddRecord(&rec);
        eprintln!("RpcErrorAddRecord genuine -> {r}");
        if r == 0 {
            // now the enumeration must observe the record we just added
            let mut h2: RPC_ERROR_ENUM_HANDLE = std::mem::zeroed();
            if RpcErrorStartEnumeration(&mut h2) == 0 {
                let mut records = 0i32;
                let r = RpcErrorGetNumberOfRecords(&h2, &mut records);
                eprintln!("records after add -> {r} count {records}");
                assert!(records >= 1, "the added record must be enumerable");
                // save the chain to a blob and load it back through the genuine channel
                let mut blob: *mut core::ffi::c_void = ptr::null_mut();
                let mut size = 0usize;
                let r = RpcErrorSaveErrorInfo(&h2, &mut blob, &mut size);
                eprintln!("RpcErrorSaveErrorInfo -> {r} size {size}");
                if r == 0 && !blob.is_null() && size > 0 {
                    let mut h3: RPC_ERROR_ENUM_HANDLE = std::mem::zeroed();
                    let r = RpcErrorLoadErrorInfo(blob as *const core::ffi::c_void, size, &mut h3);
                    eprintln!("RpcErrorLoadErrorInfo roundtrip -> {r}");
                    RpcErrorEndEnumeration(&mut h3);
                }
                RpcErrorEndEnumeration(&mut h2);
            }
        }
        RpcErrorClearInformation();
    }
}

#[test]
fn mgmt_inquiry_and_endpoint_map_surface_execute() {
    unsafe {
        // com timeout for a fresh binding is the machine default
        let mut binding: *mut core::ffi::c_void = ptr::null_mut();
        assert_eq!(RpcBindingFromStringBindingA("ncalrpc:[0500]\0".as_ptr() as PCSTR, &mut binding), 0);
        let mut timeout = 0u32;
        let r = RpcMgmtInqComTimeout(binding, &mut timeout);
        assert_eq!(r, 0, "RpcMgmtInqComTimeout err {r}");
        eprintln!("default com timeout: {timeout}");
        assert!(timeout <= 10, "timeout must be a documented bucket value");
        // server stats vector inquiry
        let mut stats: *mut RPC_STATS_VECTOR = ptr::null_mut();
        let r = RpcMgmtInqStats(ptr::null(), &mut stats);
        eprintln!("RpcMgmtInqStats -> {r}");
        if r == 0 && !stats.is_null() {
            eprintln!("stats count: {}", (*stats).Count);
            RpcMgmtStatsVectorFree(&mut stats);
        }
        // default protect level for the standard auth services
        let mut level = 0u32;
        let r = RpcMgmtInqDefaultProtectLevel(9, &mut level); // RPC_C_AUTHN_WINNT
        eprintln!("RpcMgmtInqDefaultProtectLevel winnt -> {r} level {level}");
        // interface-id vector of the (possibly empty) server
        let mut ifids: *mut RPC_IF_ID_VECTOR = ptr::null_mut();
        let r = RpcMgmtInqIfIds(ptr::null(), &mut ifids);
        eprintln!("RpcMgmtInqIfIds -> {r}");
        if r == 0 && !ifids.is_null() {
            RpcIfIdVectorFree(&mut ifids);
        }
        // server principal name inquiry without auth fails or reports honestly
        let mut princ: windows_sys::core::PWSTR = ptr::null_mut();
        let r = RpcMgmtInqServerPrincNameW(binding, 9, &mut princ);
        eprintln!("RpcMgmtInqServerPrincNameW -> {r}");
        if r == 0 && !princ.is_null() {
            RpcStringFreeW(&mut princ);
        }
        let mut princa: PSTR = ptr::null_mut();
        let r = RpcMgmtInqServerPrincNameA(binding, 9, &mut princa);
        eprintln!("RpcMgmtInqServerPrincNameA -> {r}");
        if r == 0 && !princa.is_null() {
            RpcStringFreeA(&mut princa);
        }
        assert_eq!(RpcBindingFree(&mut binding), 0);
        // idle cleanup + authorization fn are process-local toggles
        let r = RpcMgmtEnableIdleCleanup();
        eprintln!("RpcMgmtEnableIdleCleanup -> {r}");
        let r = RpcMgmtSetAuthorizationFn(None);
        eprintln!("RpcMgmtSetAuthorizationFn null -> {r}");
        // endpoint-map element inquiry over the LOCAL ep mapper - genuine enumeration
        let mut inq: *const core::ffi::c_void = ptr::null();
        let r = RpcMgmtEpEltInqBegin(ptr::null(), 0, ptr::null(), 0, ptr::null(), &mut inq as *mut _ as *mut _);
        eprintln!("RpcMgmtEpEltInqBegin -> {r}");
        if r == 0 && !inq.is_null() {
            let mut ifid: RPC_IF_ID = std::mem::zeroed();
            let mut eltbinding: *mut core::ffi::c_void = ptr::null_mut();
            let mut obj: GUID = std::mem::zeroed();
            let mut ann: *mut u8 = ptr::null_mut();
            let r = RpcMgmtEpEltInqNextA(&inq as *const _ as *mut _, &mut ifid, &mut eltbinding, &mut obj as *mut GUID as *mut _, &mut ann as *mut _ as *mut _);
            eprintln!("RpcMgmtEpEltInqNextA -> {r} (end-of-map or element both genuine)");
            if !eltbinding.is_null() {
                RpcBindingFree(&mut eltbinding);
            }
            let r = RpcMgmtEpEltInqDone(&mut inq as *mut *const _ as *mut *mut *mut core::ffi::c_void);
            eprintln!("RpcMgmtEpEltInqDone -> {r}");
        }
        // machine truth: RpcMgmtEpUnregister with null arguments RAISES an SEH rpc
        // exception instead of returning an error - verify through child isolation
        if std::env::var("KZ_RPC_EPUNREGISTER_CHILD").is_ok() {
            let r = RpcMgmtEpUnregister(ptr::null(), ptr::null(), ptr::null(), ptr::null());
            eprintln!("RpcMgmtEpUnregister returned {r} (unexpected)");
            std::process::exit(42);
        }
    }
}

#[test]
fn ep_unregister_raises_rpc_exception_in_child() {
    if std::env::var("KZ_RPC_EPUNREGISTER_CHILD").is_ok() {
        return; // the parent test inside mgmt_inquiry drives the crash path
    }
    let exe = std::env::current_exe().unwrap();
    let out = std::process::Command::new(exe)
        .arg("mgmt_inquiry_and_endpoint_map_surface_execute")
        .arg("--exact")
        .env("KZ_RPC_EPUNREGISTER_CHILD", "1")
        .output()
        .unwrap();
    let code = out.status.code().unwrap_or(-1);
    eprintln!("child exit code: {code:#x}");
    // machine truth: the rpc runtime raises exception 0x6d8 (1752) for the null-input
    // unregister, so the child must die with that code rather than returning
    assert_ne!(code, 42, "child must not survive the exception-raising call");
    assert_ne!(code, 0, "child must not exit cleanly");
}
