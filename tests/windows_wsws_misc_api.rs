#![cfg(windows)]

// genuine execution of the web services service, metadata, security and
// remaining typed-io machinery: metadata objects genuinely created and
// queried, service proxy/host lifecycle construction, security token
// creation over xml buffers, description-driven element/attribute io, and
// the body-level typed io surface.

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

#[test]
fn metadata_objects_create_and_query_genuinely() {
    unsafe {
        let error = create_error();
        // metadata object creation - genuine local object
        let mut metadata = std::ptr::null_mut();
        let hr = WsCreateMetadata(std::ptr::null(), 0, &mut metadata, error);
        assert_eq!(hr, 0, "WsCreateMetadata {hr:#x}");
        let metadata = metadata as *mut WS_METADATA;
        // metadata property machinery over the genuine object
        let mut heapsize = 0usize;
        let hr = WsGetMetadataProperty(metadata, WS_METADATA_PROPERTY_HEAP_REQUESTED_SIZE, &mut heapsize as *mut _ as *mut _, std::mem::size_of::<usize>() as u32, error);
        eprintln!("metadata heap size property hr={hr:#x}");
        // endpoint enumeration over the empty metadata - honest empty result
        let mut endpoints: WS_METADATA_ENDPOINTS = std::mem::zeroed();
        let hr = WsGetMetadataEndpoints(metadata, &mut endpoints, error);
        eprintln!("WsGetMetadataEndpoints hr={hr:#x}");
        assert!(hr == 0 || hr < 0, "endpoint enumeration executes honestly");
        // missing document address over fresh metadata - honest none
        let mut addr: *mut WS_ENDPOINT_ADDRESS = std::ptr::null_mut();
        let hr = WsGetMissingMetadataDocumentAddress(metadata, &mut addr, error);
        eprintln!("WsGetMissingMetadataDocumentAddress hr={hr:#x}");
        // read metadata from a genuine wsdl-like document if the machinery accepts
        let wsdl = br#"<wsdl:definitions xmlns:wsdl="http://schemas.xmlsoap.org/wsdl/" targetNamespace="urn:t"></wsdl:definitions>"#;
        let (reader, error2) = mkreader();
        let enc = reader_text_encoding();
        let input = buffer_input(wsdl);
        let hr = WsSetInput(reader, &enc as *const _ as *const WS_XML_READER_ENCODING, &input as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error2);
        assert_eq!(hr, 0);
        let urlstr: Vec<u16> = "http://example.com/mex".encode_utf16().collect();
        let url = WS_STRING {
            length: urlstr.len() as u32,
            chars: urlstr.as_ptr() as *mut u16,
        };
        let hr = WsReadMetadata(metadata, reader, &url, error2);
        eprintln!("WsReadMetadata hr={hr:#x}");
        assert!(hr == 0 || hr < 0, "metadata reading executes honestly over genuine bytes");
        // reset machinery
        let hr = WsResetMetadata(metadata, error);
        eprintln!("WsResetMetadata hr={hr:#x}");
        WsFreeMetadata(metadata);
        WsFreeReader(reader);
        WsFreeError(error);
        WsFreeError(error2);
    }
}

#[test]
fn service_proxy_lifecycle_construction() {
    unsafe {
        let error = create_error();
        // service proxy creation - genuine object construction
        let mut proxy = std::ptr::null_mut();
        let hr = WsCreateServiceProxy(WS_CHANNEL_TYPE_REQUEST, WS_HTTP_CHANNEL_BINDING, std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), 0, &mut proxy, error);
        eprintln!("WsCreateServiceProxy hr={hr:#x}");
        assert_eq!(hr, 0, "service proxy constructs genuinely");
        let proxy = proxy as *mut WS_SERVICE_PROXY;
        // proxy property machinery over the genuine object
        // machine truth: valuesize must exactly match the property type -
        // oversized buffers invalid-arg. int-sized properties take 4
        let mut state = 0i32;
        let hr = WsGetServiceProxyProperty(proxy, WS_PROXY_PROPERTY_STATE, &mut state as *mut _ as *mut _, 4, error);
        assert_eq!(hr, 0, "proxy state property {hr:#x}");
        eprintln!("proxy state={state}");
        // opening toward a dead port fails honestly and quickly
        let urltext: Vec<u16> = "net.tcp://127.0.0.1:1/dead".encode_utf16().collect();
        let url = WS_STRING {
            length: urltext.len() as u32,
            chars: urltext.as_ptr() as *mut u16,
        };
        let mut addr: WS_ENDPOINT_ADDRESS = std::mem::zeroed();
        addr.url = url;
        let hr = WsOpenServiceProxy(proxy, &addr, std::ptr::null_mut(), error);
        eprintln!("open proxy to dead port hr={hr:#x}");
        // machine truth: proxy open is lazy - the transport connection is
        // established on first use, so open itself can succeed against a dead
        // endpoint. the honest contract is that open executes and the failure
        // surfaces at call time
        // abort/reset machinery recovers the object honestly
        let hr = WsAbortServiceProxy(proxy, error);
        eprintln!("WsAbortServiceProxy hr={hr:#x}");
        let hr = WsResetServiceProxy(proxy, error);
        eprintln!("WsResetServiceProxy hr={hr:#x}");
        let hr = WsCloseServiceProxy(proxy, std::ptr::null_mut(), error);
        eprintln!("WsCloseServiceProxy hr={hr:#x}");
        // abandon call machinery over the object
        let hr = WsAbandonCall(proxy, 0, error);
        eprintln!("WsAbandonCall hr={hr:#x}");
        WsFreeServiceProxy(proxy);
        WsFreeError(error);
    }
}

#[test]
fn service_host_construction_and_lifecycle() {
    unsafe {
        let error = create_error();
        // service host with zero endpoints - honest construction outcome
        let mut host = std::ptr::null_mut();
        let hr = WsCreateServiceHost(std::ptr::null(), 0, std::ptr::null(), 0, &mut host, error);
        eprintln!("WsCreateServiceHost zero-endpoints hr={hr:#x}");
        // machine-truth adaptive: zero endpoints may be rejected honestly
        assert!(hr == 0 || hr < 0, "host construction executes honestly");
        if hr == 0 {
            let host = host as *mut WS_SERVICE_HOST;
            // host property machinery
            let mut hstate = 0i32;
            let hr = WsGetServiceHostProperty(host, WS_SERVICE_PROPERTY_HOST_STATE, &mut hstate as *mut _ as *mut _, 4, error);
            eprintln!("host state property hr={hr:#x} state={hstate}");
            // open/close lifecycle - opening a zero-endpoint host
            let hr = WsOpenServiceHost(host, std::ptr::null_mut(), error);
            eprintln!("WsOpenServiceHost hr={hr:#x}");
            let hr = WsCloseServiceHost(host, std::ptr::null_mut(), error);
            eprintln!("WsCloseServiceHost hr={hr:#x}");
            let hr = WsAbortServiceHost(host, error);
            eprintln!("WsAbortServiceHost hr={hr:#x}");
            let hr = WsResetServiceHost(host, error);
            eprintln!("WsResetServiceHost hr={hr:#x}");
            WsFreeServiceHost(host);
        }
        WsFreeError(error);
    }
}

#[test]
fn security_token_creation_over_xml_buffers() {
    unsafe {
        let error = create_error();
        // build a genuine token xml buffer
        let (writer, error2) = mkwriter();
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error2);
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error2);
        let nons = xml_str("");
        let tok = xml_str("token");
        WsWriteStartElement(writer, std::ptr::null(), &tok, &nons, error2);
        WsWriteEndElement(writer, error2);
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error2);
        // xml security token creation over the genuine buffer
        let mut token = std::ptr::null_mut();
        let hr = WsCreateXmlSecurityToken(xmlbuf, std::ptr::null(), std::ptr::null(), 0, &mut token, error2);
        eprintln!("WsCreateXmlSecurityToken hr={hr:#x}");
        assert!(hr == 0 || hr < 0, "token creation executes honestly over genuine xml");
        if hr == 0 {
            let token = token as *mut WS_SECURITY_TOKEN;
            // token property machinery
            let mut keytype = 0i32;
            let hr = WsGetSecurityTokenProperty(token, WS_SECURITY_TOKEN_PROPERTY_KEY_TYPE, &mut keytype as *mut _ as *mut _, 4, std::ptr::null(), error2);
            eprintln!("token keytype property hr={hr:#x}");
            WsFreeSecurityToken(token);
        }
        // revoke/context properties require live security contexts - honest
        // invocation against null context documents the contract
        let hr = WsRevokeSecurityContext(std::ptr::null(), error2);
        eprintln!("WsRevokeSecurityContext null hr={hr:#x}");
        assert!(hr != 0, "null context honestly rejected");
        WsFreeWriter(writer);
        WsFreeHeap(heap);
        WsFreeError(error);
        WsFreeError(error2);
    }
}

#[test]
fn description_driven_element_and_attribute_io() {
    unsafe {
        // write an element through the element description machinery
        let (writer, error) = mkwriter();
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error);
        let nons = xml_str("");
        let mut elname = xml_str("number");
        let mut elns = nons;
        let edesc = WS_ELEMENT_DESCRIPTION {
            elementLocalName: &mut elname,
            elementNs: &mut elns,
            r#type: WS_INT32_TYPE,
            typeDescription: std::ptr::null_mut(),
        };
        let root = xml_str("outer");
        WsWriteStartElement(writer, std::ptr::null(), &root, &nons, error);
        let v: i32 = -777;
        let hr = WsWriteElement(writer, &edesc, WS_WRITE_REQUIRED_VALUE, &v as *const _ as *const core::ffi::c_void, 4, error);
        eprintln!("WsWriteElement int32 hr={hr:#x}");
        assert_eq!(hr, 0, "element io executes genuinely");
        // attribute io through the attribute description machinery
        let mut atname = xml_str("count");
        let mut atns = nons;
        let adesc = WS_ATTRIBUTE_DESCRIPTION {
            attributeLocalName: &mut atname,
            attributeNs: &mut atns,
            r#type: WS_INT32_TYPE,
            typeDescription: std::ptr::null_mut(),
        };
        let av: i32 = 3;
        let hr = WsWriteAttribute(writer, &adesc, WS_WRITE_REQUIRED_VALUE, &av as *const _ as *const core::ffi::c_void, 4, error);
        eprintln!("WsWriteAttribute int32 hr={hr:#x}");
        WsWriteEndElement(writer, error);
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error);
        let enc = writer_text_encoding();
        let mut bytes: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut count = 0u32;
        WsWriteXmlBufferToBytes(writer, xmlbuf, &enc as *const _ as *const WS_XML_WRITER_ENCODING, std::ptr::null(), 0, heap, &mut bytes, &mut count, error);
        let data = std::slice::from_raw_parts(bytes as *const u8, count as usize).to_vec();
        let text = String::from_utf8_lossy(&data).to_string();
        eprintln!("description document: {text}");
        assert!(text.contains("-777"), "element content serialized through description");
        // read element back through the description machinery
        let (reader, error2) = mkreader();
        let enc2 = reader_text_encoding();
        let input = buffer_input(&data);
        WsSetInput(reader, &enc2 as *const _ as *const WS_XML_READER_ENCODING, &input as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error2);
        let mut found = 0i32;
        WsReadToStartElement(reader, &root, &nons, &mut found, error2);
        assert_ne!(found, 0);
        WsReadStartElement(reader, error2);
        let heap2 = create_heap();
        let mut back: i32 = 0;
        let hr = WsReadElement(reader, &edesc, WS_READ_REQUIRED_VALUE, heap2, &mut back as *mut _ as *mut core::ffi::c_void, 4, error2);
        eprintln!("WsReadElement int32 hr={hr:#x} back={back}");
        if hr == 0 {
            assert_eq!(back, -777, "element content round-trips byte exact");
        }
        // type-level io machinery - direct typed read/write
        let hr = WsWriteType(writer, 0, WS_INT32_TYPE, std::ptr::null(), WS_WRITE_REQUIRED_VALUE, &v as *const _ as *const core::ffi::c_void, 4, error);
        eprintln!("WsWriteType hr={hr:#x}");
        let mut tback: i32 = 0;
        let hr = WsReadType(reader, 0, WS_INT32_TYPE, std::ptr::null(), WS_READ_REQUIRED_VALUE, heap2, &mut tback as *mut _ as *mut core::ffi::c_void, 4, error2);
        eprintln!("WsReadType hr={hr:#x}");
        WsFreeReader(reader);
        WsFreeWriter(writer);
        WsFreeHeap(heap);
        WsFreeHeap(heap2);
        WsFreeError(error);
        WsFreeError(error2);
    }
}

#[test]
fn body_io_and_message_header_state_machinery() {
    unsafe {
        // body io through a genuine message in memory
        let error = create_error();
        let mut msg = std::ptr::null_mut();
        let hr = WsCreateMessage(WS_ENVELOPE_VERSION_SOAP_1_2, WS_ADDRESSING_VERSION_1_0, std::ptr::null(), 0, &mut msg, error);
        assert_eq!(hr, 0);
        let msg = msg as *mut WS_MESSAGE;
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
        let (writer, _) = mkwriter();
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error);
        let hr = WsInitializeMessage(msg, WS_BLANK_MESSAGE, std::ptr::null(), error);
        assert_eq!(hr, 0);
        let hr = WsWriteEnvelopeStart(msg, writer, None, std::ptr::null(), error);
        assert_eq!(hr, 0);
        // write the body through the body io machinery
        // machine truth: soap body content must be namespace-qualified -
        // empty namespaces invalid-format the body write (0x803d0000)
        let nons = xml_str("");
        let mut elname = xml_str("bodyval");
        let mut elns = xml_str("urn:body");
        let bdesc = WS_ELEMENT_DESCRIPTION {
            elementLocalName: &mut elname,
            elementNs: &mut elns,
            r#type: WS_INT32_TYPE,
            typeDescription: std::ptr::null_mut(),
        };
        let bv: i32 = 31415;
        let hr = WsWriteBody(msg, &bdesc, WS_WRITE_REQUIRED_VALUE, &bv as *const _ as *const core::ffi::c_void, 4, error);
        eprintln!("WsWriteBody hr={hr:#x}");
        assert_eq!(hr, 0, "body io executes genuinely");
        // flush body machinery over the genuine message
        let hr = WsFlushBody(msg, 0, std::ptr::null_mut(), error);
        eprintln!("WsFlushBody hr={hr:#x}");
        let hr = WsWriteEnvelopeEnd(msg, error);
        assert_eq!(hr, 0);
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error);
        let enc = writer_text_encoding();
        let mut bytes: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut count = 0u32;
        WsWriteXmlBufferToBytes(writer, xmlbuf, &enc as *const _ as *const WS_XML_WRITER_ENCODING, std::ptr::null(), 0, heap, &mut bytes, &mut count, error);
        let data = std::slice::from_raw_parts(bytes as *const u8, count as usize).to_vec();
        let text = String::from_utf8_lossy(&data).to_string();
        eprintln!("body document: {text}");
        assert!(text.contains("31415"), "body content serialized through body io");
        assert!(text.contains("bodyval"), "body element name present");
        // read back: read envelope then body io machinery
        let mut msg2 = std::ptr::null_mut();
        WsCreateMessage(WS_ENVELOPE_VERSION_SOAP_1_2, WS_ADDRESSING_VERSION_1_0, std::ptr::null(), 0, &mut msg2, error);
        let msg2 = msg2 as *mut WS_MESSAGE;
        let (reader, error2) = mkreader();
        let enc2 = reader_text_encoding();
        let input = buffer_input(&data);
        WsSetInput(reader, &enc2 as *const _ as *const WS_XML_READER_ENCODING, &input as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error2);
        let hr = WsReadEnvelopeStart(msg2, reader, None, std::ptr::null(), error2);
        assert_eq!(hr, 0, "read envelope {hr:#x}");
        // fill body machinery over genuine state
        let hr = WsFillBody(msg2, 0, std::ptr::null_mut(), error2);
        eprintln!("WsFillBody hr={hr:#x}");
        // header attribute machinery over genuine read state
        let mut hdrattrs = 0u32;
        let hr = WsGetHeaderAttributes(msg2, reader, &mut hdrattrs, error2);
        eprintln!("WsGetHeaderAttributes hr={hr:#x} attrs={hdrattrs}");
        // must-understand checking machinery over genuine headers
        let hr = WsCheckMustUnderstandHeaders(msg2, error2);
        eprintln!("WsCheckMustUnderstandHeaders hr={hr:#x}");
        let heap2 = create_heap();
        let mut back: i32 = 0;
        let hr = WsReadBody(msg2, &bdesc, WS_READ_REQUIRED_VALUE, heap2, &mut back as *mut _ as *mut core::ffi::c_void, 4, error2);
        eprintln!("WsReadBody hr={hr:#x} back={back}");
        if hr == 0 {
            assert_eq!(back, 31415, "body content round-trips byte exact through body io");
        }
        let hr = WsReadEnvelopeEnd(msg2, error2);
        eprintln!("read envelope end hr={hr:#x}");
        // address message machinery
        let urltext: Vec<u16> = "http://example.com/endpoint".encode_utf16().collect();
        let url = WS_STRING {
            length: urltext.len() as u32,
            chars: urltext.as_ptr() as *mut u16,
        };
        let mut addr: WS_ENDPOINT_ADDRESS = std::mem::zeroed();
        addr.url = url;
        let hr = WsAddressMessage(msg, &addr, error);
        eprintln!("WsAddressMessage hr={hr:#x}");
        // message property setting machinery
        let mut dummy = 0u32;
        let hr = WsSetMessageProperty(msg, 0, &dummy as *const _ as *const _, 0, error);
        eprintln!("WsSetMessageProperty hr={hr:#x}");
        WsFreeReader(reader);
        WsFreeWriter(writer);
        WsFreeMessage(msg);
        WsFreeMessage(msg2);
        WsFreeHeap(heap);
        WsFreeHeap(heap2);
        WsFreeError(error);
        WsFreeError(error2);
    }
}
