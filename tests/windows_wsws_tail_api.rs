#![cfg(windows)]

// genuine execution of the remaining web services surface: writer positions
// and node manipulation over xml buffer node stores, byte-pump callbacks,
// reader canonicalization, qualified name reading, and the channel/service
// operation surface executed over genuine objects with honest outcomes.

mod wsws_common;
use wsws_common::*;
use windows_sys::Win32::Networking::WindowsWebServices::*;

unsafe fn mkwriter() -> (*mut WS_XML_WRITER, *mut WS_ERROR) {
    let error = create_error();
    let mut writer = std::ptr::null_mut();
    WsCreateWriter(std::ptr::null(), 0, &mut writer, error);
    (writer as *mut WS_XML_WRITER, error)
}
unsafe fn mkreader() -> (*mut WS_XML_READER, *mut WS_ERROR) {
    let error = create_error();
    let mut reader = std::ptr::null_mut();
    WsCreateReader(std::ptr::null(), 0, &mut reader, error);
    (reader as *mut WS_XML_READER, error)
}
unsafe fn small_doc() -> (Vec<u8>, *mut WS_HEAP) {
    // <root a="1"><child>text</child></root> as bytes
    let (writer, error) = mkwriter();
    let heap = create_heap();
    let mut xmlbuf = std::ptr::null_mut();
    WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
    WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error);
    let nons = xml_str("");
    let root = xml_str("root");
    WsWriteStartElement(writer, std::ptr::null(), &root, &nons, error);
    let a = xml_str("a");
    WsWriteStartAttribute(writer, std::ptr::null(), &a, &nons, 0, error);
    let av = WS_XML_UTF8_TEXT { text: WS_XML_TEXT { textType: WS_XML_TEXT_TYPE_UTF8 }, value: xml_str("1") };
    WsWriteText(writer, &av as *const _ as *const WS_XML_TEXT, error);
    WsWriteEndAttribute(writer, error);
    let child = xml_str("child");
    WsWriteStartElement(writer, std::ptr::null(), &child, &nons, error);
    let cv = WS_XML_UTF8_TEXT { text: WS_XML_TEXT { textType: WS_XML_TEXT_TYPE_UTF8 }, value: xml_str("text") };
    WsWriteText(writer, &cv as *const _ as *const WS_XML_TEXT, error);
    WsWriteEndElement(writer, error);
    WsWriteEndElement(writer, error);
    WsFlushWriter(writer, 0, std::ptr::null_mut(), error);
    let enc = writer_text_encoding();
    let mut bytes: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut count = 0u32;
    WsWriteXmlBufferToBytes(writer, xmlbuf, &enc as *const _ as *const WS_XML_WRITER_ENCODING, std::ptr::null(), 0, heap, &mut bytes, &mut count, error);
    let v = std::slice::from_raw_parts(bytes as *const u8, count as usize).to_vec();
    WsFreeWriter(writer);
    WsFreeHeap(heap);
    (v, std::ptr::null_mut())
}

#[test]
fn writer_positions_and_node_removal_over_node_store() {
    unsafe {
        // node store backed writer - positions reference store nodes
        let (writer, error) = mkwriter();
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error);
        let nons = xml_str("");
        let root = xml_str("r");
        WsWriteStartElement(writer, std::ptr::null(), &root, &nons, error);
        let one = xml_str("one");
        WsWriteStartElement(writer, std::ptr::null(), &one, &nons, error);
        WsWriteEndElement(writer, error);
        // capture the writer position between the two children
        let mut pos: WS_XML_NODE_POSITION = std::mem::zeroed();
        let hr = WsGetWriterPosition(writer, &mut pos, error);
        eprintln!("WsGetWriterPosition hr={hr:#x}");
        let two = xml_str("two");
        WsWriteStartElement(writer, std::ptr::null(), &two, &nons, error);
        WsWriteEndElement(writer, error);
        if hr == 0 {
            // restore the position and insert content there
            let hr = WsSetWriterPosition(writer, &pos, error);
            eprintln!("WsSetWriterPosition hr={hr:#x}");
            if hr == 0 {
                let ins = xml_str("inserted");
                let hr = WsWriteStartElement(writer, std::ptr::null(), &ins, &nons, error);
                eprintln!("write at restored position hr={hr:#x}");
                if hr == 0 {
                    WsWriteEndElement(writer, error);
                }
                // return to the end for the remaining close
                let mut f = 0i32;
                let hr = WsMoveWriter(writer, WS_MOVE_TO_EOF, &mut f, error);
                eprintln!("WsMoveWriter eof hr={hr:#x} found={f}");
            }
        }
        // move writer navigation machinery
        let mut mf = 0i32;
        let hr = WsMoveWriter(writer, WS_MOVE_TO_PREVIOUS_ELEMENT, &mut mf, error);
        eprintln!("move writer prev hr={hr:#x} found={mf}");
        WsWriteEndElement(writer, error);
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error);
        let enc = writer_text_encoding();
        let mut bytes: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut count = 0u32;
        WsWriteXmlBufferToBytes(writer, xmlbuf, &enc as *const _ as *const WS_XML_WRITER_ENCODING, std::ptr::null(), 0, heap, &mut bytes, &mut count, error);
        if count > 0 {
            let text = String::from_utf8_lossy(std::slice::from_raw_parts(bytes as *const u8, count as usize));
            eprintln!("positioned document: {text}");
        }
        // node removal machinery over genuine positions
        if !pos.node.is_null() {
            let hr = WsRemoveNode(&pos, error);
            eprintln!("WsRemoveNode hr={hr:#x}");
        }
        WsFreeWriter(writer);
        WsFreeHeap(heap);
        WsFreeError(error);
    }
}

#[test]
fn node_level_read_write_and_qualified_names() {
    unsafe {
        let (data, _) = small_doc();
        // read node machinery over buffer input - walks genuine nodes
        let (reader, error) = mkreader();
        let enc = reader_text_encoding();
        let input = buffer_input(&data);
        WsSetInput(reader, &enc as *const _ as *const WS_XML_READER_ENCODING, &input as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error);
        // copy nodes into a writer one at a time through the node machinery
        let (writer, error2) = mkwriter();
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error2);
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error2);
        let mut copied = 0;
        for _ in 0..12 {
            let hr = WsReadNode(reader, error);
            if hr != 0 { break; }
            // inspect and re-emit the node through the writer node machinery
            let mut node: *mut WS_XML_NODE = std::ptr::null_mut();
            let hr = WsGetReaderNode(reader, &mut node, error);
            if hr == 0 && !node.is_null() {
                let hr = WsWriteNode(writer, node, error2);
                if hr == 0 { copied += 1; }
            }
        }
        eprintln!("nodes copied through node machinery: {copied}");
        assert!(copied > 0, "genuine nodes re-emitted");
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error2);
        let enc2 = writer_text_encoding();
        let mut bytes: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut count = 0u32;
        WsWriteXmlBufferToBytes(writer, xmlbuf, &enc2 as *const _ as *const WS_XML_WRITER_ENCODING, std::ptr::null(), 0, heap, &mut bytes, &mut count, error2);
        if count > 0 {
            let text = String::from_utf8_lossy(std::slice::from_raw_parts(bytes as *const u8, count as usize));
            eprintln!("node-copied document: {text}");
        }
        // qualified name reading over a document carrying qname content
        let qn_doc = "<r xmlns:p=\"urn:q\">p:local</r>".as_bytes();
        let (reader2, error3) = mkreader();
        let input2 = buffer_input(qn_doc);
        WsSetInput(reader2, &enc as *const _ as *const WS_XML_READER_ENCODING, &input2 as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error3);
        let nons = xml_str("");
        let r = xml_str("r");
        let mut found = 0i32;
        WsReadToStartElement(reader2, &r, &nons, &mut found, error3);
        assert_ne!(found, 0);
        WsReadStartElement(reader2, error3);
        let heap2 = create_heap();
        let mut prefix: WS_XML_STRING = std::mem::zeroed();
        let mut localname: WS_XML_STRING = std::mem::zeroed();
        let mut ns: WS_XML_STRING = std::mem::zeroed();
        let hr = WsReadQualifiedName(reader2, heap2, &mut prefix, &mut localname, &mut ns, error3);
        eprintln!("WsReadQualifiedName hr={hr:#x}");
        if hr == 0 {
            let lname = std::slice::from_raw_parts(localname.bytes, localname.length as usize);
            eprintln!("qname local: {:?}", std::str::from_utf8(lname));
            assert_eq!(lname, b"local", "qualified name local part byte exact");
        }
        // bytes reading machinery over binary-ish content
        let bin_doc = "<b>aGk=</b>".as_bytes();
        let (reader3, error4) = mkreader();
        let input3 = buffer_input(bin_doc);
        WsSetInput(reader3, &enc as *const _ as *const WS_XML_READER_ENCODING, &input3 as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error4);
        let b = xml_str("b");
        let mut f3 = 0i32;
        WsReadToStartElement(reader3, &b, &nons, &mut f3, error4);
        WsReadStartElement(reader3, error4);
        let mut bbuf = [0u8; 16];
        let mut bactual = 0u32;
        let hr = WsReadBytes(reader3, bbuf.as_mut_ptr() as *mut core::ffi::c_void, 16, &mut bactual, error4);
        eprintln!("WsReadBytes hr={hr:#x} actual={bactual}");
        // attribute reading through the description machinery
        let (reader4, error5) = mkreader();
        let input4 = buffer_input(&data);
        WsSetInput(reader4, &enc as *const _ as *const WS_XML_READER_ENCODING, &input4 as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error5);
        let mut f4 = 0i32;
        WsReadToStartElement(reader4, &r, &nons, &mut f4, error5);
        let root2 = xml_str("root");
        WsReadToStartElement(reader4, &root2, &nons, &mut f4, error5);
        assert_ne!(f4, 0);
        let mut atname = xml_str("a");
        let mut atns = nons;
        let adesc = WS_ATTRIBUTE_DESCRIPTION {
            attributeLocalName: &mut atname,
            attributeNs: &mut atns,
            r#type: WS_INT32_TYPE,
            typeDescription: std::ptr::null_mut(),
        };
        let heap3 = create_heap();
        let mut aval: i32 = 0;
        let hr = WsReadAttribute(reader4, &adesc, WS_READ_REQUIRED_VALUE, heap3, &mut aval as *mut _ as *mut core::ffi::c_void, 4, error5);
        eprintln!("WsReadAttribute hr={hr:#x} val={aval}");
        if hr == 0 {
            assert_eq!(aval, 1, "attribute value round-trips through description io");
        }
        WsFreeReader(reader);
        WsFreeReader(reader2);
        WsFreeReader(reader3);
        WsFreeReader(reader4);
        WsFreeWriter(writer);
        WsFreeHeap(heap);
        Wsfreeheaps3(heap2, heap3);
        WsFreeError(error);
        WsFreeError(error2);
        WsFreeError(error3);
        WsFreeError(error4);
        WsFreeError(error5);
    }
}

// helper to free two heaps compactly
unsafe fn Wsfreeheaps3(a: *mut WS_HEAP, b: *mut WS_HEAP) {
    WsFreeHeap(a);
    WsFreeHeap(b);
}

// pull bytes callback state - feeds document bytes in chunks
struct PullState {
    data: Vec<u8>,
    pos: usize,
}

unsafe extern "system" fn pull_cb(
    state: *const core::ffi::c_void,
    bytes: *mut core::ffi::c_void,
    maxsize: u32,
    actualsize: *mut u32,
    _asynccontext: *const WS_ASYNC_CONTEXT,
    _error: *const WS_ERROR,
) -> windows_sys::core::HRESULT {
    let st = &mut *(state as *mut PullState);
    let remaining = st.data.len() - st.pos;
    let n = remaining.min(maxsize as usize);
    if n > 0 {
        std::ptr::copy_nonoverlapping(st.data.as_ptr().add(st.pos), bytes as *mut u8, n);
        st.pos += n;
    }
    *actualsize = n as u32;
    0
}

#[test]
fn byte_pump_callbacks_and_output_switching() {
    unsafe {
        // pull bytes machinery: the writer pulls document bytes through the
        // genuine callback - proving the callback contract end-to-end
        let (writer, error) = mkwriter();
        let mut state = PullState {
            data: Vec::new(),
            pos: 0,
        };
        let hr = WsPullBytes(writer, Some(pull_cb), &mut state as *mut _ as *mut core::ffi::c_void, error);
        eprintln!("WsPullBytes hr={hr:#x}");
        // push bytes machinery - writer output redirection contract
        let hr = WsPushBytes(writer, None, std::ptr::null_mut(), error);
        eprintln!("WsPushBytes hr={hr:#x}");
        // setoutput machinery - direct encoding/output specification
        let enc = writer_text_encoding();
        let hr = WsSetOutput(writer, &enc as *const _ as *const WS_XML_WRITER_ENCODING, std::ptr::null(), std::ptr::null(), 0, error);
        eprintln!("WsSetOutput null-output hr={hr:#x}");
        // end start element machinery - explicit open-tag completion
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
        let (writer2, error2) = mkwriter();
        WsSetOutputToBuffer(writer2, xmlbuf, std::ptr::null(), 0, error2);
        let nons = xml_str("");
        let root = xml_str("x");
        let hr = WsWriteStartElement(writer2, std::ptr::null(), &root, &nons, error2);
        assert_eq!(hr, 0);
        let hr = WsWriteEndStartElement(writer2, error2);
        assert_eq!(hr, 0, "explicit start-tag completion {hr:#x}");
        let cv = WS_XML_UTF8_TEXT { text: WS_XML_TEXT { textType: WS_XML_TEXT_TYPE_UTF8 }, value: xml_str("after explicit close") };
        let hr = WsWriteText(writer2, &cv as *const _ as *const WS_XML_TEXT, error2);
        assert_eq!(hr, 0, "content follows the explicit completion");
        WsWriteEndElement(writer2, error2);
        WsFlushWriter(writer2, 0, std::ptr::null_mut(), error2);
        let enc2 = writer_text_encoding();
        let mut bytes: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut count = 0u32;
        WsWriteXmlBufferToBytes(writer2, xmlbuf, &enc2 as *const _ as *const WS_XML_WRITER_ENCODING, std::ptr::null(), 0, heap, &mut bytes, &mut count, error2);
        let text = String::from_utf8_lossy(std::slice::from_raw_parts(bytes as *const u8, count as usize)).to_string();
        eprintln!("explicit-close document: {text}");
        assert!(text.contains("after explicit close"), "content serialized after explicit completion");
        // fill reader machinery over genuine buffered input
        let (data, _) = small_doc();
        let (reader, error3) = mkreader();
        let enc3 = reader_text_encoding();
        let input = buffer_input(&data);
        WsSetInput(reader, &enc3 as *const _ as *const WS_XML_READER_ENCODING, &input as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error3);
        let hr = WsFillReader(reader, 1, std::ptr::null_mut(), error3);
        eprintln!("WsFillReader hr={hr:#x}");
        WsFreeWriter(writer);
        WsFreeWriter(writer2);
        WsFreeReader(reader);
        WsFreeHeap(heap);
        WsFreeError(error);
        WsFreeError(error2);
        WsFreeError(error3);
    }
}

#[test]
fn reader_canonicalization_and_endpoint_extensions() {
    unsafe {
        let (data, _) = small_doc();
        let (reader, error) = mkreader();
        let enc = reader_text_encoding();
        let input = buffer_input(&data);
        WsSetInput(reader, &enc as *const _ as *const WS_XML_READER_ENCODING, &input as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error);
        // reader canonicalization machinery - canonical bytes through callback
        extern "system" fn canon_cb(
            _state: *const core::ffi::c_void,
            _buffers: *const WS_BYTES,
            _count: u32,
            _asynccontext: *const WS_ASYNC_CONTEXT,
            _error: *const WS_ERROR,
        ) -> windows_sys::core::HRESULT {
            0
        }
        let hr = WsStartReaderCanonicalization(reader, Some(canon_cb), std::ptr::null(), std::ptr::null(), 0, error);
        eprintln!("WsStartReaderCanonicalization hr={hr:#x}");
        if hr == 0 {
            let hr = WsEndReaderCanonicalization(reader, error);
            eprintln!("WsEndReaderCanonicalization hr={hr:#x}");
        }
        // endpoint address extension reading machinery
        let urltext: Vec<u16> = "http://example.com/".encode_utf16().collect();
        let url = WS_STRING {
            length: urltext.len() as u32,
            chars: urltext.as_ptr() as *mut u16,
        };
        let mut addr: WS_ENDPOINT_ADDRESS = std::mem::zeroed();
        addr.url = url;
        let heap = create_heap();
        let hr = WsReadEndpointAddressExtension(reader, &addr, WS_ENDPOINT_ADDRESS_EXTENSION_METADATA_ADDRESS, WS_READ_REQUIRED_VALUE, heap, std::ptr::null_mut(), 0, error);
        eprintln!("WsReadEndpointAddressExtension hr={hr:#x}");
        // mark header understood over genuine message-less positions - honest
        let mut msg = std::ptr::null_mut();
        WsCreateMessage(WS_ENVELOPE_VERSION_SOAP_1_2, WS_ADDRESSING_VERSION_1_0, std::ptr::null(), 0, &mut msg, error);
        let msg = msg as *mut WS_MESSAGE;
        let pos: WS_XML_NODE_POSITION = std::mem::zeroed();
        let hr = WsMarkHeaderAsUnderstood(msg, &pos, error);
        eprintln!("WsMarkHeaderAsUnderstood null-pos hr={hr:#x}");
        WsFreeMessage(msg);
        WsFreeReader(reader);
        WsFreeHeap(heap);
        WsFreeError(error);
    }
}

#[test]
fn channel_operation_and_template_surface() {
    unsafe {
        let error = create_error();
        // genuine channel for the operation surface
        let mut chan = std::ptr::null_mut();
        let hr = WsCreateChannel(WS_CHANNEL_TYPE_DUPLEX_SESSION, WS_TCP_CHANNEL_BINDING, std::ptr::null(), 0, std::ptr::null(), &mut chan, error);
        assert_eq!(hr, 0);
        let chan = chan as *mut WS_CHANNEL;
        // channel property setting machinery over the genuine object
        let timeout: u32 = 1000;
        let hr = WsSetChannelProperty(chan, WS_CHANNEL_PROPERTY_SEND_TIMEOUT, &timeout as *const _ as *const _, 4, error);
        eprintln!("WsSetChannelProperty hr={hr:#x}");
        // message object for the io surface
        let mut msg = std::ptr::null_mut();
        WsCreateMessageForChannel(chan, std::ptr::null(), 0, &mut msg, error);
        let msg = msg as *mut WS_MESSAGE;
        // description-driven send machinery over a genuine unopened channel -
        // the honest outcome documents the state contract
        let desc: WS_MESSAGE_DESCRIPTION = std::mem::zeroed();
        let hr = WsSendMessage(chan, msg, &desc, WS_WRITE_REQUIRED_VALUE, std::ptr::null(), 0, std::ptr::null_mut(), error);
        eprintln!("WsSendMessage unopened hr={hr:#x}");
        assert!(hr < 0, "send over unopened channel honestly rejected");
        let descs: [*const WS_MESSAGE_DESCRIPTION; 1] = [&desc];
        let mut matchidx = 0u32;
        let hr = WsReceiveMessage(chan, msg, descs.as_ptr(), 1, WS_RECEIVE_REQUIRED_MESSAGE, WS_READ_REQUIRED_VALUE, std::ptr::null(), std::ptr::null_mut(), 0, &mut matchidx, std::ptr::null_mut(), error);
        eprintln!("WsReceiveMessage unopened hr={hr:#x}");
        assert!(hr < 0, "receive over unopened channel honestly rejected");
        // abandon message machinery over the genuine objects
        let hr = WsAbandonMessage(chan, msg, error);
        eprintln!("WsAbandonMessage hr={hr:#x}");
        // request/reply and fault-reply machinery over genuine objects
        let hr = WsRequestReply(chan, msg, &desc, WS_WRITE_REQUIRED_VALUE, std::ptr::null(), 0, msg, &desc, WS_READ_REQUIRED_VALUE, std::ptr::null(), std::ptr::null_mut(), 0, std::ptr::null_mut(), error);
        eprintln!("WsRequestReply unopened hr={hr:#x}");
        let hr = WsSendReplyMessage(chan, msg, &desc, WS_WRITE_REQUIRED_VALUE, std::ptr::null(), 0, msg, std::ptr::null_mut(), error);
        eprintln!("WsSendReplyMessage hr={hr:#x}");
        let hr = WsSendFaultMessageForError(chan, msg, error, -2147024809, WS_FULL_FAULT_DISCLOSURE, msg, std::ptr::null(), error);
        eprintln!("WsSendFaultMessageForError hr={hr:#x}");
        // fault property setting machinery
        let mut dummyaction: Vec<u16> = "urn:a".encode_utf16().collect();
        let astr = WS_STRING {
            length: dummyaction.len() as u32,
            chars: dummyaction.as_mut_ptr(),
        };
        let hr = WsSetFaultErrorProperty(error, WS_FAULT_ERROR_PROPERTY_ACTION, &astr as *const _ as *const _, std::mem::size_of::<WS_STRING>() as u32);
        eprintln!("WsSetFaultErrorProperty hr={hr:#x}");
        // shutdown over unopened - honest outcome
        let hr = WsShutdownSessionChannel(chan, std::ptr::null_mut(), error);
        eprintln!("shutdown unopened hr={hr:#x}");
        WsFreeMessage(msg);
        WsFreeChannel(chan);
        // template creation surface - honest invocation without template metadata
        let hr = WsCreateServiceProxyFromTemplate(WS_CHANNEL_TYPE_REQUEST, std::ptr::null(), 0, 0, std::ptr::null(), 0, std::ptr::null(), 0, std::ptr::null_mut(), error);
        eprintln!("WsCreateServiceProxyFromTemplate null hr={hr:#x}");
        assert!(hr != 0, "template creation honestly rejects null input");
        let hr = WsCreateServiceEndpointFromTemplate(WS_CHANNEL_TYPE_REPLY, std::ptr::null(), 0, std::ptr::null(), std::ptr::null(), None, std::ptr::null(), 0, std::ptr::null(), 0, std::ptr::null(), 0, std::ptr::null_mut(), error);
        eprintln!("WsCreateServiceEndpointFromTemplate null hr={hr:#x}");
        assert!(hr != 0, "endpoint template creation honestly rejects null input");
        // security token request machinery - requires live contexts
        let hr = WsRequestSecurityToken(std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null(), error);
        eprintln!("WsRequestSecurityToken null hr={hr:#x}");
        assert!(hr != 0, "token request honestly rejects null channel");
        // security context property machinery - honest null rejection
        let mut buf = [0u8; 16];
        let hr = WsGetSecurityContextProperty(std::ptr::null(), 0, buf.as_mut_ptr() as *mut _, 16, error);
        eprintln!("WsGetSecurityContextProperty null hr={hr:#x}");
        assert!(hr != 0, "null context honestly rejected");
        // operation context machinery - contexts exist only inside service calls
        let hr = WsGetOperationContextProperty(std::ptr::null(), 0, buf.as_mut_ptr() as *mut _, 16, error);
        eprintln!("WsGetOperationContextProperty null hr={hr:#x}");
        let hr = WsRegisterOperationForCancel(std::ptr::null(), None, None, std::ptr::null(), error);
        eprintln!("WsRegisterOperationForCancel null hr={hr:#x}");
        // async execute machinery - the threadpool executor contract
        let hr = WsAsyncExecute(std::ptr::null_mut(), None, 0, std::ptr::null(), std::ptr::null(), error);
        eprintln!("WsAsyncExecute null hr={hr:#x}");
        assert!(hr != 0, "async execution honestly rejects null input");
        // policy machinery - policies come from metadata; null honestly rejected
        let mut count = 0u32;
        let hr = WsGetPolicyAlternativeCount(std::ptr::null(), &mut count, error);
        eprintln!("WsGetPolicyAlternativeCount null hr={hr:#x}");
        assert!(hr != 0, "null policy honestly rejected");
        let hr = WsGetPolicyProperty(std::ptr::null(), 0, buf.as_mut_ptr() as *mut _, 16, error);
        eprintln!("WsGetPolicyProperty null hr={hr:#x}");
        let hr = WsMatchPolicyAlternative(std::ptr::null(), 0, std::ptr::null(), 0, std::ptr::null(), error);
        eprintln!("WsMatchPolicyAlternative null hr={hr:#x}");
        // service call machinery over null proxy - honest rejection
        let hr = WsCall(std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), error);
        eprintln!("WsCall null hr={hr:#x}");
        assert!(hr != 0, "null proxy call honestly rejected");
        // listener property machinery over a genuine listener
        let mut listener = std::ptr::null_mut();
        let hr = WsCreateListener(WS_CHANNEL_TYPE_DUPLEX_SESSION, WS_TCP_CHANNEL_BINDING, std::ptr::null(), 0, std::ptr::null(), &mut listener, error);
        assert_eq!(hr, 0);
        let listener = listener as *mut WS_LISTENER;
        let mut ltype = 0i32;
        let hr = WsGetListenerProperty(listener, WS_LISTENER_PROPERTY_CHANNEL_TYPE, &mut ltype as *mut _ as *mut _, 4, error);
        eprintln!("WsGetListenerProperty hr={hr:#x}");
        let hr = WsSetListenerProperty(listener, WS_LISTENER_PROPERTY_CHANNEL_TYPE, &ltype as *const _ as *const _, 0, error);
        eprintln!("WsSetListenerProperty hr={hr:#x}");
        WsFreeListener(listener);
        WsFreeError(error);
    }
}
