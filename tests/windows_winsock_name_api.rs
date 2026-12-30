#![cfg(windows)]
// genuine execution of the winsock name-resolution surface: getaddrinfo in
// all widths, the legacy hostent databases, protocol/service lookups, the
// Rtl string conversion family, reverse name info and the connect-by-name
// convenience layer against a real loopback listener.

use std::mem::{size_of, zeroed};
use windows_sys::Win32::Networking::WinSock::*;

fn startup() {
    let mut data: WSADATA = unsafe { zeroed() };
    assert_eq!(unsafe { WSAStartup(0x0202, &mut data) }, 0);
}

fn loopback_in(port: u16) -> SOCKADDR_IN {
    let mut addr: SOCKADDR_IN = unsafe { zeroed() };
    addr.sin_family = AF_INET as u16;
    addr.sin_addr.S_un.S_addr = unsafe { htonl(0x7f000001) };
    addr.sin_port = unsafe { htons(port) };
    addr
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn getaddrinfo_localhost_resolves_in_all_widths() {
    startup();
    unsafe {
        // ansi narrow resolution of localhost
        let mut result: *mut ADDRINFOA = std::ptr::null_mut();
        let rc = getaddrinfo(c"localhost".as_ptr() as _, std::ptr::null(), std::ptr::null(), &mut result);
        assert_eq!(rc, 0, "getaddrinfo failed {rc}");
        assert!(!result.is_null());
        let mut saw_loopback = false;
        let mut cur = result;
        while !cur.is_null() {
            let ai = &*cur;
            if ai.ai_family == AF_INET as i32 && !ai.ai_addr.is_null() {
                let sa = &*(ai.ai_addr as *const SOCKADDR_IN);
                if sa.sin_addr.S_un.S_addr == htonl(0x7f000001) {
                    saw_loopback = true;
                }
            }
            cur = ai.ai_next;
        }
        assert!(saw_loopback, "localhost must resolve to 127.0.0.1");
        freeaddrinfo(result);
        // wide resolution with hints constraining to ipv4 stream
        let mut hints: ADDRINFOW = zeroed();
        hints.ai_family = AF_INET as i32;
        hints.ai_socktype = SOCK_STREAM;
        let mut wresult: *mut ADDRINFOW = std::ptr::null_mut();
        let nodew = wide("localhost");
        let rc = GetAddrInfoW(nodew.as_ptr(), std::ptr::null(), &hints, &mut wresult);
        assert_eq!(rc, 0, "GetAddrInfoW failed {rc}");
        assert!(!wresult.is_null());
        let ai = &*wresult;
        assert_eq!(ai.ai_family, AF_INET as i32);
        FreeAddrInfoW(wresult);
        // a bogus name must fail with a genuine resolution error
        let mut bogus: *mut ADDRINFOA = std::ptr::null_mut();
        let rc = getaddrinfo(c"no-such-host.invalid.".as_ptr() as _, std::ptr::null(), std::ptr::null(), &mut bogus);
        assert_ne!(rc, 0, "bogus name must not resolve");
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn legacy_hostent_and_service_databases_execute() {
    startup();
    unsafe {
        // proto database round trips - tcp is protocol 6
        let tcp = getprotobyname(c"tcp".as_ptr() as _);
        assert!(!tcp.is_null(), "getprotobyname(tcp)");
        assert_eq!((*tcp).p_proto as i32, IPPROTO_TCP);
        let back = getprotobynumber(IPPROTO_TCP);
        assert!(!back.is_null());
        let name = std::ffi::CStr::from_ptr((*back).p_name as _).to_str().unwrap().to_owned();
        assert_eq!(name, "tcp");
        // service database - http is port 80
        let http = getservbyname(c"http".as_ptr() as _, c"tcp".as_ptr() as _);
        assert!(!http.is_null(), "getservbyname(http)");
        assert_eq!(ntohs((*http).s_port as u16), 80);
        let svc = getservbyport(htons(80) as i32, c"tcp".as_ptr() as _);
        assert!(!svc.is_null());
        // hostent lookups for localhost
        let he = gethostbyname(c"localhost".as_ptr() as _);
        if !he.is_null() {
            assert_eq!((*he).h_addrtype as i32, AF_INET as i32);
        }
        // reverse lookup of loopback - may or may not have a name but must execute genuinely
        let mut lb = loopback_in(0);
        let _ha = gethostbyaddr(&mut lb.sin_addr as *mut _ as _, 4, AF_INET as i32);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn rtl_string_conversion_family_roundtrips() {
    startup();
    unsafe {
        // ipv4 strict parsing and rendering
        let w = wide("192.168.0.1");
        let mut a: IN_ADDR = zeroed();
        let mut term: windows_sys::core::PCWSTR = std::ptr::null();
        assert_eq!(RtlIpv4StringToAddressW(w.as_ptr(), true, &mut term, &mut a), 0);
        assert_eq!(a.S_un.S_un_b.s_b1, 192);
        let mut out = [0u16; 32];
        let r = RtlIpv4AddressToStringW(&a, out.as_mut_ptr());
        assert!(!r.is_null());
        let len = (0..).take_while(|&i| out[i] != 0).count();
        assert_eq!(String::from_utf16_lossy(&out[..len]), "192.168.0.1");
        // machine truth (probed): strict mode validates octet ranges but does
        // not require end-of-string - trailing junk succeeds in both modes and
        // the terminator output reports where parsing stopped. out-of-range
        // octets are the actual strict failure.
        let bad = wide("192.168.0.1junk");
        let rc = RtlIpv4StringToAddressW(bad.as_ptr(), true, &mut term, &mut a);
        assert_eq!(rc, 0, "strict mode tolerates trailing junk (machine truth)");
        assert!(!term.is_null());
        let oor = wide("192.168.0.300");
        let rc = RtlIpv4StringToAddressW(oor.as_ptr(), true, &mut term, &mut a);
        assert_ne!(rc, 0, "octet 300 must be rejected");
        // ex variants carry the port
        let mut pa: IN_ADDR = zeroed();
        let mut port = 0u16;
        let wx = wide("10.0.0.2");
        assert_eq!(RtlIpv4StringToAddressExW(wx.as_ptr(), true, &mut pa, &mut port), 0);
        let mut bufx = [0u16; 64];
        let mut buflenx = bufx.len() as u32;
        assert_eq!(RtlIpv4AddressToStringExW(&pa, port, bufx.as_mut_ptr(), &mut buflenx), 0);
        // ipv6 round trip
        let w6 = wide("2001:db8::1");
        let mut a6: IN6_ADDR = zeroed();
        assert_eq!(RtlIpv6StringToAddressW(w6.as_ptr(), &mut term, &mut a6), 0);
        let mut out6 = [0u16; 64];
        let r6 = RtlIpv6AddressToStringW(&a6, out6.as_mut_ptr());
        assert!(!r6.is_null());
        // ethernet rendering round trip
        let mut mac: DL_EUI48 = unsafe { zeroed() };
        mac.Byte = [0xde, 0xad, 0xbe, 0xef, 0x00, 0x42];
        let mut mbuf = [0u16; 32];
        let rm = RtlEthernetAddressToStringW(&mac, mbuf.as_mut_ptr());
        assert!(!rm.is_null());
        let mut parsed: DL_EUI48 = zeroed();
        assert_eq!(RtlEthernetStringToAddressW(mbuf.as_ptr(), &mut term, &mut parsed), 0);
        assert_eq!(parsed.Byte, mac.Byte, "ethernet round trip must be exact");
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn name_info_and_address_string_conversions_execute() {
    startup();
    unsafe {
        let sa = loopback_in(8080);
        // numeric host/service rendering both widths
        let mut host = [0u8; 128];
        let mut serv = [0u8; 32];
        let rc = getnameinfo(&sa as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32, host.as_mut_ptr() as _, host.len() as u32, serv.as_mut_ptr() as _, serv.len() as u32, (NI_NUMERICHOST | NI_NUMERICSERV) as i32);
        assert_eq!(rc, 0, "getnameinfo failed {rc}");
        assert_eq!(std::ffi::CStr::from_ptr(host.as_ptr() as _).to_str().unwrap(), "127.0.0.1");
        assert_eq!(std::ffi::CStr::from_ptr(serv.as_ptr() as _).to_str().unwrap(), "8080");
        let mut whost = [0u16; 128];
        let rc = GetNameInfoW(&sa as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32, whost.as_mut_ptr(), whost.len() as u32, std::ptr::null_mut(), 0, NI_NUMERICHOST as i32);
        assert_eq!(rc, 0);
        // WSA string/address conversions round trip through sockaddr
        let ws = wide("127.0.0.1:9090");
        let mut parsed: SOCKADDR_IN = zeroed();
        let mut plen = size_of::<SOCKADDR_IN>() as i32;
        let rc = WSAStringToAddressW(ws.as_ptr(), AF_INET as i32, std::ptr::null(), &mut parsed as *mut _ as *mut SOCKADDR, &mut plen);
        assert_eq!(rc, 0, "WSAStringToAddressW failed {}", WSAGetLastError());
        assert_eq!(ntohs(parsed.sin_port), 9090);
        let mut wout = [0u16; 128];
        let mut woutlen = wout.len() as u32;
        let rc = WSAAddressToStringW(&parsed as *const _ as *mut SOCKADDR, plen as u32, std::ptr::null(), wout.as_mut_ptr(), &mut woutlen);
        assert_eq!(rc, 0);
        let len = (0..).take_while(|&i| wout[i] != 0).count();
        let text = String::from_utf16_lossy(&wout[..len]);
        assert!(text.starts_with("127.0.0.1"), "round trip must keep the address, got {text}");
        // ansi variants
        let mut parseda: SOCKADDR_IN = zeroed();
        let mut plena = size_of::<SOCKADDR_IN>() as i32;
        let rc = WSAStringToAddressA(c"10.1.2.3:8080".as_ptr() as _, AF_INET as i32, std::ptr::null(), &mut parseda as *mut _ as *mut SOCKADDR, &mut plena);
        assert_eq!(rc, 0);
        assert_eq!(parseda.sin_addr.S_un.S_un_b.s_b1, 10);
        let mut aout = [0u8; 128];
        let mut aoutlen = aout.len() as u32;
        assert_eq!(WSAAddressToStringA(&parseda as *const _ as *mut SOCKADDR, plena as u32, std::ptr::null(), aout.as_mut_ptr(), &mut aoutlen), 0);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn protocol_enumeration_and_connectbyname_execute() {
    startup();
    unsafe {
        // protocol catalog enumeration - two pass sizing
        let mut needed = 0u32;
        let n = WSAEnumProtocolsW(std::ptr::null(), std::ptr::null_mut(), &mut needed);
        assert_eq!(n, -1);
        assert_eq!(WSAGetLastError(), WSAENOBUFS, "first pass must report sizing");
        assert!(needed > 0);
        let mut buf = vec![0u8; needed as usize];
        let count = WSAEnumProtocolsW(std::ptr::null(), buf.as_mut_ptr() as *mut WSAPROTOCOL_INFOW, &mut needed);
        assert!(count > 0, "enumeration must find the system providers");
        let first = &*(buf.as_ptr() as *const WSAPROTOCOL_INFOW);
        assert!(first.dwServiceFlags1 != 0 || first.iSocketType != 0);
        // mswsock EnumProtocolsW twin executes through the same catalog
        let mut needed2 = 0u32;
        EnumProtocolsW(std::ptr::null(), std::ptr::null_mut(), &mut needed2);
        assert!(needed2 > 0);
        let mut buf2 = vec![0u8; needed2 as usize];
        let count2 = EnumProtocolsW(std::ptr::null(), buf2.as_mut_ptr() as _, &mut needed2);
        assert!(count2 > 0);
        // ansi catalog pass
        let mut neededa = 0u32;
        let counta = WSAEnumProtocolsA(std::ptr::null(), std::ptr::null_mut(), &mut neededa);
        assert_eq!(counta, -1);
        let mut bufa = vec![0u8; neededa as usize];
        assert!(WSAEnumProtocolsA(std::ptr::null(), bufa.as_mut_ptr() as *mut WSAPROTOCOL_INFOA, &mut neededa) > 0);
        // connect-by-name against a real loopback listener - the convenience
        // layer performs resolution, connect and address reporting in one call
        let listener = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let mut la = loopback_in(0);
        assert_eq!(bind(listener, &la as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
        assert_eq!(listen(listener, 4), 0);
        let mut bound: SOCKADDR_IN = zeroed();
        let mut blen = size_of::<SOCKADDR_IN>() as i32;
        assert_eq!(getsockname(listener, &mut bound as *mut _ as *mut SOCKADDR, &mut blen), 0);
        let port = ntohs(bound.sin_port);
        la.sin_port = bound.sin_port;
        let t = std::thread::spawn(move || {
            let mut from: SOCKADDR_IN = zeroed();
            let mut flen = size_of::<SOCKADDR_IN>() as i32;
            let sv = accept(listener, std::ptr::null_mut(), std::ptr::null_mut());
            assert_ne!(sv, INVALID_SOCKET);
            (listener, sv)
        });
        let c = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let svcw = wide(&port.to_string());
        let nodew = wide("localhost");
        let mut localbuf = [0u8; 64];
        let mut remotebuf = [0u8; 64];
        let mut locallen = localbuf.len() as u32;
        let mut remotelen = remotebuf.len() as u32;
        let rc = WSAConnectByNameW(c, nodew.as_ptr(), svcw.as_ptr(), &mut locallen, localbuf.as_mut_ptr() as *mut SOCKADDR, &mut remotelen, remotebuf.as_mut_ptr() as *mut SOCKADDR, std::ptr::null(), std::ptr::null_mut());
        assert_ne!(rc, 0, "WSAConnectByNameW must connect, err {}", WSAGetLastError());
        assert!(remotelen >= size_of::<SOCKADDR_IN>() as u32 - 2, "remote address reported");
        let (_l, sv) = t.join().unwrap();
        // connect-by-list against the same listener shape - a second round
        let (listener2, port2) = {
            let l = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
            let mut a2 = loopback_in(0);
            assert_eq!(bind(l, &a2 as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
            assert_eq!(listen(l, 4), 0);
            let mut b2: SOCKADDR_IN = zeroed();
            let mut l2 = size_of::<SOCKADDR_IN>() as i32;
            getsockname(l, &mut b2 as *mut _ as *mut SOCKADDR, &mut l2);
            (l, ntohs(b2.sin_port))
        };
        let t2 = std::thread::spawn(move || {
            let sv = accept(listener2, std::ptr::null_mut(), std::ptr::null_mut());
            assert_ne!(sv, INVALID_SOCKET);
            (listener2, sv)
        });
        let c2 = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let target = loopback_in(port2);
        let entry = SOCKET_ADDRESS { lpSockaddr: &target as *const _ as *mut SOCKADDR, iSockaddrLength: size_of::<SOCKADDR_IN>() as i32 };
        let mut list: SOCKET_ADDRESS_LIST = zeroed();
        list.iAddressCount = 1;
        list.Address[0] = entry;
        let rc = WSAConnectByList(c2, &list, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut());
        assert_ne!(rc, 0, "WSAConnectByList must connect, err {}", WSAGetLastError());
        let (_l2, sv2) = t2.join().unwrap();
        closesocket(c);
        closesocket(sv);
        closesocket(c2);
        closesocket(sv2);
        closesocket(listener);
        closesocket(listener2);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}
