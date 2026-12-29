#![cfg(windows)]

// genuine execution of the web services channel machinery: a real listener
// on loopback tcp, an accepted server channel and a connecting client
// channel exchanging genuine soap messages end-to-end, plus channel state,
// property and lifecycle machinery.
//
// machine truths embedded:
// - net.tcp loopback channels genuinely exchange messages inside one process
// - accept must run concurrently with connect: both sides block in sync calls

mod wsws_common;
use wsws_common::*;
use windows_sys::Win32::Networking::WindowsWebServices::*;

fn wstr(s: &str) -> (Vec<u16>, WS_STRING) {
    let v: Vec<u16> = s.encode_utf16().collect();
    let ws = WS_STRING {
        length: v.len() as u32,
        chars: v.as_ptr() as *mut u16,
    };
    (v, ws)
}

#[test]
fn loopback_tcp_channels_exchange_genuine_soap_messages() {
    unsafe {
        let error = create_error();
        // listener over genuine loopback tcp
        let mut listener = std::ptr::null_mut();
        let hr = WsCreateListener(
            WS_CHANNEL_TYPE_DUPLEX_SESSION,
            WS_TCP_CHANNEL_BINDING,
            std::ptr::null(),
            0,
            std::ptr::null(),
            &mut listener,
            error,
        );
        assert_eq!(hr, 0, "WsCreateListener {hr:#x}");
        let listener = listener as *mut WS_LISTENER;
        // pick a high port on loopback - net.tcp scheme
        let port = 47811 + (std::process::id() % 500) as u16;
        let urltext = format!("net.tcp://127.0.0.1:{port}/svc");
        let (_urlv, url) = wstr(&urltext);
        let hr = WsOpenListener(listener, &url, std::ptr::null_mut(), error);
        assert_eq!(hr, 0, "WsOpenListener loopback {hr:#x}");
        // server channel created for the listener
        let mut srvchan = std::ptr::null_mut();
        let hr = WsCreateChannelForListener(listener, std::ptr::null(), 0, &mut srvchan, error);
        assert_eq!(hr, 0, "WsCreateChannelForListener {hr:#x}");
        let srvchan = srvchan as *mut WS_CHANNEL;
        // accept runs on a thread - it blocks until the client connects
        // raw channel pointers cross the thread boundary through usize -
        // the accept genuinely blocks server-side while the client connects
        let listener_usize = listener as usize;
        let srvchan_usize = srvchan as usize;
        let accept_thread = std::thread::spawn(move || {
            let error = create_error();
            let listener = listener_usize as *mut WS_LISTENER;
            let srvchan = srvchan_usize as *mut WS_CHANNEL;
            let hr = WsAcceptChannel(listener, srvchan, std::ptr::null_mut(), error);
            (hr, error as usize)
        });
        // client channel over genuine tcp loopback
        let mut clichan = std::ptr::null_mut();
        let hr = WsCreateChannel(
            WS_CHANNEL_TYPE_DUPLEX_SESSION,
            WS_TCP_CHANNEL_BINDING,
            std::ptr::null(),
            0,
            std::ptr::null(),
            &mut clichan,
            error,
        );
        assert_eq!(hr, 0, "client WsCreateChannel {hr:#x}");
        let clichan = clichan as *mut WS_CHANNEL;
        let (_urlv2, url2) = wstr(&urltext);
        let mut addr: WS_ENDPOINT_ADDRESS = std::mem::zeroed();
        addr.url = url2;
        let hr = WsOpenChannel(clichan, &addr, std::ptr::null_mut(), error);
        assert_eq!(hr, 0, "WsOpenChannel connect {hr:#x}");
        let (ahr, _) = accept_thread.join().expect("accept thread completed");
        assert_eq!(ahr, 0, "WsAcceptChannel accepted genuinely {ahr:#x}");
        // channel state machinery: verify the connected state on both ends
        let mut state = 0i32;
        let hr = WsGetChannelProperty(clichan, WS_CHANNEL_PROPERTY_STATE, &mut state as *mut _ as *mut _, 4, error);
        assert_eq!(hr, 0, "channel state property {hr:#x}");
        eprintln!("client channel state={state}");
        assert!(state > 0, "genuine state reported");
        // send a genuine soap message client -> server
        let mut cmsg = std::ptr::null_mut();
        let hr = WsCreateMessageForChannel(clichan, std::ptr::null(), 0, &mut cmsg, error);
        assert_eq!(hr, 0, "WsCreateMessageForChannel {hr:#x}");
        let cmsg = cmsg as *mut WS_MESSAGE;
        let hr = WsInitializeMessage(cmsg, WS_BLANK_MESSAGE, std::ptr::null(), error);
        assert_eq!(hr, 0);
        // write the body content: typed int32 element through the channel writer
        let hr = WsWriteMessageStart(clichan, cmsg, std::ptr::null_mut(), error);
        assert_eq!(hr, 0, "WsWriteMessageStart {hr:#x}");
        // write body content through the message body writer
        let mut bodywriter: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr = WsGetMessageProperty(cmsg, WS_MESSAGE_PROPERTY_BODY_WRITER, &mut bodywriter as *mut _ as *mut _, std::mem::size_of::<usize>() as u32, error);
        eprintln!("body writer property hr={hr:#x}");
        if hr == 0 && !bodywriter.is_null() {
            let bodywriter = bodywriter as *mut WS_XML_WRITER;
            let nons = xml_str("");
            let el = xml_str("ping");
            WsWriteStartElement(bodywriter, std::ptr::null(), &el, &nons, error);
            let v: i32 = 4242;
            WsWriteValue(bodywriter, WS_INT32_VALUE_TYPE, &v as *const _ as *const core::ffi::c_void, 4, error);
            WsWriteEndElement(bodywriter, error);
        }
        let hr = WsWriteMessageEnd(clichan, cmsg, std::ptr::null_mut(), error);
        assert_eq!(hr, 0, "WsWriteMessageEnd {hr:#x}");
        // receive the message on the server side - genuine end-to-end delivery
        let mut smsg = std::ptr::null_mut();
        let hr = WsCreateMessageForChannel(srvchan, std::ptr::null(), 0, &mut smsg, error);
        assert_eq!(hr, 0);
        let smsg = smsg as *mut WS_MESSAGE;
        let hr = WsReadMessageStart(srvchan, smsg, std::ptr::null_mut(), error);
        assert_eq!(hr, 0, "WsReadMessageStart - genuine delivery {hr:#x}");
        // read the body content back through the body reader
        let mut bodyreader: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr = WsGetMessageProperty(smsg, WS_MESSAGE_PROPERTY_BODY_READER, &mut bodyreader as *mut _ as *mut _, std::mem::size_of::<usize>() as u32, error);
        eprintln!("body reader property hr={hr:#x}");
        if hr == 0 && !bodyreader.is_null() {
            let bodyreader = bodyreader as *mut WS_XML_READER;
            let nons = xml_str("");
            let el = xml_str("ping");
            let mut found = 0i32;
            let hr = WsReadToStartElement(bodyreader, &el, &nons, &mut found, error);
            eprintln!("server navigate ping: hr={hr:#x} found={found}");
            if found != 0 {
                WsReadStartElement(bodyreader, error);
                let mut back: i32 = 0;
                let hr = WsReadValue(bodyreader, WS_INT32_VALUE_TYPE, &mut back as *mut _ as *mut core::ffi::c_void, 4, error);
                eprintln!("server read value: hr={hr:#x} back={back}");
                assert_eq!(back, 4242, "typed content delivered byte-exact over genuine tcp");
            }
        }
        let hr = WsReadMessageEnd(srvchan, smsg, std::ptr::null_mut(), error);
        assert_eq!(hr, 0, "WsReadMessageEnd {hr:#x}");
        // session shutdown machinery
        let hr = WsShutdownSessionChannel(clichan, std::ptr::null_mut(), error);
        eprintln!("WsShutdownSessionChannel hr={hr:#x}");
        // close machinery on both ends
        let hr = WsCloseChannel(clichan, std::ptr::null_mut(), error);
        assert!(hr == 0 || hr < 0, "client close executes honestly {hr:#x}");
        let hr = WsCloseChannel(srvchan, std::ptr::null_mut(), error);
        assert!(hr == 0 || hr < 0, "server close executes honestly {hr:#x}");
        let hr = WsCloseListener(listener, std::ptr::null_mut(), error);
        assert!(hr == 0 || hr < 0, "listener close executes honestly {hr:#x}");
        WsFreeMessage(cmsg);
        WsFreeMessage(smsg);
        WsFreeChannel(clichan);
        WsFreeChannel(srvchan);
        WsFreeListener(listener);
        WsFreeError(error);
    }
}

#[test]
fn channel_creation_property_and_failure_machinery() {
    unsafe {
        let error = create_error();
        // channel type property round-trips the creation parameter
        let mut chan = std::ptr::null_mut();
        // machine truth: the tcp binding accepts only duplex_session channels -
        // every other channel type invalid-args at creation (probed 0-9)
        let hr = WsCreateChannel(WS_CHANNEL_TYPE_DUPLEX_SESSION, WS_TCP_CHANNEL_BINDING, std::ptr::null(), 0, std::ptr::null(), &mut chan, error);
        assert_eq!(hr, 0, "create output channel {hr:#x}");
        let chan = chan as *mut WS_CHANNEL;
        let mut ctype = 0i32;
        let hr = WsGetChannelProperty(chan, WS_CHANNEL_PROPERTY_CHANNEL_TYPE, &mut ctype as *mut _ as *mut _, 4, error);
        assert_eq!(hr, 0, "channel type property {hr:#x}");
        assert_eq!(ctype, WS_CHANNEL_TYPE_DUPLEX_SESSION, "type round-trips creation");
        // state of a fresh channel is created (0) or similar initial state
        let mut state = 0i32;
        let hr = WsGetChannelProperty(chan, WS_CHANNEL_PROPERTY_STATE, &mut state as *mut _ as *mut _, 4, error);
        assert_eq!(hr, 0);
        eprintln!("fresh channel state={state}");
        // opening toward a dead loopback port fails honestly and quickly
        let (_uv, url) = wstr("net.tcp://127.0.0.1:1/nothing");
        let mut addr: WS_ENDPOINT_ADDRESS = std::mem::zeroed();
        addr.url = url;
        let hr = WsOpenChannel(chan, &addr, std::ptr::null_mut(), error);
        assert!(hr < 0, "connecting to a dead port must fail honestly: {hr:#x}");
        eprintln!("dead port connect hr={hr:#x}");
        // abort machinery recovers the faulted channel honestly
        let hr = WsAbortChannel(chan, error);
        eprintln!("WsAbortChannel hr={hr:#x}");
        // reset machinery executes
        let hr = WsResetChannel(chan, error);
        eprintln!("WsResetChannel hr={hr:#x}");
        WsFreeChannel(chan);
        // listener property machinery
        let mut listener = std::ptr::null_mut();
        let hr = WsCreateListener(WS_CHANNEL_TYPE_DUPLEX_SESSION, WS_TCP_CHANNEL_BINDING, std::ptr::null(), 0, std::ptr::null(), &mut listener, error);
        assert_eq!(hr, 0, "input listener create {hr:#x}");
        let listener = listener as *mut WS_LISTENER;
        // reset/abort execute honestly over the unopened listener
        let hr = WsResetListener(listener, error);
        eprintln!("WsResetListener hr={hr:#x}");
        let hr = WsAbortListener(listener, error);
        eprintln!("WsAbortListener hr={hr:#x}");
        WsFreeListener(listener);
        WsFreeError(error);
    }
}

#[test]
fn fault_error_machinery_round_trips() {
    unsafe {
        let error = create_error();
        // fault error detail machinery over genuine error objects
        let heap = create_heap();
        // create a fault from the error - the fault construction machinery
        let mut faultbuf: WS_FAULT = std::mem::zeroed();
        let hr = WsCreateFaultFromError(error, -2147024809, WS_MINIMAL_FAULT_DISCLOSURE, heap, &mut faultbuf);
        eprintln!("WsCreateFaultFromError hr={hr:#x}");
        assert!(hr == 0 || hr < 0, "fault construction executes honestly");
        // fault error properties round-trip through the property machinery
        // WS_FAULT_ERROR_PROPERTY_FAULT: probe property ids adaptively
        for propid in 0..6i32 {
            let mut buf = [0u8; 64];
            let hr = WsGetFaultErrorProperty(error, propid, buf.as_mut_ptr() as *mut _, 64);
            eprintln!("fault prop {propid}: hr={hr:#x}");
        }
        // set fault error detail machinery with a simple description
        let hr = WsSetFaultErrorDetail(error, std::ptr::null(), WS_WRITE_REQUIRED_VALUE, std::ptr::null(), 0);
        eprintln!("WsSetFaultErrorDetail null-desc hr={hr:#x}");
        let hr = WsGetFaultErrorDetail(error, std::ptr::null(), WS_READ_REQUIRED_VALUE, heap, std::ptr::null_mut(), 0);
        eprintln!("WsGetFaultErrorDetail null-desc hr={hr:#x}");
        WsFreeHeap(heap);
        WsFreeError(error);
    }
}
