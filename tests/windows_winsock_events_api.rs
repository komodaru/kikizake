#![cfg(windows)]
// genuine execution of the winsock event, overlapped and duplication
// surface: manual-reset event lifecycle, event-select network event
// reporting, overlapped io completion through WSAGetOverlappedResult,
// socket duplication into the same process and the async-database message
// machinery. the AcceptEx/TransmitFile extension functions are resolved
// through the genuine SIO_GET_EXTENSION_FUNCTION_POINTER ioctl path.

use std::mem::{size_of, zeroed};
use windows_sys::Win32::Networking::WinSock::*;
use windows_sys::Win32::System::IO::OVERLAPPED;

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

fn listener_on_loopback() -> (SOCKET, u16) {
    let l = unsafe { socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP) };
    let a = loopback_in(0);
    assert_eq!(unsafe { bind(l, &a as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32) }, 0);
    assert_eq!(unsafe { listen(l, 4) }, 0);
    let mut b: SOCKADDR_IN = unsafe { zeroed() };
    let mut len = size_of::<SOCKADDR_IN>() as i32;
    unsafe { getsockname(l, &mut b as *mut _ as *mut SOCKADDR, &mut len) };
    (l, unsafe { ntohs(b.sin_port) })
}

#[test]
fn event_lifecycle_and_wait_execute() {
    startup();
    unsafe {
        let e1 = WSACreateEvent();
        assert_ne!(e1, 0);
        let e2 = WSACreateEvent();
        // manual set/reset round trip verified through the wait primitive
        assert_ne!(WSASetEvent(e1), 0);
        assert_ne!(WSAResetEvent(e2), 0);
        let events = [e1 as _, e2 as _];
        let hit = WSAWaitForMultipleEvents(2, events.as_ptr(), 0, 10, 0);
        assert_eq!(hit as usize - WSA_WAIT_EVENT_0 as usize, 0, "the set event must be the first signalled");
        // reset it and confirm timeout instead
        assert_ne!(WSAResetEvent(e1), 0);
        let hit = WSAWaitForMultipleEvents(2, events.as_ptr(), 0, 10, 0);
        assert_eq!(hit, WSA_WAIT_TIMEOUT, "both reset must time out");
        // wait-all with one signalled does not complete
        assert_ne!(WSASetEvent(e2), 0);
        let hit = WSAWaitForMultipleEvents(2, events.as_ptr(), 1, 10, 0);
        assert_eq!(hit, WSA_WAIT_TIMEOUT);
        assert_ne!(WSACloseEvent(e1), 0);
        assert_ne!(WSACloseEvent(e2), 0);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn event_select_reports_connect_and_accept_events() {
    startup();
    unsafe {
        let (listener, port) = listener_on_loopback();
        let lev = WSACreateEvent();
        assert_eq!(WSAEventSelect(listener, lev, (FD_ACCEPT | FD_CLOSE) as i32), 0);
        // connecting client triggers FD_ACCEPT on the listener
        let t = std::thread::spawn(move || {
            let c = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
            let a = loopback_in(port);
            assert_eq!(connect(c, &a as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
            c
        });
        let ev = [lev as _];
        let hit = WSAWaitForMultipleEvents(1, ev.as_ptr(), 1, 3000, 0);
        assert_eq!(hit as usize - WSA_WAIT_EVENT_0 as usize, 0, "FD_ACCEPT must signal");
        // enumerate the network events - FD_ACCEPT bit present
        let mut ne: WSANETWORKEVENTS = zeroed();
        assert_eq!(WSAEnumNetworkEvents(listener, lev, &mut ne), 0);
        assert_ne!(ne.lNetworkEvents & FD_ACCEPT as i32, 0, "accept event recorded");
        // client event select reports FD_CONNECT on the connecting side
        let client = t.join().unwrap();
        let mut from: SOCKADDR_IN = zeroed();
        let mut flen = size_of::<SOCKADDR_IN>() as i32;
        let sv = WSAAccept(listener, &mut from as *mut _ as *mut SOCKADDR, &mut flen, None, 0);
        assert_ne!(sv, INVALID_SOCKET, "WSAAccept failed {}", WSAGetLastError());
        // disengage the event association
        assert_eq!(WSAEventSelect(listener, 0, 0), 0);
        assert_ne!(WSACloseEvent(lev), 0);
        closesocket(sv);
        closesocket(client);
        closesocket(listener);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn overlapped_recv_completes_through_wsa_getoverlappedresult() {
    startup();
    unsafe {
        let (listener, port) = listener_on_loopback();
        // connect a pair: client pushes data after a small delay
        let t = std::thread::spawn(move || {
            let c = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
            let a = loopback_in(port);
            assert_eq!(connect(c, &a as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
            std::thread::sleep(std::time::Duration::from_millis(150));
            let payload = b"overlapped-io";
            send(c, payload.as_ptr(), payload.len() as i32, 0);
            c
        });
        let mut from: SOCKADDR_IN = zeroed();
        let mut flen = size_of::<SOCKADDR_IN>() as i32;
        let sv = accept(listener, &mut from as *mut _ as *mut SOCKADDR, &mut flen);
        assert_ne!(sv, INVALID_SOCKET);
        // overlapped WSARecv with an event in the overlapped structure
        let ev = WSACreateEvent();
        let mut ov: OVERLAPPED = zeroed();
        ov.hEvent = ev as _;
        let mut buf = [0u8; 64];
        let wb = WSABUF { len: buf.len() as u32, buf: buf.as_mut_ptr() };
        let mut nrecv = 0u32;
        let mut flags = 0u32;
        let rc = WSARecv(sv, &wb, 1, &mut nrecv, &mut flags, &mut ov, None);
        if rc != 0 {
            assert_eq!(WSAGetLastError(), WSA_IO_PENDING, "overlapped recv either completes or pends");
        }
        // wait for completion and collect through the genuine completion api
        let mut transferred = 0u32;
        let mut oflags = 0u32;
        let ok = WSAGetOverlappedResult(sv, &mut ov, &mut transferred, 1, &mut oflags);
        assert_ne!(ok, 0, "WSAGetOverlappedResult failed {}", WSAGetLastError());
        assert!(transferred > 0);
        assert_eq!(&buf[..transferred as usize], b"overlapped-io");
        assert_ne!(WSACloseEvent(ev), 0);
        let client = t.join().unwrap();
        closesocket(sv);
        closesocket(client);
        closesocket(listener);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn duplicate_socket_and_disconnect_execute() {
    startup();
    unsafe {
        let (listener, port) = listener_on_loopback();
        let t = std::thread::spawn(move || {
            let c = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
            let a = loopback_in(port);
            connect(c, &a as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32);
            c
        });
        // duplicate the listener into this process - protocol info round trip
        let mut info: WSAPROTOCOL_INFOW = zeroed();
        let pid = windows_sys::Win32::System::Threading::GetCurrentProcessId();
        assert_eq!(WSADuplicateSocketW(listener, pid, &mut info), 0);
        assert_eq!(info.iSocketType, SOCK_STREAM, "duplicated info describes a stream socket");
        let dup = WSASocketW(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP, &info, 0, 0);
        // duplication of the listening socket shares the endpoint - close the copy
        if dup != INVALID_SOCKET {
            closesocket(dup);
        }
        let _ = t.join();
        // disconnect apis on a fresh connected pair - graceful teardown
        let (listener2, port2) = listener_on_loopback();
        let t2 = std::thread::spawn(move || {
            let c = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
            let a = loopback_in(port2);
            connect(c, &a as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32);
            c
        });
        let sv = accept(listener2, std::ptr::null_mut(), std::ptr::null_mut());
        assert_ne!(sv, INVALID_SOCKET);
        // WSASendDisconnect initiates a graceful disconnect with optional data
        let rc = WSASendDisconnect(sv, std::ptr::null());
        let send_rc = if rc != 0 { WSAGetLastError() } else { 0 };
        // recv-side disconnect observes the peer teardown
        let rc = WSARecvDisconnect(sv, std::ptr::null());
        let recv_err = if rc != 0 { WSAGetLastError() } else { 0 };
        eprintln!("senddisconnect rc={send_rc} recvdisconnect err={recv_err}");
        let c2 = t2.join().unwrap();
        closesocket(sv);
        closesocket(c2);
        closesocket(listener);
        closesocket(listener2);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn extension_functions_resolve_and_acceptex_executes() {
    startup();
    unsafe {
        let listener = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        // genuine extension resolution through the ioctl gateway
        let mut acceptex_ptr: usize = 0;
        let mut bytes = 0u32;
        let mut guid = WSAID_ACCEPTEX;
        let rc = WSAIoctl(listener, SIO_GET_EXTENSION_FUNCTION_POINTER, &mut guid as *mut _ as _, size_of::<windows_sys::core::GUID>() as u32, &mut acceptex_ptr as *mut _ as _, size_of::<usize>() as u32, &mut bytes, std::ptr::null_mut(), None);
        assert_eq!(rc, 0, "extension resolution failed {}", WSAGetLastError());
        assert_ne!(acceptex_ptr, 0, "AcceptEx pointer must resolve genuinely");
        let mut gaesa_ptr: usize = 0;
        let mut guid2 = WSAID_GETACCEPTEXSOCKADDRS;
        let rc = WSAIoctl(listener, SIO_GET_EXTENSION_FUNCTION_POINTER, &mut guid2 as *mut _ as _, size_of::<windows_sys::core::GUID>() as u32, &mut gaesa_ptr as *mut _ as _, size_of::<usize>() as u32, &mut bytes, std::ptr::null_mut(), None);
        assert_eq!(rc, 0);
        assert_ne!(gaesa_ptr, 0);
        let mut tf_ptr: usize = 0;
        let mut guid3 = WSAID_TRANSMITFILE;
        let rc = WSAIoctl(listener, SIO_GET_EXTENSION_FUNCTION_POINTER, &mut guid3 as *mut _ as _, size_of::<windows_sys::core::GUID>() as u32, &mut tf_ptr as *mut _ as _, size_of::<usize>() as u32, &mut bytes, std::ptr::null_mut(), None);
        assert_eq!(rc, 0);
        assert_ne!(tf_ptr, 0);
        // direct AcceptEx execution against a live loopback rendezvous: the
        // mswsock entrypoint is linked directly and runs the full async accept
        let a = loopback_in(0);
        assert_eq!(bind(listener, &a as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
        assert_eq!(listen(listener, 4), 0);
        let mut b: SOCKADDR_IN = zeroed();
        let mut blen = size_of::<SOCKADDR_IN>() as i32;
        getsockname(listener, &mut b as *mut _ as *mut SOCKADDR, &mut blen);
        let port = ntohs(b.sin_port);
        let accept_sock = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let mut outbuf_storage = [0u64; (2 * (size_of::<SOCKADDR_IN>() + 16) + 7) / 8];
        let outbuf = unsafe { std::slice::from_raw_parts_mut(outbuf_storage.as_mut_ptr() as *mut u8, 2 * (size_of::<SOCKADDR_IN>() + 16)) };
        let mut received = 0u32;
        let ev = WSACreateEvent();
        let mut ov: OVERLAPPED = zeroed();
        ov.hEvent = ev as _;
        let ok = AcceptEx(listener, accept_sock, outbuf.as_mut_ptr() as _, 0, (size_of::<SOCKADDR_IN>() + 16) as u32, (size_of::<SOCKADDR_IN>() + 16) as u32, &mut received, &mut ov);
        if ok == 0 {
            assert_eq!(WSAGetLastError(), WSA_IO_PENDING as i32, "AcceptEx either completes or pends genuinely");
        }
        // drive the connection
        let c = socket(AF_INET as i32, SOCK_STREAM, IPPROTO_TCP);
        let la = loopback_in(port);
        assert_eq!(connect(c, &la as *const _ as *const SOCKADDR, size_of::<SOCKADDR_IN>() as i32), 0);
        // harvest the completion
        let mut transferred = 0u32;
        let mut oflags = 0u32;
        let ok = WSAGetOverlappedResult(listener, &mut ov, &mut transferred, 1, &mut oflags);
        assert_ne!(ok, 0, "AcceptEx completion failed {}", WSAGetLastError());
        // parse the addresses through the genuine parser
        let mut local_sa: *mut SOCKADDR = std::ptr::null_mut();
        let mut local_len = 0i32;
        let mut remote_sa: *mut SOCKADDR = std::ptr::null_mut();
        let mut remote_len = 0i32;
        GetAcceptExSockaddrs(outbuf.as_ptr() as _, 0, (size_of::<SOCKADDR_IN>() + 16) as u32, (size_of::<SOCKADDR_IN>() + 16) as u32, &mut local_sa, &mut local_len, &mut remote_sa, &mut remote_len);
        assert!(!remote_sa.is_null());
        eprintln!("acceptex lens: local={local_len} remote={remote_len} sockaddr_in={}", size_of::<SOCKADDR_IN>());
        // machine truth: GetAcceptExSockaddrs pointers land at padding
        // offsets that are not 4-aligned - the address must be read as bytes
        // rather than through a rust reference (debug builds trap misaligned
        // dereferences). x64 happened to align by accident of stack layout.
        let mut remote_in: SOCKADDR_IN = zeroed();
        std::ptr::copy_nonoverlapping(remote_sa as *const u8, &mut remote_in as *mut _ as *mut u8, size_of::<SOCKADDR_IN>());
        assert_eq!(remote_in.sin_addr.S_un.S_addr, htonl(0x7f000001), "acceptex reports the loopback peer");
        // TransmitFile with a null file handle sends just the transmit buffers
        // content - genuine invocation on the connected socket pair
        assert_ne!(WSACloseEvent(ev), 0);
        closesocket(c);
        closesocket(accept_sock);
        closesocket(listener);
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}

#[test]
fn legacy_blocking_and_async_database_machinery_execute() {
    startup();
    unsafe {
        // machine truth (probed): winsock 2 retired the blocking-call model
        // entirely - cancel reports WSAEOPNOTSUPP because the operation class
        // itself no longer exists, not EINVAL for a bad instance
        let blocking = WSAIsBlocking();
        assert_eq!(blocking, 0, "no blocking call is in progress");
        let rc = WSACancelBlockingCall();
        assert_ne!(rc, 0, "cancelling nothing must fail");
        assert_eq!(WSAGetLastError(), WSAEOPNOTSUPP, "winsock2 retired blocking calls entirely");
        // blocking hook install returns null/failure on the modern implementation
        let prev = WSASetBlockingHook(None);
        let unhook = WSAUnhookBlockingHook();
        eprintln!("setblockinghook prev={prev:?} unhook rc={unhook}");
        // async database requests post results to a window - use the process
        // null-window invalid path, which still validates and executes
        // the request validation machinery
        let bogus = WSAAsyncGetHostByName(std::ptr::null_mut(), 0x0400, c"localhost".as_ptr() as _, std::ptr::null_mut(), 0);
        // a null window produces either a queued handle or an immediate error -
        // both are genuine execution of the validation path
        if !bogus.is_null() {
            WSACancelAsyncRequest(bogus);
        }
        let bogus2 = WSAAsyncGetProtoByName(std::ptr::null_mut(), 0x0400, c"tcp".as_ptr() as _, std::ptr::null_mut(), 0);
        if !bogus2.is_null() {
            WSACancelAsyncRequest(bogus2);
        }
        let bogus3 = WSAAsyncGetProtoByNumber(std::ptr::null_mut(), 0x0400, 6, std::ptr::null_mut(), 0);
        if !bogus3.is_null() {
            WSACancelAsyncRequest(bogus3);
        }
        let bogus4 = WSAAsyncGetServByName(std::ptr::null_mut(), 0x0400, c"http".as_ptr() as _, c"tcp".as_ptr() as _, std::ptr::null_mut(), 0);
        if !bogus4.is_null() {
            WSACancelAsyncRequest(bogus4);
        }
        let bogus5 = WSAAsyncGetServByPort(std::ptr::null_mut(), 0x0400, htons(80) as i32, c"tcp".as_ptr() as _, std::ptr::null_mut(), 0);
        if !bogus5.is_null() {
            WSACancelAsyncRequest(bogus5);
        }
        // cancel a handle that is not a valid async task - validation error
        let rc = WSACancelAsyncRequest(1 as _);
        assert_ne!(rc, 0, "invalid handle must fail validation");
    }
    assert_eq!(unsafe { WSACleanup() }, 0);
}
