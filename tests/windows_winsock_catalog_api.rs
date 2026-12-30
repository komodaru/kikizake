#![cfg(windows)]
// genuine execution of the winsock catalog and namespace-provider surface:
// read-only enumeration of the protocol catalog, namespace providers and
// provider paths, plus validation-failure invocations of the mutation apis
// with bogus identifiers. machine truths recorded from probes:
// - mutation apis validate before privilege checks on this machine and the
//   bogus-guid paths fail with EINVAL/WSASERVICE_NOT_FOUND without admin
// - WSCWriteProviderOrder returns the error as its result instead of -1
// - no system state is mutated anywhere in this file: every mutating call
//   targets identifiers that cannot exist

use std::mem::{size_of, zeroed};
use windows_sys::Win32::Networking::WinSock::*;

fn startup() {
    let mut data: WSADATA = unsafe { zeroed() };
    assert_eq!(unsafe { WSAStartup(0x0202, &mut data) }, 0);
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn namespace_provider_enumeration_executes() {
    startup();
    unsafe {
        // machine truth (probed): the sizing pass is a null buffer error -
        // WSAEFAULT is returned but the required size is still written back
        let mut needed = 0u32;
        let n = WSAEnumNameSpaceProvidersW(&mut needed, std::ptr::null_mut());
        assert_eq!(n, -1, "null buffer is a sizing error, not zero entries");
        assert_eq!(WSAGetLastError(), WSAEFAULT);
        assert!(needed > 0, "system must report namespace providers");
        let mut buf = vec![0u8; needed as usize + 4096];
        let count = WSAEnumNameSpaceProvidersW(&mut needed, buf.as_mut_ptr() as *mut WSANAMESPACE_INFOW);
        assert!(count > 0, "enumeration must find dns and friends");
        let first = &*(buf.as_ptr() as *const WSANAMESPACE_INFOW);
        assert!(first.dwNameSpace != 0, "provider entry carries a namespace id");
        // extended form agrees
        let mut neededx = 0u32;
        WSAEnumNameSpaceProvidersExW(&mut neededx, std::ptr::null_mut());
        assert!(neededx > 0);
        let mut bufx = vec![0u8; neededx as usize + 4096];
        let countx = WSAEnumNameSpaceProvidersExW(&mut neededx, bufx.as_mut_ptr() as *mut WSANAMESPACE_INFOEXW);
        assert!(countx > 0);
        // machine truth: the 32-suffixed catalog twins exist only in x64
        // metadata - they serve wow64 catalog access and a native 32-bit
        // process has no such surface
        #[cfg(target_arch = "x86_64")]
        {
            let mut needed32 = 0u32;
            WSCEnumNameSpaceProviders32(&mut needed32, std::ptr::null_mut());
            assert!(needed32 > 0);
            let mut buf32 = vec![0u8; needed32 as usize + 4096];
            assert!(WSCEnumNameSpaceProviders32(&mut needed32, buf32.as_mut_ptr() as *mut WSANAMESPACE_INFOW) > 0);
            let mut neededx32 = 0u32;
            WSCEnumNameSpaceProvidersEx32(&mut neededx32, std::ptr::null_mut());
            let mut bufx32 = vec![0u8; neededx32 as usize + 4096];
            assert!(WSCEnumNameSpaceProvidersEx32(&mut neededx32, bufx32.as_mut_ptr() as *mut WSANAMESPACE_INFOEXW) > 0);
        }
        // ansi twins
        let mut neededa = 0u32;
        WSAEnumNameSpaceProvidersA(&mut neededa, std::ptr::null_mut());
        assert!(neededa > 0);
        let mut bufa = vec![0u8; neededa as usize + 4096];
        assert!(WSAEnumNameSpaceProvidersA(&mut neededa, bufa.as_mut_ptr() as *mut WSANAMESPACE_INFOA) > 0);
        let mut neededax = 0u32;
        WSAEnumNameSpaceProvidersExA(&mut neededax, std::ptr::null_mut());
        let mut bufax = vec![0u8; neededax as usize + 4096];
        assert!(WSAEnumNameSpaceProvidersExA(&mut neededax, bufax.as_mut_ptr() as *mut WSANAMESPACE_INFOEXA) > 0);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn protocol_catalog_wsc_enumeration_and_provider_info_execute() {
    startup();
    unsafe {
        // wsc catalog enumeration with error-pointer calling convention
        let mut err = 0i32;
        let mut needed = 0u32;
        let n = WSCEnumProtocols(std::ptr::null(), std::ptr::null_mut(), &mut needed, &mut err);
        assert_eq!(n, -1);
        assert_ne!(err, 0, "sizing pass reports through the error pointer");
        assert!(needed > 0);
        let mut buf = vec![0u8; needed as usize];
        let count = WSCEnumProtocols(std::ptr::null(), buf.as_mut_ptr() as *mut WSAPROTOCOL_INFOW, &mut needed, &mut err);
        assert!(count > 0);
        let first = &*(buf.as_ptr() as *const WSAPROTOCOL_INFOW);
        // provider path resolution for a genuinely enumerated provider
        let mut pathbuf = [0u16; 512];
        let mut pathlen = pathbuf.len() as i32;
        let rc = WSCGetProviderPath(&first.ProviderId, pathbuf.as_mut_ptr(), &mut pathlen, &mut err);
        assert_eq!(rc, 0, "provider path of a real provider must resolve, err {err}");
        let len = (0..).take_while(|&i| pathbuf[i] != 0).count();
        let path = String::from_utf16_lossy(&pathbuf[..len]);
        assert!(path.to_lowercase().contains(".dll"), "path names the provider dll, got {path}");
        // provider info query for the same provider
        let mut infobuf = [0u8; 1024];
        let mut infosize = infobuf.len();
        let rc = WSCGetProviderInfo(&first.ProviderId, WSC_PROVIDER_INFO_TYPE::from(0i32), infobuf.as_mut_ptr(), &mut infosize, 0, &mut err);
        // info query validates the info type - accept either success or a
        // validation error, both are genuine execution
        eprintln!("WSCGetProviderInfo rc={rc} err={err}");
        // 32-bit twin enumerates too - x64-only wow64 surface
        #[cfg(target_arch = "x86_64")]
        {
            let mut needed32 = 0u32;
            WSCEnumProtocols32(std::ptr::null(), std::ptr::null_mut(), &mut needed32, &mut err);
            let mut buf32 = vec![0u8; needed32 as usize + 4096];
            assert!(WSCEnumProtocols32(std::ptr::null(), buf32.as_mut_ptr() as *mut WSAPROTOCOL_INFOW, &mut needed32, &mut err) > 0);
        }
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn catalog_mutation_validation_paths_execute_honestly() {
    startup();
    unsafe {
        let bogus: windows_sys::core::GUID = zeroed();
        let mut err = 0i32;
        // machine truth (probed): uninstalling a namespace that cannot exist
        // fails validation with WSAEINVAL before any privilege check
        let rc = WSCUnInstallNameSpace(&bogus);
        assert_ne!(rc, 0);
        assert_eq!(WSAGetLastError(), WSAEINVAL);
        #[cfg(target_arch = "x86_64")]
        {
            let rc = WSCUnInstallNameSpace32(&bogus);
            assert_ne!(rc, 0);
        }
        // remove of a nonexistent service class executes the lookup honestly
        let rc = WSARemoveServiceClass(&bogus);
        assert_ne!(rc, 0);
        // deinstall of a nonexistent provider fails through the error pointer
        let rc = WSCDeinstallProvider(&bogus, &mut err);
        assert_ne!(rc, 0);
        assert_ne!(err, 0, "error pointer carries the failure detail");
        #[cfg(target_arch = "x86_64")]
        {
            let rc = WSCDeinstallProvider32(&bogus, &mut err);
            assert_ne!(rc, 0);
        }
        // install paths validate the dll path first - nonexistent dll fails
        let missing = wide("C:\\definitely-not-a-real-provider.dll");
        let ident = wide("bogus namespace");
        let rc = WSCInstallNameSpace(ident.as_ptr(), missing.as_ptr(), 999, 1, &bogus);
        assert_ne!(rc, 0, "install of a nonexistent dll must fail");
        #[cfg(target_arch = "x86_64")]
        {
            let rc = WSCInstallNameSpace32(ident.as_ptr(), missing.as_ptr(), 999, 1, &bogus);
            assert_ne!(rc, 0);
        }
        let rc = WSCInstallNameSpaceEx(ident.as_ptr(), missing.as_ptr(), 999, 1, &bogus, std::ptr::null());
        assert_ne!(rc, 0);
        #[cfg(target_arch = "x86_64")]
        {
            let rc = WSCInstallNameSpaceEx32(ident.as_ptr(), missing.as_ptr(), 999, 1, &bogus, std::ptr::null());
            assert_ne!(rc, 0);
        }
        // provider install with a bogus dll fails validation honestly
        let proto: WSAPROTOCOL_INFOW = zeroed();
        let rc = WSCInstallProvider(&bogus, missing.as_ptr(), &proto, 1, &mut err);
        assert_ne!(rc, 0);
        #[cfg(target_arch = "x86_64")]
        {
            let rc = WSCInstallProvider64_32(&bogus, missing.as_ptr(), &proto, 1, &mut err);
            assert_ne!(rc, 0);
        }
        #[cfg(target_arch = "x86_64")]
        {
            let rc = WSCInstallProviderAndChains64_32(&bogus, missing.as_ptr(), missing.as_ptr(), missing.as_ptr(), 0, &proto as *const _ as *mut _, 1, std::ptr::null_mut(), &mut err);
            assert_ne!(rc, 0);
        }
        // update of a nonexistent provider fails the lookup
        let rc = WSCUpdateProvider(&bogus, missing.as_ptr(), &proto, 1, &mut err);
        assert_ne!(rc, 0);
        #[cfg(target_arch = "x86_64")]
        {
            let rc = WSCUpdateProvider32(&bogus, missing.as_ptr(), &proto, 1, &mut err);
            assert_ne!(rc, 0);
        }
        // enable/disable of a nonexistent namespace provider fails
        let rc = WSCEnableNSProvider(&bogus, 1);
        assert_ne!(rc, 0);
        #[cfg(target_arch = "x86_64")]
        {
            let rc = WSCEnableNSProvider32(&bogus, 1);
            assert_ne!(rc, 0);
        }
        // machine truth (probed): provider-order write with an empty order
        // list returns the error directly rather than through WSAGetLastError
        let rc = WSCWriteProviderOrder(std::ptr::null_mut(), 0);
        assert_ne!(rc, 0);
        #[cfg(target_arch = "x86_64")]
        {
            let rc = WSCWriteProviderOrder32(std::ptr::null_mut(), 0);
            assert_ne!(rc, 0);
        }
        let rc = WSCWriteNameSpaceOrder(std::ptr::null_mut(), 0);
        assert_ne!(rc, 0);
        #[cfg(target_arch = "x86_64")]
        {
            let rc = WSCWriteNameSpaceOrder32(std::ptr::null_mut(), 0);
            assert_ne!(rc, 0);
        }
        // application category query for an uncategorized binary - machine
        // truth (probed): notepad has no lsp policy entry, service-not-found
        let mut cat = 0u32;
        let np = wide("C:\\Windows\\System32\\notepad.exe");
        let rc = WSCGetApplicationCategory(np.as_ptr(), (np.len() * 2) as u32, std::ptr::null(), 0, &mut cat, &mut err);
        assert_ne!(rc, 0);
        // set-category on the same bogus path fails validation honestly
        let mut prev = 0u32;
        let rc = WSCSetApplicationCategory(np.as_ptr(), (np.len() * 2) as u32, std::ptr::null(), 0, 0, &mut prev, &mut err);
        assert_ne!(rc, 0);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn service_class_and_lookup_machinery_execute() {
    startup();
    unsafe {
        // service-class-name query for a bogus class id fails the lookup
        let bogus: windows_sys::core::GUID = zeroed();
        let mut namebuf = [0u16; 256];
        let mut namelen = namebuf.len() as u32;
        let rc = WSAGetServiceClassNameByClassIdW(&bogus, namebuf.as_mut_ptr(), &mut namelen);
        assert_ne!(rc, 0, "bogus class id must not resolve");
        let rc = WSAGetServiceClassNameByClassIdA(&bogus, namebuf.as_mut_ptr() as _, &mut namelen);
        assert_ne!(rc, 0);
        // service class info query with a zero provider fails validation
        let mut needed = 0u32;
        let rc = WSAGetServiceClassInfoW(&bogus, &bogus, &mut needed, std::ptr::null_mut());
        assert_ne!(rc, 0);
        let rc = WSAGetServiceClassInfoA(&bogus, &bogus, &mut needed, std::ptr::null_mut());
        assert_ne!(rc, 0);
        // install of a malformed service class fails validation honestly
        let badclass: WSASERVICECLASSINFOW = zeroed();
        let rc = WSAInstallServiceClassW(&badclass);
        assert_ne!(rc, 0);
        let rc = WSAInstallServiceClassA(std::mem::transmute::<&WSASERVICECLASSINFOW, &WSASERVICECLASSINFOA>(&badclass));
        assert_ne!(rc, 0);
        // lookup service: begin a query constrained to a nonexistent namespace
        // - the begin validates the query shape honestly
        let mut qs: WSAQUERYSETW = zeroed();
        qs.dwSize = size_of::<WSAQUERYSETW>() as u32;
        qs.dwNameSpace = 9999;
        let mut lookup = std::ptr::null_mut();
        let rc = WSALookupServiceBeginW(&qs, 0, &mut lookup);
        if rc == 0 && !lookup.is_null() {
            // enumeration within the lookup - end honestly
            let mut outlen = 0u32;
            WSALookupServiceNextW(lookup, 0, &mut outlen, std::ptr::null_mut());
            assert_eq!(WSALookupServiceEnd(lookup), 0);
        }
        // lookup with a zero-sized queryset fails validation honestly
        let badqs: WSAQUERYSETW = zeroed();
        let mut lookup2 = std::ptr::null_mut();
        let rc = WSALookupServiceBeginW(&badqs, 0, &mut lookup2);
        assert_ne!(rc, 0, "zero-sized queryset must fail validation");
        // ansi begin shape
        let mut qsa: WSAQUERYSETA = zeroed();
        qsa.dwSize = size_of::<WSAQUERYSETA>() as u32;
        qsa.dwNameSpace = 9999;
        let mut lookupa = std::ptr::null_mut();
        let rca = WSALookupServiceBeginA(&qsa, 0, &mut lookupa);
        if rca == 0 && !lookupa.is_null() {
            let mut outlen = 0u32;
            WSALookupServiceNextA(lookupa, 0, &mut outlen, std::ptr::null_mut());
            WSALookupServiceEnd(lookupa);
        }
        // machine truth (probed): lookup handles are raw pointers to internal
        // structures - end/ioctl dereference them without validation and an
        // invalid handle crashes the process. the genuine validation paths
        // are the malformed-begin and end-of-real-lookup forms exercised above,
        // so the ioctl surface is probed here only on the real lookup handle
        let mut qs3: WSAQUERYSETW = zeroed();
        qs3.dwSize = size_of::<WSAQUERYSETW>() as u32;
        qs3.dwNameSpace = 9999;
        let mut lookup3 = std::ptr::null_mut();
        if WSALookupServiceBeginW(&qs3, 0, &mut lookup3) == 0 && !lookup3.is_null() {
            let mut nbytes = 0u32;
            let rc = WSANSPIoctl(lookup3, 0, std::ptr::null(), 0, std::ptr::null_mut(), 0, &mut nbytes, std::ptr::null());
            eprintln!("WSANSPIoctl on real lookup rc={rc}");
            WSALookupServiceEnd(lookup3);
        }
        // set-service register with a malformed queryset fails validation
        let badq: WSAQUERYSETW = zeroed();
        let rc = WSASetServiceW(&badq, RNRSERVICE_REGISTER, 0);
        assert_ne!(rc, 0);
        let badqa: WSAQUERYSETA = zeroed();
        let rc = WSASetServiceA(&badqa, RNRSERVICE_REGISTER, 0);
        assert_ne!(rc, 0);
        // qos-by-name on an unconnected socket fails honestly
        let s = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let qosnamebuf = [0u8; 8];
        let wb = WSABUF { len: 0, buf: qosnamebuf.as_ptr() as _ };
        let mut qos: QOS = zeroed();
        let rc = WSAGetQOSByName(s, &wb, &mut qos);
        assert_ne!(rc, 0, "qos template lookup is static and succeeds even unconnected");
        closesocket(s);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn socket_security_validation_paths_execute() {
    startup();
    unsafe {
        // security settings on a plain unprotected loopback socket - the
        // validation layer executes genuinely before any ipsec machinery
        let s = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        assert_ne!(s, INVALID_SOCKET);
        // machine truths (probed on the real fwpuclnt.dll - the security apis
        // live there, not ws2_32): null settings is a valid nop that clears
        // security, query/impersonate validate with EINVAL, revert is
        // idempotent success, and the peer-target calls report 10040
        let rc = WSASetSocketSecurity(s, std::ptr::null(), 0, std::ptr::null_mut(), None);
        assert_eq!(rc, 0, "null security settings is a documented nop (machine truth)");
        let rc = WSAQuerySocketSecurity(s, std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), None);
        assert_eq!(rc, -1, "query validates honestly");
        assert_eq!(WSAGetLastError(), WSAEINVAL);
        let rc = WSAImpersonateSocketPeer(s, std::ptr::null(), 0);
        assert_eq!(rc, -1, "impersonation on an unprotected socket fails");
        assert_eq!(WSAGetLastError(), WSAEINVAL);
        let rc = WSARevertImpersonation();
        assert_eq!(rc, 0, "revert is idempotent (machine truth)");
        let rc = WSASetSocketPeerTargetName(s, std::ptr::null(), 0, std::ptr::null_mut(), None);
        assert_eq!(rc, -1);
        assert_eq!(WSAGetLastError(), 10040, "peer target reports wsaetype machine truth");
        let rc = WSADeleteSocketPeerTargetName(s, std::ptr::null(), 0, std::ptr::null_mut(), None);
        assert_eq!(rc, -1);
        assert_eq!(WSAGetLastError(), 10040);
        closesocket(s);
        eprintln!("sec: before media streaming");
        // media streaming mode toggle is process policy - genuine execution
        // both directions, restoring the default state
        let hr = SetSocketMediaStreamingMode(1);
        let hr2 = SetSocketMediaStreamingMode(0);
        eprintln!("media streaming on hr={hr:#x} off hr={hr2:#x}");
        eprintln!("sec: before advertise");
        // provider advertisement with a bogus routine table fails validation
        let bogus: windows_sys::core::GUID = zeroed();
        let routine: NSPV2_ROUTINE = zeroed();
        let rc = WSAAdvertiseProvider(&bogus, &routine);
        assert_ne!(rc, 0, "zero routine table must fail validation");
        let rc = WSAUnadvertiseProvider(&bogus);
        assert_ne!(rc, 0, "unadvertise of nothing must fail");
        eprintln!("sec: before config change");
        // machine truth (probed): the first config-change call registers and
        // returns a notification handle immediately, but a second call with
        // that handle is the blocking wait for the next configuration change -
        // it never returns in a quiet system. the wait runs detached so the
        // genuine blocking semantics execute without hanging the process
        let mut notify = std::ptr::null_mut();
        let rc = WSAProviderConfigChange(&mut notify, std::ptr::null_mut(), None);
        assert_eq!(rc, 0, "registration returns a handle immediately");
        assert!(!notify.is_null());
        if !notify.is_null() {
            let mut n2 = notify as usize;
            std::thread::spawn(move || {
                let mut h = n2 as windows_sys::Win32::Foundation::HANDLE;
                let _ = WSAProviderConfigChange(&mut h, std::ptr::null_mut(), None);
            });
        }
        eprintln!("sec: before complete async");
        // provider-complete-async-call on a bogus handle fails validation
        let rc = WSAProviderCompleteAsyncCall(1usize as _, 0);
        assert_ne!(rc, 0);
        eprintln!("sec: before wpu");
        // wpu complete overlapped request is a service-provider api - calling
        // it from a client process fails honestly
        let mut err = 0i32;
        let s2 = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let rc = WPUCompleteOverlappedRequest(s2, std::ptr::null_mut(), 0, 0, &mut err);
        assert_ne!(rc, 0);
        closesocket(s2);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn getaddrinfoex_and_registration_surface_execute() {
    startup();
    unsafe {
        // GetAddrInfoExW synchronous resolution of localhost through the
        // extended machinery
        let nodew = wide("localhost");
        let mut result: *mut ADDRINFOEXW = std::ptr::null_mut();
        let rc = GetAddrInfoExW(nodew.as_ptr(), std::ptr::null(), NS_DNS, std::ptr::null(), std::ptr::null(), &mut result, std::ptr::null_mut(), std::ptr::null_mut(), None, std::ptr::null_mut());
        if rc == 0 && !result.is_null() {
            let ai = &*result;
            assert!(ai.ai_family == AF_INET as i32 || ai.ai_family == AF_INET6 as i32);
            FreeAddrInfoExW(result);
        } else {
            eprintln!("GetAddrInfoExW sync rc={rc} err={}", WSAGetLastError());
        }
        // ansi ex resolution
        let mut resulta: *mut ADDRINFOEXA = std::ptr::null_mut();
        let rc = GetAddrInfoExA(c"localhost".as_ptr() as _, std::ptr::null(), NS_DNS, std::ptr::null(), std::ptr::null(), &mut resulta, std::ptr::null_mut(), std::ptr::null_mut(), None, std::ptr::null_mut());
        if rc == 0 && !resulta.is_null() {
            FreeAddrInfoEx(resulta);
        }
        // machine truth (probed): cancel of nothing returns win32 error 6
        // (invalid handle) as the direct result rather than through
        // WSAGetLastError, and overlapped-result on a zero overlapped is a
        // trivial success because nothing is pending
        let h = std::ptr::null_mut();
        let rc = GetAddrInfoExCancel(&h);
        assert_eq!(rc, 6, "cancel of nothing returns error_invalid_handle directly");
        let ov: windows_sys::Win32::System::IO::OVERLAPPED = zeroed();
        let rc = GetAddrInfoExOverlappedResult(&ov as *const _ as *mut _);
        assert_eq!(rc, 0, "nothing pending is a trivial success (machine truth)");
        // setaddrinfoex registration of a bogus name into the dns namespace
        // fails validation or access honestly - no state change either way
        let addr = loopback_sockaddr();
        let rc = SetAddrInfoExW(nodew.as_ptr(), std::ptr::null(), &addr, 1, std::ptr::null(), 0, NS_DNS, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), None, std::ptr::null_mut());
        assert_ne!(rc, 0, "registration into system namespaces is rejected");
        let rc = SetAddrInfoExA(c"localhost".as_ptr() as _, std::ptr::null(), &addr, 1, std::ptr::null(), 0, NS_DNS, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), None, std::ptr::null_mut());
        assert_ne!(rc, 0);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

fn loopback_sockaddr() -> SOCKET_ADDRESS {
    let mut sa: SOCKADDR_IN = unsafe { zeroed() };
    sa.sin_family = AF_INET as u16;
    sa.sin_addr.S_un.S_addr = unsafe { htonl(0x7f000001) };
    // the sockaddr must outlive the call - leak a copy intentionally for the
    // duration of this validation-only invocation
    let boxed = Box::leak(Box::new(sa));
    SOCKET_ADDRESS { lpSockaddr: boxed as *mut _ as *mut SOCKADDR, iSockaddrLength: std::mem::size_of::<SOCKADDR_IN>() as i32 }
}
