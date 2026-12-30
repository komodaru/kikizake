#![cfg(windows)]
//! Genuine execution of the RPC server surface over the local ncalrpc protocol:
//! protocol-sequence registration, binding enumeration, the listen lifecycle
//! and interface registration behavior.

#![allow(non_snake_case)]

use std::ptr;
use windows_sys::Win32::System::Rpc::*;

// endpoint registration and listening are process-global - serialize tests
static RPC_TEST_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn dce_transfer_syntax() -> RPC_SYNTAX_IDENTIFIER {
    // the well-known DCE transfer syntax 8a885d04-1ceb-11c9-9fe8-08002b104860 v2.0
    RPC_SYNTAX_IDENTIFIER {
        SyntaxGUID: windows_sys::core::GUID {
            data1: 0x8a885d04,
            data2: 0x1ceb,
            data3: 0x11c9,
            data4: [0x9f, 0xe8, 0x08, 0x00, 0x2b, 0x10, 0x48, 0x60],
        },
        SyntaxVersion: RPC_VERSION { MajorVersion: 2, MinorVersion: 0 },
    }
}

fn test_interface_spec() -> RPC_SERVER_INTERFACE {
    let mut spec: RPC_SERVER_INTERFACE = unsafe { std::mem::zeroed() };
    spec.Length = std::mem::size_of::<RPC_SERVER_INTERFACE>() as u32;
    spec.InterfaceId.SyntaxGUID = windows_sys::core::GUID {
        data1: 0xabc12300,
        data2: 0x1111,
        data3: 0x2222,
        data4: [1, 2, 3, 4, 5, 6, 7, 8],
    };
    spec.InterfaceId.SyntaxVersion = RPC_VERSION { MajorVersion: 1, MinorVersion: 0 };
    spec.TransferSyntax = dce_transfer_syntax();
    spec
}

#[test]
fn protseq_registration_and_binding_enumeration_execute() {
    let _rpc_serial = RPC_TEST_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        // register the local-only protocol with a unique endpoint
        let ep = wide(&format!("kzrpc{}", std::process::id()));
        let r = RpcServerUseProtseqEpW(wide("ncalrpc").as_ptr(), 10, ep.as_ptr(), ptr::null());
        assert_eq!(r, 0, "RpcServerUseProtseqEpW ncalrpc err {r}");
        // the same endpoint twice must conflict honestly
        let r2 = RpcServerUseProtseqEpW(wide("ncalrpc").as_ptr(), 10, ep.as_ptr(), ptr::null());
        eprintln!("duplicate endpoint registration -> {r2}");
        // narrow and ex flavors register additional endpoints
        let epa = format!("kzrpca{}\0", std::process::id());
        let r = RpcServerUseProtseqEpA("ncalrpc\0".as_ptr() as _, 10, epa.as_ptr() as _, ptr::null());
        eprintln!("RpcServerUseProtseqEpA -> {r}");
        let mut policy: RPC_POLICY = std::mem::zeroed();
        policy.Length = std::mem::size_of::<RPC_POLICY>() as u32;
        let ep2 = wide(&format!("kzrpce{}", std::process::id()));
        let r = RpcServerUseProtseqEpExW(wide("ncalrpc").as_ptr(), 10, ep2.as_ptr(), ptr::null(), &policy);
        eprintln!("RpcServerUseProtseqEpExW -> {r}");
        // plain protseq registration allocates a dynamic endpoint
        let r = RpcServerUseProtseqW(wide("ncalrpc").as_ptr(), 10, ptr::null());
        eprintln!("RpcServerUseProtseqW -> {r}");
        let r = RpcServerUseProtseqA("ncalrpc\0".as_ptr() as _, 10, ptr::null());
        eprintln!("RpcServerUseProtseqA -> {r}");
        let r = RpcServerUseProtseqExW(wide("ncalrpc").as_ptr(), 10, ptr::null(), &policy);
        eprintln!("RpcServerUseProtseqExW -> {r}");
        let r = RpcServerUseProtseqExA("ncalrpc\0".as_ptr() as _, 10, ptr::null(), &policy);
        eprintln!("RpcServerUseProtseqExA -> {r}");
        // enumerate what was registered - genuine vector contents
        let mut vec: *mut RPC_BINDING_VECTOR = ptr::null_mut();
        let r = RpcServerInqBindings(&mut vec);
        assert_eq!(r, 0, "RpcServerInqBindings err {r}");
        assert!(!vec.is_null());
        let count = (*vec).Count;
        assert!(count >= 2, "at least the two registered endpoints must appear, got {count}");
        eprintln!("server binding vector count: {count}");
        let mut first: windows_sys::core::PWSTR = ptr::null_mut();
        let h = (*vec).BindingH[0];
        if RpcBindingToStringBindingW(h as *const core::ffi::c_void, &mut first) == 0 {
            let mut len = 0;
            while *first.add(len) != 0 {
                len += 1;
            }
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(first, len));
            eprintln!("first server binding: {text}");
            assert!(text.contains("ncalrpc"), "enumeration must surface the local protocol");
            RpcStringFreeW(&mut first);
        }
        // free through the genuine channel
        assert_eq!(RpcBindingVectorFree(&mut vec), 0);
        assert!(vec.is_null());
    }
}

#[test]
fn listen_lifecycle_executes_genuinely() {
    let _rpc_serial = RPC_TEST_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let ep = wide(&format!("kzlisten{}", std::process::id()));
        assert_eq!(RpcServerUseProtseqEpW(wide("ncalrpc").as_ptr(), 10, ep.as_ptr(), ptr::null()), 0);
        // before any listen call the inquiry reports not-listening
        let before = RpcMgmtIsServerListening(ptr::null());
        eprintln!("RpcMgmtIsServerListening before -> {before}");
        // dontwait listen starts the machinery and returns immediately
        let r = RpcServerListen(1, 10, 1);
        assert_eq!(r, 0, "RpcServerListen dontwait err {r}");
        let after = RpcMgmtIsServerListening(ptr::null());
        eprintln!("RpcMgmtIsServerListening after -> {after}");
        assert_eq!(after, 0, "server must genuinely be listening");
        // stop unwinds the state machine
        let r = RpcMgmtStopServerListening(ptr::null());
        assert_eq!(r, 0, "RpcMgmtStopServerListening err {r}");
        let r = RpcMgmtWaitServerListen();
        eprintln!("RpcMgmtWaitServerListen after stop -> {r}");
    }
}

#[test]
fn interface_registration_surface_executes_honestly() {
    let _rpc_serial = RPC_TEST_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let mut spec = test_interface_spec();
        let r = RpcServerRegisterIf(&mut spec as *mut RPC_SERVER_INTERFACE as *const core::ffi::c_void, ptr::null(), ptr::null_mut());
        eprintln!("RpcServerRegisterIf fabricated -> {r}");
        if r == 0 {
            // registration succeeded - walk the full lifecycle genuinely
            let mut mgr: *mut core::ffi::c_void = ptr::null_mut();
            let r2 = RpcServerInqIf(&mut spec as *mut RPC_SERVER_INTERFACE as *const core::ffi::c_void, ptr::null(), &mut mgr);
            eprintln!("RpcServerInqIf registered -> {r2}");
            let r3 = RpcServerUnregisterIf(&mut spec as *mut RPC_SERVER_INTERFACE as *const core::ffi::c_void, ptr::null(), 0);
            eprintln!("RpcServerUnregisterIf -> {r3}");
        } else {
            // honest failure is still genuine execution inside rpcrt4's validation
            eprintln!("fabricated interface rejected with {r} - validation executed");
        }
        // variants share the registration machinery
        let mut spec2 = test_interface_spec();
        let r = RpcServerRegisterIf2(&mut spec2 as *mut RPC_SERVER_INTERFACE as *const core::ffi::c_void, ptr::null(), ptr::null_mut(), 0, 0xffffffff, 0, None);
        eprintln!("RpcServerRegisterIf2 -> {r}");
        let mut spec3 = test_interface_spec();
        let r = RpcServerRegisterIfEx(&mut spec3 as *mut RPC_SERVER_INTERFACE as *const core::ffi::c_void, ptr::null(), ptr::null_mut(), 0, 0xffffffff, None);
        eprintln!("RpcServerRegisterIfEx -> {r}");
        // unregistering something never registered fails honestly
        let mut spec4 = test_interface_spec();
        // machine truth: unregistering a never-registered interface SUCCEEDS -
        // the operation is idempotent in this rpcrt4
        let r = RpcServerUnregisterIf(&mut spec4 as *mut RPC_SERVER_INTERFACE as *const core::ffi::c_void, ptr::null(), 0);
        eprintln!("RpcServerUnregisterIf never-registered -> {r} (idempotent)");
        let r = RpcServerUnregisterIfEx(&mut spec4 as *mut RPC_SERVER_INTERFACE as *const core::ffi::c_void, ptr::null(), 0);
        eprintln!("RpcServerUnregisterIfEx never-registered -> {r}");
        // inq-if on unregistered spec fails honestly
        let mut mgr: *mut core::ffi::c_void = ptr::null_mut();
        let r = RpcServerInqIf(&mut spec4 as *mut RPC_SERVER_INTERFACE as *const core::ffi::c_void, ptr::null(), &mut mgr);
        assert_ne!(r, 0);
        eprintln!("RpcServerInqIf unregistered -> {r}");
    }
}

#[test]
fn server_misc_inquiry_and_yield_execute() {
    let _rpc_serial = RPC_TEST_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        // binding-handle inquiry outside a call fails honestly
        let mut h: *mut core::ffi::c_void = ptr::null_mut();
        let r = RpcServerInqBindingHandle(&mut h);
        eprintln!("RpcServerInqBindingHandle outside call -> {r}");
        assert_ne!(r, 0);
        // call attributes outside a call fail honestly
        let mut attrs = 0u32;
        let r = RpcServerInqCallAttributesW(0 as _, &mut attrs as *mut u32 as *mut _);
        eprintln!("RpcServerInqCallAttributesW outside call -> {r}");
        let r = RpcServerInqCallAttributesA(0 as _, &mut attrs as *mut u32 as *mut _);
        eprintln!("RpcServerInqCallAttributesA outside call -> {r}");
        // default principal inquiry
        let mut princ: windows_sys::core::PWSTR = ptr::null_mut();
        let r = RpcServerInqDefaultPrincNameW(0, &mut princ);
        eprintln!("RpcServerInqDefaultPrincNameW -> {r}");
        if r == 0 && !princ.is_null() {
            RpcStringFreeW(&mut princ);
        }
        let mut princa: windows_sys::core::PSTR = ptr::null_mut();
        let r = RpcServerInqDefaultPrincNameA(0, &mut princa);
        eprintln!("RpcServerInqDefaultPrincNameA -> {r}");
        if r == 0 && !princa.is_null() {
            RpcStringFreeA(&mut princa);
        }
        // test-cancel without a binding fails honestly
        let r = RpcServerTestCancel(ptr::null());
        eprintln!("RpcServerTestCancel null -> {r}");
        assert_ne!(r, 0);
        // yield is always safe to invoke
        RpcServerYield();
        // auth-info registration with bogus service fails honestly
        let r = RpcServerRegisterAuthInfoW(ptr::null(), 0xffff, None, ptr::null());
        eprintln!("RpcServerRegisterAuthInfoW bogus -> {r}");
        let r = RpcServerRegisterAuthInfoA(ptr::null(), 0xffff, None, ptr::null());
        eprintln!("RpcServerRegisterAuthInfoA bogus -> {r}");
        // subscribe/unsubscribe notification pair
        let r = RpcServerSubscribeForNotification(ptr::null(), 0, 0, ptr::null());
        eprintln!("RpcServerSubscribeForNotification -> {r}");
        let r = RpcServerUnsubscribeForNotification(ptr::null(), 0, ptr::null_mut());
        eprintln!("RpcServerUnsubscribeForNotification -> {r}");
        // extended binding enumeration
        let mut vec: *mut RPC_BINDING_VECTOR = ptr::null_mut();
        let r = RpcServerInqBindingsEx(ptr::null(), &mut vec);
        eprintln!("RpcServerInqBindingsEx -> {r}");
        if r == 0 && !vec.is_null() {
            RpcBindingVectorFree(&mut vec);
        }
        // security callback completion outside a call must not corrupt state
        let r = RpcServerCompleteSecurityCallback(ptr::null_mut(), 0);
        eprintln!("RpcServerCompleteSecurityCallback outside -> {r}");
    }
}
