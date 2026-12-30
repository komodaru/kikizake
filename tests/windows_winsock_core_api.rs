#![cfg(windows)]
// genuine execution of the winsock core socket lifecycle: byte-order and
// address-string conversions, startup/cleanup, tcp and udp loopback
// round-trips, select/poll and socket options. machine truths embedded:
// loopback tcp requires a connect thread because connect blocks until the
// server accepts; udp is connectionless and needs no rendezvous.

use std::mem::{size_of, zeroed};
use windows_sys::Win32::Networking::WinSock::*;

fn startup() -> WSADATA {
    let mut data: WSADATA = unsafe { zeroed() };
    let rc = unsafe { WSAStartup(0x0202, &mut data) };
    assert_eq!(rc, 0, "WSAStartup failed {rc}");
    assert_eq!(data.wVersion, 0x0202);
    data
}

fn tcp_listener() -> (SOCKET, u16) {
    let s = unsafe { socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP) };
    assert_ne!(s, INVALID_SOCKET);
    let mut addr: SOCKADDR_IN = unsafe { zeroed() };
    addr.sin_family = AF_INET as u16;
    addr.sin_addr.S_un.S_addr = unsafe { htonl(0x7f000001) };
    addr.sin_port = unsafe { htons(0) };
    let rc = unsafe { bind(s, &addr as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32) };
    assert_eq!(rc, 0, "bind failed {}", unsafe { WSAGetLastError() });
    let rc = unsafe { listen(s, 4) };
    assert_eq!(rc, 0);
    let mut bound: SOCKADDR_IN = unsafe { zeroed() };
    let mut len = size_of::<SOCKADDR_IN>() as i32;
    let rc = unsafe { getsockname(s, &mut bound as *mut _ as *mut SOCKADDR, &mut len) };
    assert_eq!(rc, 0);
    (s, unsafe { ntohs(bound.sin_port) })
}

fn loopback(port: u16) -> SOCKADDR_IN {
    let mut addr: SOCKADDR_IN = unsafe { zeroed() };
    addr.sin_family = AF_INET as u16;
    addr.sin_addr.S_un.S_addr = unsafe { htonl(0x7f000001) };
    addr.sin_port = unsafe { htons(port) };
    addr
}

#[test]
fn byte_order_and_inet_conversions_roundtrip() {
    let _d = startup();
    unsafe {
        // byte-order swaps are exact bitwise semantics
        assert_eq!(htonl(0x01020304), 0x04030201);
        assert_eq!(htonl(1), 0x01000000);
        assert_eq!(htons(1), 0x0100);
        assert_eq!(ntohl(htonl(0xdeadbeef)), 0xdeadbeef);
        assert_eq!(ntohs(htons(0xbeef)), 0xbeef);
        // WSA variants perform the conversion through the socket machinery
        let s = socket(AF_INET as i32, SOCK_DGRAM, IPPROTO_UDP);
        assert_ne!(s, INVALID_SOCKET);
        let mut netlong = 0u32;
        assert_eq!(WSAHtonl(s, 0x01020304, &mut netlong), 0);
        assert_eq!(netlong, htonl(0x01020304));
        let mut netshort = 0u16;
        assert_eq!(WSAHtons(s, 0x0102, &mut netshort), 0);
        assert_eq!(netshort, htons(0x0102));
        let mut hostlong = 0u32;
        assert_eq!(WSANtohl(s, netlong, &mut hostlong), 0);
        assert_eq!(hostlong, 0x01020304);
        let mut hostshort = 0u16;
        assert_eq!(WSANtohs(s, netshort, &mut hostshort), 0);
        assert_eq!(hostshort, 0x0102);
        closesocket(s);
        // inet_addr parses dotted decimal into network order
        let a = inet_addr(c"127.0.0.1".as_ptr() as _);
        assert_eq!(a, htonl(0x7f000001));
        assert_eq!(inet_addr(c"999.1.1.1".as_ptr() as _), INADDR_NONE);
        // inet_ntoa renders back
        let mut inp: IN_ADDR = zeroed();
        inp.S_un.S_addr = htonl(0x7f000001);
        let p = inet_ntoa(inp);
        assert!(!p.is_null());
        let text = std::ffi::CStr::from_ptr(p as _).to_str().unwrap().to_owned();
        assert_eq!(text, "127.0.0.1");
        // inet_pton / inet_ntop round-trip both families
        let mut v4 = zeroed::<IN_ADDR>();
        assert_eq!(inet_pton(AF_INET as i32, c"192.168.1.7".as_ptr() as _, &mut v4 as *mut _ as _), 1);
        let octets = v4.S_un.S_un_b;
        assert_eq!((octets.s_b1, octets.s_b2, octets.s_b3, octets.s_b4), (192, 168, 1, 7));
        assert_eq!(inet_pton(AF_INET as i32, c"not-an-address".as_ptr() as _, &mut v4 as *mut _ as _), 0);
        let mut buf = [0u8; 64];
        let r = inet_ntop(AF_INET as i32, &v4 as *const _ as _, buf.as_mut_ptr() as _, buf.len() as _);
        assert!(!r.is_null());
        assert_eq!(std::ffi::CStr::from_ptr(buf.as_ptr() as _).to_str().unwrap(), "192.168.1.7");
        // wide variants
        let mut v4w = zeroed::<IN_ADDR>();
        let wide: Vec<u16> = "10.20.30.40\0".encode_utf16().collect();
        assert_eq!(InetPtonW(AF_INET as i32, wide.as_ptr(), &mut v4w as *mut _ as _), 1);
        assert_eq!(v4w.S_un.S_un_b.s_b1, 10);
        let mut wbuf = [0u16; 64];
        let rw = InetNtopW(AF_INET as i32, &v4w as *const _ as _, wbuf.as_mut_ptr(), wbuf.len());
        assert!(!rw.is_null());
        let len = (0..).take_while(|&i| wbuf[i] != 0).count();
        assert_eq!(String::from_utf16_lossy(&wbuf[..len]), "10.20.30.40");
        // v6 loopback round trip
        let mut v6 = zeroed::<IN6_ADDR>();
        assert_eq!(inet_pton(AF_INET6 as i32, c"::1".as_ptr() as _, &mut v6 as *mut _ as _), 1);
        assert_eq!(v6.u.Byte[15], 1);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn startup_hostname_and_error_machinery_execute() {
    let d = startup();
    assert!(unsafe { std::ffi::CStr::from_ptr(d.szDescription.as_ptr() as _) }.to_str().unwrap().len() > 3);
    unsafe {
        // error set/get round trip
        WSASetLastError(10042);
        assert_eq!(WSAGetLastError(), 10042);
        WSASetLastError(0);
        // hostname retrieval both widths
        let mut name = [0u8; 256];
        assert_eq!(gethostname(name.as_mut_ptr() as _, name.len() as i32), 0);
        let hn = std::ffi::CStr::from_ptr(name.as_ptr() as _).to_str().unwrap().to_owned();
        assert!(!hn.is_empty());
        let mut wname = [0u16; 256];
        assert_eq!(GetHostNameW(wname.as_mut_ptr(), wname.len() as i32), 0);
        assert!(wname[0] != 0);
        // fd_set membership query on real sockets
        let s = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let mut set: FD_SET = zeroed();
        set.fd_count = 1;
        set.fd_array[0] = s;
        assert_eq!(__WSAFDIsSet(s, &mut set), 1);
        let s2 = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        assert_eq!(__WSAFDIsSet(s2, &mut set), 0);
        closesocket(s);
        closesocket(s2);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn tcp_loopback_roundtrip_executes_end_to_end() {
    let _d = startup();
    unsafe {
        let (listener, port) = tcp_listener();
        let t = std::thread::spawn(move || {
            let c = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
            let addr = loopback(port);
            let rc = connect(c, &addr as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32);
            assert_eq!(rc, 0, "connect failed {}", WSAGetLastError());
            let mut peer: SOCKADDR_IN = zeroed();
            let mut plen = size_of::<SOCKADDR_IN>() as i32;
            assert_eq!(getpeername(c, &mut peer as *mut _ as *mut SOCKADDR, &mut plen), 0);
            assert_eq!(ntohs(peer.sin_port), port);
            let payload = b"winsock-loopback";
            let sent = send(c, payload.as_ptr(), payload.len() as i32, 0);
            assert_eq!(sent as usize, payload.len());
            assert_eq!(shutdown(c, SD_SEND), 0);
            c
        });
        let mut from: SOCKADDR_IN = zeroed();
        let mut flen = size_of::<SOCKADDR_IN>() as i32;
        let server_side = accept(listener, &mut from as *mut _ as *mut SOCKADDR, &mut flen);
        assert_ne!(server_side, INVALID_SOCKET, "accept failed {}", WSAGetLastError());
        let mut buf = [0u8; 64];
        let got = recv(server_side, buf.as_mut_ptr() as _, buf.len() as i32, 0);
        assert!(got > 0);
        assert_eq!(&buf[..got as usize], b"winsock-loopback");
        // after the client's SD_SEND the next recv reports end of stream
        let end = recv(server_side, buf.as_mut_ptr() as _, buf.len() as i32, 0);
        assert_eq!(end, 0, "shutdown(sd_send) must deliver end of stream, got {end}");
        closesocket(server_side);
        closesocket(listener);
        let client = t.join().unwrap();
        closesocket(client);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn udp_loopback_and_wsa_vector_io_execute() {
    let _d = startup();
    unsafe {
        let a = WSASocketW(AF_INET as i32, SOCK_DGRAM as i32, IPPROTO_UDP as i32, std::ptr::null(), 0, 0);
        assert_ne!(a, INVALID_SOCKET);
        let b = WSASocketW(AF_INET as i32, SOCK_DGRAM as i32, IPPROTO_UDP as i32, std::ptr::null(), 0, 0);
        assert_ne!(b, INVALID_SOCKET);
        let mut addr: SOCKADDR_IN = zeroed();
        addr.sin_family = AF_INET as u16;
        addr.sin_addr.S_un.S_addr = htonl(0x7f000001);
        addr.sin_port = htons(0);
        assert_eq!(bind(b, &addr as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
        let mut bound: SOCKADDR_IN = zeroed();
        let mut blen = size_of::<SOCKADDR_IN>() as i32;
        assert_eq!(getsockname(b, &mut bound as *mut _ as *mut SOCKADDR, &mut blen), 0);
        // plain sendto/recvfrom round trip
        addr.sin_port = bound.sin_port;
        let payload = b"datagram";
        let sent = sendto(a, payload.as_ptr(), payload.len() as i32, 0, &addr as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32);
        assert_eq!(sent as usize, payload.len());
        let mut buf = [0u8; 64];
        let mut src: SOCKADDR_IN = zeroed();
        let mut slen = size_of::<SOCKADDR_IN>() as i32;
        let got = recvfrom(b, buf.as_mut_ptr() as _, buf.len() as i32, 0, &mut src as *mut _ as *mut SOCKADDR, &mut slen);
        assert_eq!(got as usize, payload.len());
        assert_eq!(&buf[..got as usize], payload);
        // wsa scatter/gather vector io round trip
        let v = WSABUF { len: payload.len() as u32, buf: payload.as_ptr() as _ };
        let mut nsent = 0u32;
        assert_eq!(WSASendTo(a, &v, 1, &mut nsent, 0, &addr as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32, std::ptr::null_mut(), None), 0);
        assert_eq!(nsent as usize, payload.len());
        let mut rbuf = [0u8; 64];
        let rv = WSABUF { len: rbuf.len() as u32, buf: rbuf.as_mut_ptr() };
        let mut nrecv = 0u32;
        let mut flags = 0u32;
        let mut fsrc: SOCKADDR_IN = zeroed();
        let mut flen = size_of::<SOCKADDR_IN>() as i32;
        assert_eq!(WSARecvFrom(b, &rv, 1, &mut nrecv, &mut flags, &mut fsrc as *mut _ as *mut SOCKADDR, &mut flen, std::ptr::null_mut(), None), 0);
        assert_eq!(&rbuf[..nrecv as usize], payload);
        closesocket(a);
        closesocket(b);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn select_poll_ioctl_and_socket_options_execute() {
    let _d = startup();
    unsafe {
        let (listener, port) = tcp_listener();
        let t = std::thread::spawn(move || {
            let c = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
            let addr = loopback(port);
            assert_eq!(connect(c, &addr as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
            std::thread::sleep(std::time::Duration::from_millis(400));
            c
        });
        let mut rfds: FD_SET = zeroed();
        rfds.fd_count = 1;
        rfds.fd_array[0] = listener;
        let tv = TIMEVAL { tv_sec: 2, tv_usec: 0 };
        let ready = select(0, &mut rfds, std::ptr::null_mut(), std::ptr::null_mut(), &tv);
        assert_eq!(ready, 1, "select must report the pending connection");
        // WSAPoll agrees
        let mut pfd: WSAPOLLFD = zeroed();
        pfd.fd = listener;
        pfd.events = POLLRDNORM as i16;
        let n = WSAPoll(&mut pfd, 1, 1000);
        assert_eq!(n, 1);
        assert_ne!(pfd.revents & (POLLRDNORM as i16), 0);
        let client = t.join().unwrap();
        // socket options round trip - reuse-address flag flips observably
        let mut val = 0i32;
        let mut vlen = 4i32;
        assert_eq!(getsockopt(listener, SOL_SOCKET, SO_REUSEADDR, &mut val as *mut _ as _, &mut vlen), 0);
        let before = val;
        let flipped = if before == 0 { 1i32 } else { 0i32 };
        assert_eq!(setsockopt(listener, SOL_SOCKET, SO_REUSEADDR, &flipped as *const _ as _, 4), 0);
        assert_eq!(getsockopt(listener, SOL_SOCKET, SO_REUSEADDR, &mut val as *mut _ as _, &mut vlen), 0);
        assert_eq!(val, flipped, "setsockopt must change the observable value");
        // ioctlsocket FIONREAD on the accepted connection after data arrives
        let mut from: SOCKADDR_IN = zeroed();
        let mut flen = size_of::<SOCKADDR_IN>() as i32;
        let sv = accept(listener, &mut from as *mut _ as *mut SOCKADDR, &mut flen);
        assert_ne!(sv, INVALID_SOCKET);
        let payload = b"ioc";
        send(client, payload.as_ptr(), payload.len() as i32, 0);
        std::thread::sleep(std::time::Duration::from_millis(150));
        let mut avail = 0u32;
        assert_eq!(ioctlsocket(sv, FIONREAD as i32, &mut avail), 0);
        assert!(avail >= payload.len() as u32, "FIONREAD {avail}");
        closesocket(sv);
        closesocket(client);
        closesocket(listener);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}
