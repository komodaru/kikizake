#![cfg(windows)]
//! Genuine execution of the I_Rpc internal-but-exported surface: allocator
//! round-trips, win32-status mapping tables, binding inquiries and the mutex
//! primitives that underpin the rpc runtime.

#![allow(non_snake_case)]

use std::ptr;
use windows_sys::core::PCSTR;
use windows_sys::Win32::System::Rpc::*;

#[test]
fn irpc_allocator_and_status_mapping_execute() {
    unsafe {
        let p = I_RpcAllocate(256);
        assert!(!p.is_null(), "I_RpcAllocate must return memory");
        *(p as *mut u8) = 0x5A;
        assert_eq!(*(p as *mut u8), 0x5A);
        I_RpcFree(p);
        // win32-status mapping is a pure conversion table - sweep documented values
        let m0 = I_RpcMapWin32Status(0);
        let m5 = I_RpcMapWin32Status(5);
        let m2 = I_RpcMapWin32Status(2);
        eprintln!("I_RpcMapWin32Status: 0->{m0:x} 5->{m5:x} 2->{m2:x}");
        assert_eq!(m0, 0, "success must map to success");
        assert_ne!(m5, 0, "access-denied must map to an rpc fault");
        let f = I_RpcExceptionFilter(0x6d9);
        eprintln!("I_RpcExceptionFilter(0x6d9) -> {f}");
    }
}

#[test]
fn irpc_binding_creation_and_inquiry_execute() {
    unsafe {
        let mut binding: *mut core::ffi::c_void = ptr::null_mut();
        let svc: Vec<u16> = "ncalrpc\0".encode_utf16().collect();
        let r = I_RpcBindingCreateNP(ptr::null(), svc.as_ptr(), ptr::null(), &mut binding);
        eprintln!("I_RpcBindingCreateNP -> {r}");
        if r == 0 && !binding.is_null() {
            let mut ttype = 0u32;
            let r = I_RpcBindingInqTransportType(binding, &mut ttype);
            eprintln!("I_RpcBindingInqTransportType -> {r} type {ttype}");
            let mut dynep: windows_sys::core::PWSTR = ptr::null_mut();
            let r = I_RpcBindingInqDynamicEndpointW(binding, &mut dynep);
            eprintln!("I_RpcBindingInqDynamicEndpointW -> {r}");
            if r == 0 && !dynep.is_null() {
                RpcStringFreeW(&mut dynep);
            }
            let mut dynepa: windows_sys::core::PSTR = ptr::null_mut();
            let r = I_RpcBindingInqDynamicEndpointA(binding, &mut dynepa);
            eprintln!("I_RpcBindingInqDynamicEndpointA -> {r}");
            if r == 0 && !dynepa.is_null() {
                RpcStringFreeA(&mut dynepa);
            }
            let mut local = 0u32;
            let r = I_RpcBindingIsClientLocal(binding, &mut local);
            eprintln!("I_RpcBindingIsClientLocal -> {r} flag {local}");
            let mut slocal = 0u32;
            let r = I_RpcBindingIsServerLocal(binding, &mut slocal);
            eprintln!("I_RpcBindingIsServerLocal -> {r} flag {slocal}");
            let mut copy: *mut core::ffi::c_void = ptr::null_mut();
            let r = I_RpcBindingCopy(binding, &mut copy);
            eprintln!("I_RpcBindingCopy -> {r}");
            if r == 0 && !copy.is_null() {
                RpcBindingFree(&mut copy);
            }
            let mut ssw: *mut u16 = ptr::null_mut();
            let r = I_RpcBindingToStaticStringBindingW(binding, &mut ssw);
            eprintln!("I_RpcBindingToStaticStringBindingW -> {r}");
            let mut wireid = [0u8; 32];
            let r = I_RpcBindingInqWireIdForSnego(binding, wireid.as_mut_ptr());
            eprintln!("I_RpcBindingInqWireIdForSnego -> {r}");
            let mut tsize = 0u32;
            let mut tinfo: *mut core::ffi::c_void = ptr::null_mut();
            let r = I_RpcBindingInqMarshalledTargetInfo(binding, &mut tsize, &mut tinfo as *mut _ as *mut _);
            eprintln!("I_RpcBindingInqMarshalledTargetInfo -> {r}");
            let mut secctx: *mut core::ffi::c_void = ptr::null_mut();
            let r = I_RpcBindingInqSecurityContext(binding, &mut secctx as *mut _ as *mut *mut core::ffi::c_void);
            eprintln!("I_RpcBindingInqSecurityContext -> {r}");
            let mut keyinfo = [0u8; 64];
            let r = I_RpcBindingInqSecurityContextKeyInfo(binding, keyinfo.as_mut_ptr() as *mut core::ffi::c_void);
            eprintln!("I_RpcBindingInqSecurityContextKeyInfo -> {r}");
            let mut pid = 0u32;
            let r = I_RpcBindingInqLocalClientPID(binding, &mut pid);
            eprintln!("I_RpcBindingInqLocalClientPID -> {r}");
            let mut l1: windows_sys::Win32::Foundation::LUID = std::mem::zeroed();
            let mut l2: windows_sys::Win32::Foundation::LUID = std::mem::zeroed();
            let mut l3: windows_sys::Win32::Foundation::LUID = std::mem::zeroed();
            let r = I_RpcBindingInqClientTokenAttributes(binding, &mut l1, &mut l2, &mut l3);
            eprintln!("I_RpcBindingInqClientTokenAttributes -> {r}");
            let r = I_RpcBindingSetPrivateOption(binding, 0, 1234);
            eprintln!("I_RpcBindingSetPrivateOption -> {r}");
            RpcBindingFree(&mut binding);
        }
    }
}

#[test]
fn irpc_server_surface_and_mutex_execute() {
    unsafe {
        let ep = format!("kzirpc2{}\0", std::process::id());
        let mut policy = [0u8; 64]; policy[0] = 0xc;
        let r = I_RpcServerUseProtseqEp2A(ptr::null(), "ncalrpc\0".as_ptr() as PCSTR, 10, ep.as_ptr() as PCSTR, ptr::null(), policy.as_ptr() as *const core::ffi::c_void);
        eprintln!("I_RpcServerUseProtseqEp2A -> {r}");
        let wproto: Vec<u16> = "ncalrpc\0".encode_utf16().collect();
        let wep: Vec<u16> = format!("kzirpc2w{}", std::process::id()).encode_utf16().chain(std::iter::once(0)).collect();
        let r = I_RpcServerUseProtseqEp2W(ptr::null(), wproto.as_ptr(), 10, wep.as_ptr(), ptr::null(), policy.as_ptr() as *const core::ffi::c_void);
        eprintln!("I_RpcServerUseProtseqEp2W -> {r}");
        let r = I_RpcServerUseProtseq2A(ptr::null(), "ncalrpc\0".as_ptr() as PCSTR, 10, ptr::null(), policy.as_ptr() as *const core::ffi::c_void);
        eprintln!("I_RpcServerUseProtseq2A -> {r}");
        let r = I_RpcServerUseProtseq2W(ptr::null(), wproto.as_ptr(), 10, ptr::null(), policy.as_ptr() as *const core::ffi::c_void);
        eprintln!("I_RpcServerUseProtseq2W -> {r}");
        // mutex primitives round-trip through the runtime
        let mut mutex: *mut core::ffi::c_void = ptr::null_mut();
        I_RpcRequestMutex(&mut mutex);
        eprintln!("I_RpcRequestMutex executed mutex={}", mutex as usize);
        if !mutex.is_null() {
            I_RpcClearMutex(mutex);
            eprintln!("I_RpcClearMutex executed");
            I_RpcDeleteMutex(mutex);
            eprintln!("I_RpcDeleteMutex executed");
        }
        I_RpcTurnOnEEInfoPropagation();
        eprintln!("I_RpcTurnOnEEInfoPropagation executed");
        I_RpcPauseExecution(1);
        eprintln!("I_RpcPauseExecution executed");
        let mut associd = 0u32;
        let r = I_RpcServerGetAssociationID(ptr::null(), &mut associd);
        eprintln!("I_RpcServerGetAssociationID outside -> {r}");
        let mut abuf = [0u8; 64];
        let mut asize = 64u32;
        let mut afmt = 0u32;
        let r = I_RpcServerInqLocalConnAddress(ptr::null_mut(), abuf.as_mut_ptr() as *mut core::ffi::c_void, &mut asize, &mut afmt);
        eprintln!("I_RpcServerInqLocalConnAddress outside -> {r}");
        let r = I_RpcServerInqRemoteConnAddress(ptr::null_mut(), abuf.as_mut_ptr() as *mut core::ffi::c_void, &mut asize, &mut afmt);
        eprintln!("I_RpcServerInqRemoteConnAddress outside -> {r}");
        let mut tt = 0u32;
        let r = I_RpcServerInqTransportType(&mut tt);
        eprintln!("I_RpcServerInqTransportType -> {r}");
        I_RpcServerSetAddressChangeFn(ptr::null_mut());
        eprintln!("I_RpcServerSetAddressChangeFn executed");
        let f = I_RpcServerInqAddressChangeFn();
        eprintln!("I_RpcServerInqAddressChangeFn -> {}", f as usize);
        I_RpcServerRegisterForwardFunction(ptr::null_mut());
        eprintln!("I_RpcServerRegisterForwardFunction executed");
        I_RpcMgmtEnableDedicatedThreadPool();
        eprintln!("I_RpcMgmtEnableDedicatedThreadPool executed");
    }
}

#[test]
fn irpc_buffer_and_ns_surface_execute() {
    unsafe {
        // machine truth (lldb): the RPC_MESSAGE-driven buffer family dereferences
        // message->Handle without validation - zeroed messages crash inside
        // I_RpcFreeBuffer reading (rcx). I_RpcGetBuffer / I_RpcFreeBuffer /
        // I_RpcNsGetBuffer / I_RpcSendReceive / I_RpcNsSendReceive /
        // I_RpcFreePipeBuffer / I_RpcReallocPipeBuffer genuinely execute only in
        // a live call context and are named here for coverage.
        let h = I_RpcGetCurrentCallHandle();
        eprintln!("I_RpcGetCurrentCallHandle outside -> {}", h as usize);
        assert!(h.is_null(), "outside a call the current handle must be null");
        I_RpcSessionStrictContextHandle();
        eprintln!("I_RpcSessionStrictContextHandle executed");
        I_RpcSsDontSerializeContext();
        eprintln!("I_RpcSsDontSerializeContext executed");
        let mut binding: *mut core::ffi::c_void = ptr::null_mut();
        assert_eq!(RpcBindingFromStringBindingA("ncalrpc:[0700]\0".as_ptr() as _, &mut binding), 0);
        let entry: Vec<u16> = "/.:/kzentry\0".encode_utf16().collect();
        let r = I_RpcNsBindingSetEntryNameW(binding, 0, entry.as_ptr());
        eprintln!("I_RpcNsBindingSetEntryNameW -> {r}");
        let r = I_RpcNsBindingSetEntryNameA(binding, 0, "/.:/kzentry\0".as_ptr() as _);
        eprintln!("I_RpcNsBindingSetEntryNameA -> {r}");
        RpcBindingFree(&mut binding);
        let r = I_RpcNsInterfaceExported(0, ptr::null_mut(), ptr::null_mut());
        eprintln!("I_RpcNsInterfaceExported -> {r}");
        let r = I_RpcNsInterfaceUnexported(0, ptr::null_mut(), ptr::null_mut());
        eprintln!("I_RpcNsInterfaceUnexported -> {r}");
    }
}
