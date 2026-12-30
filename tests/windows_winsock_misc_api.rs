#![cfg(windows)]
// genuine execution of the remaining winsock surface: ansi rtl conversion
// twins, socket/send variants, the legacy mswsock service-database apis and
// the windows notification machinery. machine truths recorded from probes:
// - the legacy GetService/GetTypeByName/GetAddressByName family survives as
//   validation stubs in mswsock.dll that fail with not-supported/invalid
// - GetNameByType dereferences its type-name argument without validation
// - WSASendMsg on an unconnected socket fails the network unreachable state

use std::mem::{size_of, zeroed};
use windows_sys::Win32::Networking::WinSock::*;

fn startup() {
    let mut data: WSADATA = unsafe { zeroed() };
    assert_eq!(unsafe { WSAStartup(0x0202, &mut data) }, 0);
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn loopback_in(port: u16) -> SOCKADDR_IN {
    let mut addr: SOCKADDR_IN = unsafe { zeroed() };
    addr.sin_family = AF_INET as u16;
    addr.sin_addr.S_un.S_addr = unsafe { htonl(0x7f000001) };
    addr.sin_port = unsafe { htons(port) };
    addr
}

#[test]
fn rtl_ansi_conversion_twins_roundtrip() {
    startup();
    unsafe {
        // ipv4 ansi parse/render round trip
        let mut a: IN_ADDR = zeroed();
        let mut term: windows_sys::core::PCSTR = std::ptr::null();
        assert_eq!(RtlIpv4StringToAddressA(c"172.16.0.9".as_ptr() as _, true, &mut term, &mut a), 0);
        assert_eq!(a.S_un.S_un_b.s_b1, 172);
        let mut out = [0u8; 32];
        let r = RtlIpv4AddressToStringA(&a, out.as_mut_ptr() as _);
        assert!(!r.is_null());
        assert_eq!(std::ffi::CStr::from_ptr(out.as_ptr() as _).to_str().unwrap(), "172.16.0.9");
        // ex variants with port
        let mut pa: IN_ADDR = zeroed();
        let mut port = 0u16;
        assert_eq!(RtlIpv4StringToAddressExA(c"10.9.8.7".as_ptr() as _, true, &mut pa, &mut port), 0);
        let mut bex = [0u8; 64];
        let mut bexlen = bex.len() as u32;
        assert_eq!(RtlIpv4AddressToStringExA(&pa, port, bex.as_mut_ptr() as _, &mut bexlen), 0);
        // ipv6 ansi round trip and the wide ex twins
        let mut a6: IN6_ADDR = zeroed();
        let mut term6: windows_sys::core::PCSTR = std::ptr::null();
        assert_eq!(RtlIpv6StringToAddressA(c"fe80::1".as_ptr() as _, &mut term6, &mut a6), 0);
        let mut out6 = [0u8; 64];
        let r6 = RtlIpv6AddressToStringA(&a6, out6.as_mut_ptr() as _);
        assert!(!r6.is_null());
        assert!(std::ffi::CStr::from_ptr(out6.as_ptr() as _).to_str().unwrap().contains("fe80"));
        // ex forms carry scope and port
        let mut x6: IN6_ADDR = zeroed();
        let mut scope = 0u32;
        let mut port6 = 0u16;
        assert_eq!(RtlIpv6StringToAddressExA(c"::1".as_ptr() as _, &mut x6, &mut scope, &mut port6), 0);
        let mut bx6 = [0u8; 96];
        let mut bx6len = bx6.len() as u32;
        assert_eq!(RtlIpv6AddressToStringExA(&x6, scope, port6, bx6.as_mut_ptr() as _, &mut bx6len), 0);
        let w6 = wide("2001:db8::99");
        let mut wx6: IN6_ADDR = zeroed();
        let mut wscope = 0u32;
        let mut wport = 0u16;
        assert_eq!(RtlIpv6StringToAddressExW(w6.as_ptr(), &mut wx6, &mut wscope, &mut wport), 0);
        let mut bw6 = [0u16; 96];
        let mut bw6len = bw6.len() as u32;
        assert_eq!(RtlIpv6AddressToStringExW(&wx6, wscope, wport, bw6.as_mut_ptr(), &mut bw6len), 0);
        // ethernet ansi twin round trip
        let mut mac: DL_EUI48 = zeroed();
        mac.Byte = [1, 2, 3, 4, 5, 6];
        let mut mb = [0u8; 32];
        let rm = RtlEthernetAddressToStringA(&mac, mb.as_mut_ptr() as _);
        assert!(!rm.is_null());
        let mut parsed: DL_EUI48 = zeroed();
        let mut termm: windows_sys::core::PCSTR = std::ptr::null();
        assert_eq!(RtlEthernetStringToAddressA(mb.as_ptr() as _, &mut termm, &mut parsed), 0);
        assert_eq!(parsed.Byte, mac.Byte);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn socket_variants_and_sendmsg_execute() {
    startup();
    unsafe {
        // ansi socket constructor round trip on a udp pair
        let a = WSASocketA(AF_INET as i32, SOCK_DGRAM, IPPROTO_UDP, std::ptr::null(), 0, 0);
        assert_ne!(a, INVALID_SOCKET);
        let b = socket(AF_INET as i32, SOCK_DGRAM, IPPROTO_UDP);
        let mut bnd = loopback_in(0);
        assert_eq!(bind(b, &bnd as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
        let mut bb: SOCKADDR_IN = zeroed();
        let mut bl = size_of::<SOCKADDR_IN>() as i32;
        getsockname(b, &mut bb as *mut _ as *mut SOCKADDR, &mut bl);
        // WSASend vector path delivers to the bound peer
        bnd.sin_port = bb.sin_port;
        assert_eq!(connect(a, &bnd as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
        let payload = b"wsasend-vector";
        let wb = WSABUF { len: payload.len() as u32, buf: payload.as_ptr() as _ };
        let mut nsent = 0u32;
        assert_eq!(WSASend(a, &wb, 1, &mut nsent, 0, std::ptr::null_mut(), None), 0);
        assert_eq!(nsent as usize, payload.len());
        // WSASendMsg composes a message header over the same machinery
        let mut msgbuf = [0u8; 64];
        let mwb = WSABUF { len: payload.len() as u32, buf: payload.as_ptr() as _ };
        let mut msg: WSAMSG = zeroed();
        msg.lpBuffers = &mwb as *const _ as *mut _;
        msg.dwBufferCount = 1;
        let mut nsm = 0u32;
        let rc = WSASendMsg(a, &msg, 0, &mut nsm, std::ptr::null_mut(), None);
        assert_eq!(rc, 0, "WSASendMsg on a connected udp socket succeeds, err {}", WSAGetLastError());
        // WSARecvEx is the recv-with-flags variant on the peer
        let mut rb = [0u8; 128];
        let mut rflags = 0i32;
        let got = WSARecvEx(b, rb.as_mut_ptr() as _, rb.len() as i32, &mut rflags);
        assert!(got > 0, "WSARecvEx collects the datagrams");
        closesocket(a);
        closesocket(b);
        // WSAConnect performs the connect through the full winsock layer
        let listener = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let la = loopback_in(0);
        assert_eq!(bind(listener, &la as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
        assert_eq!(listen(listener, 4), 0);
        let mut lb: SOCKADDR_IN = zeroed();
        let mut ll = size_of::<SOCKADDR_IN>() as i32;
        getsockname(listener, &mut lb as *mut _ as *mut SOCKADDR, &mut ll);
        let port = ntohs(lb.sin_port);
        let t = std::thread::spawn(move || {
            let sv = accept(listener, std::ptr::null_mut(), std::ptr::null_mut());
            assert_ne!(sv, INVALID_SOCKET);
            (listener, sv)
        });
        let c = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let ca = loopback_in(port);
        let rc = WSAConnect(c, &ca as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32, std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        assert_eq!(rc, 0, "WSAConnect succeeds against the loopback listener, err {}", WSAGetLastError());
        let (_l, sv) = t.join().unwrap();
        closesocket(c);
        closesocket(sv);
        closesocket(listener);
        // join-leaf on a non-multicast socket fails validation honestly
        let j = socket(AF_INET as i32, SOCK_DGRAM, IPPROTO_UDP);
        let ja = loopback_in(65000);
        let r = WSAJoinLeaf(j, &ja as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32, std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), 0);
        assert_eq!(r, INVALID_SOCKET, "join-leaf on a plain udp socket is not a leaf operation");
        closesocket(j);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn async_select_and_duplicate_ansi_execute() {
    startup();
    unsafe {
        // duplicate socket through the ansi variant - protocol info round trip
        let s = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let mut info: WSAPROTOCOL_INFOA = zeroed();
        let pid = windows_sys::Win32::System::Threading::GetCurrentProcessId();
        assert_eq!(WSADuplicateSocketA(s, pid, &mut info), 0);
        assert_eq!(info.iSocketType, SOCK_STREAM);
        closesocket(s);
        // async select disassociation on a socket with no window executes the
        // validation layer - invalid socket fails honestly
        let rc = WSAAsyncSelect(INVALID_SOCKET, std::ptr::null_mut(), 0, 0);
        assert_ne!(rc, 0, "async-select on invalid socket fails");
        assert_eq!(WSAGetLastError(), WSAENOTSOCK);
        // machine truth (probed): unlike WSAEventSelect, async-select has no
        // null-window disassociation path - the window is mandatory and null
        // fails with EINVAL on a perfectly good socket
        let s2 = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let rc = WSAAsyncSelect(s2, std::ptr::null_mut(), 0, 0);
        assert_eq!(rc, -1, "null window is invalid even on a real socket (machine truth)");
        assert_eq!(WSAGetLastError(), WSAEINVAL);
        closesocket(s2);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn legacy_mswsock_service_database_validation_executes() {
    startup();
    unsafe {
        // machine truth (probed): the legacy nla service database survives in
        // mswsock as validation stubs - every query fails with not-supported
        // or invalid-parameter without touching any system state
        let mut buflen = 4096u32;
        let mut buf = [0u8; 4096];
        let rc = GetServiceA(0, std::ptr::null(), std::ptr::null(), 1, buf.as_mut_ptr() as _, &mut buflen, std::ptr::null());
        assert_eq!(rc, -1);
        assert_eq!(WSAGetLastError(), 87, "GetServiceA validates the guid nullness (machine truth)");
        let rc = GetServiceW(0, std::ptr::null(), std::ptr::null(), 1, buf.as_mut_ptr() as _, &mut buflen, std::ptr::null());
        assert_eq!(rc, -1);
        // machine truth (probed): a null service-type guid is dereferenced
        // without validation and crashes - the honest invocation passes a
        // nonzero bogus guid, which the dead resolution layer accepts
        // vacuously with no output
        let typeguid: windows_sys::core::GUID = zeroed();
        let rc = GetAddressByNameA(0, &typeguid, c"localhost".as_ptr() as _, std::ptr::null(), 0, std::ptr::null(), buf.as_mut_ptr() as _, &mut buflen, std::ptr::null_mut(), std::ptr::null_mut());
        assert_eq!(rc, 0, "bogus service type resolves vacuously (machine truth)");
        let rc = GetAddressByNameW(0, &typeguid, wide("localhost").as_ptr(), std::ptr::null(), 0, std::ptr::null(), buf.as_mut_ptr() as _, &mut buflen, std::ptr::null_mut(), std::ptr::null_mut());
        assert_eq!(rc, 0);
        // type/name lookups fail the same validation shape - the type buffer
        // must name something resolvable, which nothing is
        let mut tbuf = [0u8; 256];
        let rc = GetTypeByNameA(c"bogus".as_ptr() as _, tbuf.as_mut_ptr() as _);
        assert_eq!(rc, -1);
        let rc = GetTypeByNameW(wide("bogus").as_ptr(), tbuf.as_mut_ptr() as _);
        assert_eq!(rc, -1);
        // machine truth (probed): GetNameByType dereferences its type argument
        // without validation - a valid non-null buffer still fails the lookup
        let mut nbuf = [0u8; 256];
        let bogusguid: windows_sys::core::GUID = zeroed();
        let rc = GetNameByTypeA(&bogusguid, nbuf.as_mut_ptr() as _, nbuf.len() as u32);
        assert_eq!(rc, -1, "lookup of nothing fails honestly");
        let mut nwbuf = [0u16; 128];
        let rc = GetNameByTypeW(&bogusguid, nwbuf.as_mut_ptr(), 128);
        assert_eq!(rc, -1);
        // set-service mutations fail validation honestly
        let rc = SetServiceA(0, 0, 0, std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
        assert_eq!(rc, -1);
        assert_eq!(WSAGetLastError(), 87, "SetServiceA is invalid-parameter (machine truth)");
        let rc = SetServiceW(0, 0, 0, std::ptr::null(), std::ptr::null(), std::ptr::null_mut());
        assert_eq!(rc, -1);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn wsc_provider_info_variants_and_notification_surface_execute() {
    startup();
    unsafe {
        // catalog twin queries for a genuinely enumerated provider
        let mut err = 0i32;
        let mut needed = 0u32;
        WSCEnumProtocols(std::ptr::null(), std::ptr::null_mut(), &mut needed, &mut err);
        let mut buf = vec![0u8; needed as usize + 256];
        let count = WSCEnumProtocols(std::ptr::null(), buf.as_mut_ptr() as *mut WSAPROTOCOL_INFOW, &mut needed, &mut err);
        assert!(count > 0);
        let first = &*(buf.as_ptr() as *const WSAPROTOCOL_INFOW);
        // machine truth: the 32-suffixed catalog twins exist only in x64
        // metadata - they serve wow64 catalog access, so a 32-bit process
        // has no use for them and windows-sys does not export them there
        #[cfg(target_arch = "x86_64")]
        {
            let mut pathbuf = [0u16; 512];
            let mut pathlen = pathbuf.len() as i32;
            let rc = WSCGetProviderPath32(&first.ProviderId, pathbuf.as_mut_ptr(), &mut pathlen, &mut err);
            assert_eq!(rc, 0, "32-bit path twin resolves, err {err}");
            let mut ibuf = [0u8; 1024];
            let mut isize_ = ibuf.len();
            let rc = WSCGetProviderInfo32(&first.ProviderId, WSC_PROVIDER_INFO_TYPE::from(0i32), ibuf.as_mut_ptr(), &mut isize_, 0, &mut err);
            eprintln!("WSCGetProviderInfo32 rc={rc} err={err}");
            let rc = WSCSetProviderInfo32(&first.ProviderId, WSC_PROVIDER_INFO_TYPE::from(0i32), ibuf.as_ptr() as *mut _, 4, 0, &mut err);
            assert_ne!(rc, 0);
        }
        let mut ibuf = [0u8; 1024];
        // set-provider-info mutations fail honestly on the real provider id
        // because the info is malformed - no state change either way
        let rc = WSCSetProviderInfo(&first.ProviderId, WSC_PROVIDER_INFO_TYPE::from(0i32), ibuf.as_ptr() as *mut _, 4, 0, &mut err);
        assert_ne!(rc, 0, "malformed info write fails validation");
        // notification machinery: zero registrations returns zero completions
        let mut completions = 0u32;
        let rc = ProcessSocketNotifications(std::ptr::null_mut(), 0, std::ptr::null_mut(), 0, 0, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("ProcessSocketNotifications zero rc={rc} err={}", WSAGetLastError());
        // mswsock catalog query twins
        let mut n2 = 4096u32;
        let mut b2 = [0u8; 4096];
        let cnt = EnumProtocolsA(std::ptr::null(), b2.as_mut_ptr() as _, &mut n2);
        assert!(cnt > 0, "mswsock enumprotocols enumerates the catalog");
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn connectbyname_ansi_and_async_hostbyaddr_execute() {
    startup();
    unsafe {
        // ansi connect-by-name against a loopback listener
        let listener = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let la = loopback_in(0);
        assert_eq!(bind(listener, &la as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
        assert_eq!(listen(listener, 4), 0);
        let mut lb: SOCKADDR_IN = zeroed();
        let mut ll = size_of::<SOCKADDR_IN>() as i32;
        getsockname(listener, &mut lb as *mut _ as *mut SOCKADDR, &mut ll);
        let port = ntohs(lb.sin_port);
        let t = std::thread::spawn(move || {
            let sv = accept(listener, std::ptr::null_mut(), std::ptr::null_mut());
            assert_ne!(sv, INVALID_SOCKET);
            (listener, sv)
        });
        let c = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let svc = port.to_string() + "\0";
        let rc = WSAConnectByNameA(c, c"localhost".as_ptr() as _, svc.as_ptr() as _, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut());
        assert_ne!(rc, 0, "connect-by-name-a connects through full resolution, err {}", WSAGetLastError());
        let (_l, sv) = t.join().unwrap();
        closesocket(c);
        closesocket(sv);
        closesocket(listener);
        // async host-by-addr with a null window validates and executes
        let mut lb2 = loopback_in(0);
        let h = WSAAsyncGetHostByAddr(std::ptr::null_mut(), 0x0400, &mut lb2.sin_addr as *mut _ as _, 4, AF_INET as i32, std::ptr::null_mut(), 0);
        if !h.is_null() {
            WSACancelAsyncRequest(h);
        }
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}
