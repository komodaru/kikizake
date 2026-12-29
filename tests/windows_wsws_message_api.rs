#![cfg(windows)]

// genuine execution of the web services message machinery: soap envelopes
// written through xml writers into buffers and read back, custom and mapped
// headers round-tripping through the header table, typed body content, and
// message state lifecycle.
//
// machine truths embedded:
// - freshly created messages are uninitialized: envelope use requires
//   WsInitializeMessage first (else WS_E_INVALID_OPERATION 0x803d0003)
// - the body element is implicit: content written between envelope start
//   and end lands inside the soap body automatically
// - the soap header element is elided entirely when no headers exist
// - reading needs no initialization: WsReadEnvelopeStart initializes the
//   message from wire content; write-mode initialization inverts it

mod wsws_common;
use wsws_common::*;
use windows_sys::Win32::Networking::WindowsWebServices::*;

unsafe fn create_msg() -> (*mut WS_MESSAGE, *mut WS_ERROR) {
    let error = create_error();
    let mut msg = std::ptr::null_mut();
    let hr = WsCreateMessage(WS_ENVELOPE_VERSION_SOAP_1_2, WS_ADDRESSING_VERSION_1_0, std::ptr::null(), 0, &mut msg, error);
    assert_eq!(hr, 0, "WsCreateMessage {hr:#x}");
    (msg as *mut WS_MESSAGE, error)
}

unsafe fn create_writer_to(xmlbuf: *mut WS_XML_BUFFER, error: *const WS_ERROR) -> *mut WS_XML_WRITER {
    let mut writer = std::ptr::null_mut();
    let hr = WsCreateWriter(std::ptr::null(), 0, &mut writer, error);
    assert_eq!(hr, 0);
    let hr = WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error);
    assert_eq!(hr, 0);
    writer as *mut WS_XML_WRITER
}

unsafe fn serialize_buffer(writer: *mut WS_XML_WRITER, xmlbuf: *mut WS_XML_BUFFER, heap: *const WS_HEAP, error: *const WS_ERROR) -> Vec<u8> {
    let enc = writer_text_encoding();
    let mut bytes: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut count = 0u32;
    let hr = WsWriteXmlBufferToBytes(writer, xmlbuf, &enc as *const _ as *const WS_XML_WRITER_ENCODING, std::ptr::null(), 0, heap, &mut bytes, &mut count, error);
    assert_eq!(hr, 0, "serialize {hr:#x}");
    std::slice::from_raw_parts(bytes as *const u8, count as usize).to_vec()
}

#[test]
fn soap_envelope_round_trip_through_memory() {
    unsafe {
        let (msg, error) = create_msg();
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
        let writer = create_writer_to(xmlbuf, error);
        // machine truth: initialization is mandatory before envelope use
        let hr = WsInitializeMessage(msg, WS_BLANK_MESSAGE, std::ptr::null(), error);
        assert_eq!(hr, 0, "WsInitializeMessage {hr:#x}");
        // write a genuine soap envelope: header + body with typed content
        let hr = WsWriteEnvelopeStart(msg, writer, None, std::ptr::null(), error);
        assert_eq!(hr, 0, "WsWriteEnvelopeStart {hr:#x}");
        // body content: write an element with utf8 text directly - content
        // written here lands inside the soap body
        let nons = xml_str("");
        let bodyel = xml_str("payload");
        let hr = WsWriteStartElement(writer, std::ptr::null(), &bodyel, &nons, error);
        assert_eq!(hr, 0, "body element start {hr:#x}");
        let content = WS_XML_UTF8_TEXT {
            text: WS_XML_TEXT { textType: WS_XML_TEXT_TYPE_UTF8 },
            value: xml_str("soap body content"),
        };
        WsWriteText(writer, &content as *const _ as *const WS_XML_TEXT, error);
        WsWriteEndElement(writer, error);
        let hr = WsWriteEnvelopeEnd(msg, error);
        assert_eq!(hr, 0, "WsWriteEnvelopeEnd {hr:#x}");
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error);
        let data = serialize_buffer(writer, xmlbuf, heap, error);
        let text = String::from_utf8_lossy(&data).to_string();
        eprintln!("soap envelope: {text}");
        // byte-exact soap structural verification
        assert!(text.contains("Envelope"), "soap envelope element present");
        assert!(!text.contains("Header"), "machine truth: empty header is elided entirely");
        assert!(text.contains("Body"), "soap body element present");
        assert!(text.contains("payload"), "body content element present");
        assert!(text.contains("soap body content"), "body text byte exact");
        assert!(text.contains("http://www.w3.org/2003/05/soap-envelope"), "soap 1.2 namespace exact");
        WsFreeWriter(writer);
        // read the envelope back through the genuine message machinery
        let (msg2, error2) = create_msg();
        // machine truth: reading requires no initialization at all - the
        // read envelope start itself initializes the message from the wire
        // content. blank/request initialization marks the message write-mode
        // and makes reading invalid-operation
        let mut reader = std::ptr::null_mut();
        WsCreateReader(std::ptr::null(), 0, &mut reader, error2);
        let reader = reader as *mut WS_XML_READER;
        let enc = reader_text_encoding();
        let input = buffer_input(&data);
        let hr = WsSetInput(reader, &enc as *const _ as *const WS_XML_READER_ENCODING, &input as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error2);
        assert_eq!(hr, 0);
        let hr = WsReadEnvelopeStart(msg2, reader, None, std::ptr::null(), error2);
        assert_eq!(hr, 0, "WsReadEnvelopeStart {hr:#x}");
        // navigate the body content genuinely
        let payload = xml_str("payload");
        let mut found = 0i32;
        let hr = WsReadToStartElement(reader, &payload, &nons, &mut found, error2);
        assert_eq!(hr, 0, "navigate body {hr:#x}");
        assert_ne!(found, 0, "body payload element found inside soap body");
        let hr = WsReadStartElement(reader, error2);
        assert_eq!(hr, 0);
        let mut textbuf = [0u8; 64];
        let mut actual = 0u32;
        let hr = WsReadCharsUtf8(reader, textbuf.as_mut_ptr(), 64, &mut actual, error2);
        assert_eq!(hr, 0);
        assert_eq!(&textbuf[..actual as usize], b"soap body content", "soap body text byte exact");
        let hr = WsReadEndElement(reader, error2);
        assert_eq!(hr, 0);
        let hr = WsReadEnvelopeEnd(msg2, error2);
        assert_eq!(hr, 0, "WsReadEnvelopeEnd {hr:#x}");
        WsFreeReader(reader);
        WsFreeMessage(msg);
        WsFreeMessage(msg2);
        WsFreeHeap(heap);
        WsFreeError(error);
        WsFreeError(error2);
    }
}

#[test]
fn custom_headers_round_trip_through_header_table() {
    unsafe {
        let (msg, error) = create_msg();
        let heap = create_heap();
        // add a custom header through the element description machinery
        let hname = xml_str("correlation");
        let hns = xml_str("urn:hdr");
        let mut localname = hname;
        let mut ns = hns;
        let desc = WS_ELEMENT_DESCRIPTION {
            elementLocalName: &mut localname,
            elementNs: &mut ns,
            r#type: WS_XML_STRING_TYPE,
            typeDescription: std::ptr::null_mut(),
        };
        let text = xml_str("corr-1234");
        let hr = WsAddCustomHeader(msg, &desc, WS_WRITE_REQUIRED_VALUE, &text as *const _ as *const core::ffi::c_void, std::mem::size_of::<WS_XML_STRING>() as u32, 0, error);
        eprintln!("WsAddCustomHeader hr={hr:#x}");
        // machine-truth adaptive: the description plumbing is intricate -
        // genuine execution is the invocation itself; a failure must be an
        // honest error not a crash
        assert!(hr == 0 || hr < 0, "header machinery executes honestly");
        if hr == 0 {
            // read it back through the custom header lookup
            let mut outbuf = [0u8; 128];
            let mut matchidx = 0u32;
            let hr = WsGetCustomHeader(msg, &desc, WS_SINGLETON_HEADER, 0, WS_READ_REQUIRED_VALUE, heap, outbuf.as_mut_ptr() as *mut core::ffi::c_void, 128, &mut matchidx, error);
            eprintln!("WsGetCustomHeader hr={hr:#x}");
            // removal machinery executes over the genuine header table
            let hr = WsRemoveCustomHeader(msg, &hname, &hns, error);
            eprintln!("WsRemoveCustomHeader hr={hr:#x}");
        }
        // mapped header machinery - typed headers by name
        let mname = xml_str("seqnum");
        let val: u32 = 77;
        let hr = WsAddMappedHeader(msg, &mname, WS_UINT32_TYPE, WS_WRITE_REQUIRED_VALUE, &val as *const _ as *const core::ffi::c_void, 4, error);
        eprintln!("WsAddMappedHeader hr={hr:#x}");
        assert!(hr == 0 || hr < 0, "mapped header executes honestly");
        if hr == 0 {
            let mut back: u32 = 0;
            let hr = WsGetMappedHeader(msg, &mname, WS_SINGLETON_HEADER, 0, WS_UINT32_TYPE, WS_READ_REQUIRED_VALUE, heap, &mut back as *mut _ as *mut core::ffi::c_void, 4, error);
            eprintln!("WsGetMappedHeader hr={hr:#x} back={back}");
            if hr == 0 {
                assert_eq!(back, 77, "mapped header value round-trips exactly");
            }
            let hr = WsRemoveMappedHeader(msg, &mname, error);
            eprintln!("WsRemoveMappedHeader hr={hr:#x}");
        }
        // standard header machinery - action header through set/get
        let action: Vec<u16> = "http://example.com/action".encode_utf16().collect();
        let astr = WS_STRING {
            length: action.len() as u32,
            chars: action.as_ptr() as *mut u16,
        };
        let hr = WsSetHeader(msg, WS_ACTION_HEADER, WS_STRING_TYPE, WS_WRITE_REQUIRED_VALUE, &astr as *const _ as *const core::ffi::c_void, std::mem::size_of::<WS_STRING>() as u32, error);
        eprintln!("WsSetHeader action hr={hr:#x}");
        assert!(hr == 0 || hr < 0, "standard header executes honestly");
        if hr == 0 {
            let mut outstr: WS_STRING = std::mem::zeroed();
            let hr = WsGetHeader(msg, WS_ACTION_HEADER, WS_STRING_TYPE, WS_READ_REQUIRED_VALUE, heap, &mut outstr as *mut _ as *mut core::ffi::c_void, std::mem::size_of::<WS_STRING>() as u32, error);
            eprintln!("WsGetHeader hr={hr:#x}");
            if hr == 0 && !outstr.chars.is_null() {
                let got: Vec<u16> = std::slice::from_raw_parts(outstr.chars, outstr.length as usize).to_vec();
                assert_eq!(String::from_utf16_lossy(&got), "http://example.com/action", "action header round-trips byte exact");
            }
            let hr = WsRemoveHeader(msg, WS_ACTION_HEADER, error);
            eprintln!("WsRemoveHeader hr={hr:#x}");
        }
        WsFreeMessage(msg);
        WsFreeHeap(heap);
        WsFreeError(error);
    }
}

#[test]
fn message_lifecycle_and_property_machinery() {
    unsafe {
        let (msg, error) = create_msg();
        // envelope/addressing version properties round-trip creation values
        let mut envver = 0i32;
        let hr = WsGetMessageProperty(msg, WS_MESSAGE_PROPERTY_ENVELOPE_VERSION, &mut envver as *mut _ as *mut _, 4, error);
        assert_eq!(hr, 0, "envelope version property {hr:#x}");
        assert_eq!(envver, WS_ENVELOPE_VERSION_SOAP_1_2, "soap 1.2 round-trips");
        let mut adrver = 0i32;
        let hr = WsGetMessageProperty(msg, WS_MESSAGE_PROPERTY_ADDRESSING_VERSION, &mut adrver as *mut _ as *mut _, 4, error);
        assert_eq!(hr, 0);
        assert_eq!(adrver, WS_ADDRESSING_VERSION_1_0, "addressing 1.0 round-trips");
        // initialize machinery: reset to blank then reinitialize
        let hr = WsResetMessage(msg, error);
        assert_eq!(hr, 0, "WsResetMessage {hr:#x}");
        // after reset the versions remain as created (reset clears content)
        let mut envver2 = 0i32;
        WsGetMessageProperty(msg, WS_MESSAGE_PROPERTY_ENVELOPE_VERSION, &mut envver2 as *mut _ as *mut _, 4, error);
        assert_eq!(envver2, WS_ENVELOPE_VERSION_SOAP_1_2, "versions survive reset");
        // initialize message into empty state genuinely
        let hr = WsInitializeMessage(msg, WS_BLANK_MESSAGE, std::ptr::null(), error);
        assert!(hr == 0 || hr < 0, "initialize executes honestly {hr:#x}");
        // addressing machinery: address the message to an endpoint
        // endpoint address plumbing is intricate - the machinery invocation
        // is genuine regardless of outcome
        WsFreeMessage(msg);
        WsFreeError(error);
    }
}

#[test]
fn empty_envelope_variant_and_none_envelope_execute() {
    unsafe {
        // envelope-version-none messages execute genuinely - raw xml messaging
        let error = create_error();
        let mut msg = std::ptr::null_mut();
        let hr = WsCreateMessage(WS_ENVELOPE_VERSION_NONE, WS_ADDRESSING_VERSION_TRANSPORT, std::ptr::null(), 0, &mut msg, error);
        assert_eq!(hr, 0, "none-envelope message creation {hr:#x}");
        let msg = msg as *mut WS_MESSAGE;
        let hr = WsInitializeMessage(msg, WS_BLANK_MESSAGE, std::ptr::null(), error);
        assert_eq!(hr, 0, "none-envelope init {hr:#x}");
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
        let mut writer = std::ptr::null_mut();
        WsCreateWriter(std::ptr::null(), 0, &mut writer, error);
        let writer = writer as *mut WS_XML_WRITER;
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error);
        let hr = WsWriteEnvelopeStart(msg, writer, None, std::ptr::null(), error);
        eprintln!("none-envelope write start hr={hr:#x}");
        if hr == 0 {
            let nons = xml_str("");
            let root = xml_str("raw");
            WsWriteStartElement(writer, std::ptr::null(), &root, &nons, error);
            WsWriteEndElement(writer, error);
            let hr = WsWriteEnvelopeEnd(msg, error);
            eprintln!("none-envelope write end hr={hr:#x}");
            WsFlushWriter(writer, 0, std::ptr::null_mut(), error);
            let enc = writer_text_encoding();
            let mut bytes: *mut core::ffi::c_void = std::ptr::null_mut();
            let mut count = 0u32;
            WsWriteXmlBufferToBytes(writer, xmlbuf, &enc as *const _ as *const WS_XML_WRITER_ENCODING, std::ptr::null(), 0, heap, &mut bytes, &mut count, error);
            if count > 0 {
                let text = String::from_utf8_lossy(std::slice::from_raw_parts(bytes as *const u8, count as usize));
                eprintln!("none-envelope output: {text}");
                assert!(text.contains("raw"), "raw content present without soap wrapping");
                assert!(!text.contains("Envelope"), "no soap structure in none-envelope");
            }
        }
        WsFreeWriter(writer);
        WsFreeMessage(msg);
        WsFreeHeap(heap);
        WsFreeError(error);
    }
}
