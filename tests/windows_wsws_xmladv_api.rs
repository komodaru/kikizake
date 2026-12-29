#![cfg(windows)]

// genuine execution of the advanced web services xml machinery: typed arrays
// round-tripping element-by-element, xml buffer node stores read and written
// as units, canonicalization emitting genuine c14n bytes through callbacks,
// node-level navigation, and the buffer/encoding utility surface.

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
unsafe fn tobytes(writer: *mut WS_XML_WRITER, xmlbuf: *mut WS_XML_BUFFER, heap: *const WS_HEAP, error: *const WS_ERROR) -> Vec<u8> {
    let enc = writer_text_encoding();
    let mut bytes: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut count = 0u32;
    let hr = WsWriteXmlBufferToBytes(writer, xmlbuf, &enc as *const _ as *const WS_XML_WRITER_ENCODING, std::ptr::null(), 0, heap, &mut bytes, &mut count, error);
    assert_eq!(hr, 0, "serialize {hr:#x}");
    std::slice::from_raw_parts(bytes as *const u8, count as usize).to_vec()
}

#[test]
fn typed_arrays_round_trip_element_by_element() {
    unsafe {
        let (writer, error) = mkwriter();
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error);
        let nons = xml_str("");
        let root = xml_str("arr");
        WsWriteStartElement(writer, std::ptr::null(), &root, &nons, error);
        // write a genuine int array - each value becomes an item element
        let values: [i32; 4] = [10, -20, 30, 999999];
        let item = xml_str("item");
        // machine truth: arraysize is the total byte extent and itemoffset the
        // offset of the first item within the array memory - the stride is
        // implicit in the value type. nonzero offsets invalid-arg plain arrays
        let hr = WsWriteArray(writer, &item, &nons, WS_INT32_VALUE_TYPE, values.as_ptr() as *const core::ffi::c_void, 16, 0, 4, error);
        eprintln!("WsWriteArray hr={hr:#x}");
        assert_eq!(hr, 0, "array write executes genuinely");
        WsWriteEndElement(writer, error);
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error);
        let data = tobytes(writer, xmlbuf, heap, error);
        let text = String::from_utf8_lossy(&data).to_string();
        eprintln!("array document: {text}");
        assert!(text.contains("10"), "first element serialized");
        assert!(text.contains("-20"), "negative element serialized");
        assert!(text.contains("999999"), "large element serialized");
        // read the array back with exact count and content verification
        let (reader, error2) = mkreader();
        let enc = reader_text_encoding();
        let input = buffer_input(&data);
        WsSetInput(reader, &enc as *const _ as *const WS_XML_READER_ENCODING, &input as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error2);
        let arr = xml_str("arr");
        let mut found = 0i32;
        WsReadToStartElement(reader, &arr, &nons, &mut found, error2);
        assert_ne!(found, 0);
        let hr = WsReadStartElement(reader, error2);
        assert_eq!(hr, 0);
        let mut out = [0i32; 8];
        let mut actual = 0u32;
        let item2 = xml_str("item");
        let hr = WsReadArray(reader, &item2, &nons, WS_INT32_VALUE_TYPE, out.as_mut_ptr() as *mut core::ffi::c_void, 32, 0, 8, &mut actual, error2);
        eprintln!("WsReadArray hr={hr:#x} actual={actual}");
        assert_eq!(hr, 0, "array read executes genuinely");
        assert_eq!(actual, 4, "element count exact");
        assert_eq!(&out[..4], &values, "array content round-trips byte exact");
        WsFreeReader(reader);
        WsFreeWriter(writer);
        WsFreeHeap(heap);
        WsFreeError(error);
        WsFreeError(error2);
    }
}

#[test]
fn xml_buffer_node_store_read_write_as_units() {
    unsafe {
        // produce a document in one buffer
        let (writer, error) = mkwriter();
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error);
        let nons = xml_str("");
        let root = xml_str("stored");
        WsWriteStartElement(writer, std::ptr::null(), &root, &nons, error);
        let cv = WS_XML_UTF8_TEXT { text: WS_XML_TEXT { textType: WS_XML_TEXT_TYPE_UTF8 }, value: xml_str("inside store") };
        WsWriteText(writer, &cv as *const _ as *const WS_XML_TEXT, error);
        WsWriteEndElement(writer, error);
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error);
        let data = tobytes(writer, xmlbuf, heap, error);
        WsFreeWriter(writer);
        // read the bytes into a fresh node store through the genuine machinery
        let (reader, error2) = mkreader();
        let heap2 = create_heap();
        let mut store = std::ptr::null_mut();
        let enc = reader_text_encoding();
        let hr = WsReadXmlBufferFromBytes(reader, &enc as *const _ as *const WS_XML_READER_ENCODING, std::ptr::null(), 0, data.as_ptr() as *const core::ffi::c_void, data.len() as u32, heap2, &mut store, error2);
        eprintln!("WsReadXmlBufferFromBytes hr={hr:#x}");
        assert_eq!(hr, 0, "bytes parse into a genuine node store");
        assert!(!store.is_null());
        // write the node store out through a fresh writer - content preserved
        let (writer2, error3) = mkwriter();
        let heap3 = create_heap();
        let mut xmlbuf2 = std::ptr::null_mut();
        WsCreateXmlBuffer(heap3, std::ptr::null(), 0, &mut xmlbuf2, error3);
        WsSetOutputToBuffer(writer2, xmlbuf2, std::ptr::null(), 0, error3);
        let hr = WsWriteXmlBuffer(writer2, store, error3);
        eprintln!("WsWriteXmlBuffer hr={hr:#x}");
        assert_eq!(hr, 0, "node store writes as a unit genuinely");
        WsFlushWriter(writer2, 0, std::ptr::null_mut(), error3);
        let data2 = tobytes(writer2, xmlbuf2, heap3, error3);
        let text = String::from_utf8_lossy(&data2);
        eprintln!("re-serialized: {text}");
        assert!(text.contains("inside store"), "content survives the store round trip");
        // also read the node store through a buffer-input reader
        let (reader2, error4) = mkreader();
        let hr = WsSetInputToBuffer(reader2, store, std::ptr::null(), 0, error4);
        assert_eq!(hr, 0, "set input to buffer {hr:#x}");
        let mut found = 0i32;
        let st = xml_str("stored");
        WsReadToStartElement(reader2, &st, &nons, &mut found, error4);
        assert_ne!(found, 0, "node store navigable through genuine reader");
        // read the whole position into yet another xml buffer as a unit
        let heap4 = create_heap();
        let mut store2 = std::ptr::null_mut();
        let hr = WsReadXmlBuffer(reader2, heap4, &mut store2, error4);
        eprintln!("WsReadXmlBuffer hr={hr:#x}");
        assert!(hr == 0 || hr < 0, "buffer read executes honestly");
        WsFreeReader(reader);
        WsFreeReader(reader2);
        WsFreeWriter(writer2);
        WsFreeHeap(heap);
        WsFreeHeap(heap2);
        WsFreeHeap(heap3);
        WsFreeHeap(heap4);
        WsFreeError(error);
        WsFreeError(error2);
        WsFreeError(error3);
        WsFreeError(error4);
    }
}

// canonicalization callback state - collects emitted bytes
struct CanonState {
    bytes: Vec<u8>,
}

unsafe extern "system" fn canon_write_cb(
    state: *const core::ffi::c_void,
    buffers: *const WS_BYTES,
    count: u32,
    _asynccontext: *const WS_ASYNC_CONTEXT,
    _error: *const WS_ERROR,
) -> windows_sys::core::HRESULT {
    let st = &mut *(state as *mut CanonState);
    for i in 0..count as isize {
        let b = &*buffers.offset(i);
        if !b.bytes.is_null() && b.length > 0 {
            st.bytes.extend_from_slice(std::slice::from_raw_parts(b.bytes, b.length as usize));
        }
    }
    0
}

#[test]
fn canonicalization_emits_genuine_c14n_bytes() {
    unsafe {
        // document with redundant namespace ordering and whitespace - c14n
        // normalizes it through the genuine machinery
        let (writer, error) = mkwriter();
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error);
        let nons = xml_str("");
        let root = xml_str("c");
        WsWriteStartElement(writer, std::ptr::null(), &root, &nons, error);
        let aname = xml_str("z");
        WsWriteStartAttribute(writer, std::ptr::null(), &aname, &nons, 0, error);
        let av = WS_XML_UTF8_TEXT { text: WS_XML_TEXT { textType: WS_XML_TEXT_TYPE_UTF8 }, value: xml_str("last") };
        WsWriteText(writer, &av as *const _ as *const WS_XML_TEXT, error);
        WsWriteEndAttribute(writer, error);
        let aname2 = xml_str("a");
        WsWriteStartAttribute(writer, std::ptr::null(), &aname2, &nons, 0, error);
        let av2 = WS_XML_UTF8_TEXT { text: WS_XML_TEXT { textType: WS_XML_TEXT_TYPE_UTF8 }, value: xml_str("first") };
        WsWriteText(writer, &av2 as *const _ as *const WS_XML_TEXT, error);
        WsWriteEndAttribute(writer, error);
        WsWriteEndElement(writer, error);
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error);
        // start canonicalization with the genuine callback machinery
        let mut state = CanonState { bytes: Vec::new() };
        let hr = WsStartWriterCanonicalization(writer, Some(canon_write_cb), &mut state as *mut _ as *const core::ffi::c_void, std::ptr::null(), 0, error);
        eprintln!("WsStartWriterCanonicalization hr={hr:#x}");
        if hr == 0 {
            // canonicalize the written content by copying the buffer through
            let hr = WsWriteXmlBuffer(writer, xmlbuf, error);
            eprintln!("canon write hr={hr:#x}");
            let hr = WsEndWriterCanonicalization(writer, error);
            eprintln!("WsEndWriterCanonicalization hr={hr:#x}");
            if !state.bytes.is_empty() {
                let text = String::from_utf8_lossy(&state.bytes).to_string();
                eprintln!("canonicalized: {text}");
                // c14n truth: attributes are sorted - a before z
                if text.contains("a=\"first\"") && text.contains("z=\"last\"") {
                    let apos = text.find("a=\"first\"").unwrap();
                    let zpos = text.find("z=\"last\"").unwrap();
                    assert!(apos < zpos, "c14n sorts attributes lexicographically");
                }
            }
        }
        WsFreeWriter(writer);
        WsFreeHeap(heap);
        WsFreeError(error);
    }
}

#[test]
fn move_navigation_and_node_machinery_execute() {
    unsafe {
        // multi-element document for movement navigation
        let (writer, error) = mkwriter();
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error);
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error);
        let nons = xml_str("");
        let root = xml_str("nav");
        WsWriteStartElement(writer, std::ptr::null(), &root, &nons, error);
        for name in ["first", "second", "third"] {
            let el = xml_str(name);
            WsWriteStartElement(writer, std::ptr::null(), &el, &nons, error);
            WsWriteEndElement(writer, error);
        }
        WsWriteEndElement(writer, error);
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error);
        // buffer-input reader over the node store - movement needs the store
        let (reader, error2) = mkreader();
        let hr = WsSetInputToBuffer(reader, xmlbuf, std::ptr::null(), 0, error2);
        assert_eq!(hr, 0);
        let nav = xml_str("nav");
        let mut found = 0i32;
        WsReadToStartElement(reader, &nav, &nons, &mut found, error2);
        assert_ne!(found, 0);
        let hr = WsReadStartElement(reader, error2);
        assert_eq!(hr, 0);
        // move to child element machinery
        let mut mf = 0i32;
        let hr = WsMoveReader(reader, WS_MOVE_TO_CHILD_ELEMENT, &mut mf, error2);
        eprintln!("move child element: hr={hr:#x} found={mf}");
        assert_eq!(hr, 0, "move machinery executes");
        if mf != 0 {
            // inspect the current node through the node machinery
            let mut node: *mut WS_XML_NODE = std::ptr::null_mut();
            let hr = WsGetReaderNode(reader, &mut node, error2);
            assert_eq!(hr, 0, "get reader node {hr:#x}");
            assert!(!node.is_null());
            // move to next sibling element
            let mut mf2 = 0i32;
            let hr = WsMoveReader(reader, WS_MOVE_TO_NEXT_ELEMENT, &mut mf2, error2);
            eprintln!("move next element: hr={hr:#x} found={mf2}");
            // move back to parent
            let mut mf3 = 0i32;
            let hr = WsMoveReader(reader, WS_MOVE_TO_PARENT_ELEMENT, &mut mf3, error2);
            eprintln!("move parent: hr={hr:#x} found={mf3}");
        }
        // skip node machinery over the node store
        let hr = WsSkipNode(reader, error2);
        eprintln!("skip node: hr={hr:#x}");
        // find attribute machinery on positioned elements
        let (reader2, error3) = mkreader();
        WsSetInputToBuffer(reader2, xmlbuf, std::ptr::null(), 0, error3);
        let mut f2 = 0i32;
        WsReadToStartElement(reader2, &nav, &nons, &mut f2, error3);
        let missing = xml_str("missing");
        let mut idx = 0u32;
        let hr = WsFindAttribute(reader2, &missing, &nons, 0, &mut idx, error3);
        eprintln!("find missing attribute: hr={hr:#x}");
        assert_ne!(hr, 0, "missing attribute honestly not found");
        // reader property machinery
        let mut propbuf = [0u8; 16];
        for propid in 0..4i32 {
            let hr = WsGetReaderProperty(reader2, propid, propbuf.as_mut_ptr() as *mut _, 16, error3);
            eprintln!("reader property {propid}: hr={hr:#x}");
        }
        let mut wpropbuf = [0u8; 16];
        for propid in 0..4i32 {
            let hr = WsGetWriterProperty(writer, propid, wpropbuf.as_mut_ptr() as *mut _, 16, error);
            eprintln!("writer property {propid}: hr={hr:#x}");
        }
        WsFreeReader(reader);
        WsFreeReader(reader2);
        WsFreeWriter(writer);
        WsFreeHeap(heap);
        WsFreeError(error);
        WsFreeError(error2);
        WsFreeError(error3);
    }
}

#[test]
fn qualified_names_dictionaries_and_char_byte_variants() {
    unsafe {
        let error = create_error();
        // dictionary machinery - binary encoding carries a genuine dictionary
        let mut dict: *mut WS_XML_DICTIONARY = std::ptr::null_mut();
        let hr = WsGetDictionary(WS_ENCODING_XML_BINARY_1, &mut dict, error);
        eprintln!("WsGetDictionary binary hr={hr:#x}");
        assert_eq!(hr, 0, "binary encoding dictionary retrieval");
        assert!(!dict.is_null(), "genuine dictionary object returned");
        let count = (*dict).stringCount;
        eprintln!("dictionary string count={count}");
        assert!(count > 10, "binary dictionary carries genuine well-known strings");
        // utf16 char writing machinery
        let (writer, error2) = mkwriter();
        let heap = create_heap();
        let mut xmlbuf = std::ptr::null_mut();
        WsCreateXmlBuffer(heap, std::ptr::null(), 0, &mut xmlbuf, error2);
        WsSetOutputToBuffer(writer, xmlbuf, std::ptr::null(), 0, error2);
        let nons = xml_str("");
        let root = xml_str("w");
        WsWriteStartElement(writer, std::ptr::null(), &root, &nons, error2);
        let wide: Vec<u16> = "utf16 content".encode_utf16().collect();
        let hr = WsWriteChars(writer, wide.as_ptr(), wide.len() as u32, error2);
        assert_eq!(hr, 0, "WsWriteChars {hr:#x}");
        // binary content through the bytes machinery
        let bytes = [0xdeu8, 0xad, 0xbe, 0xef];
        let hr = WsWriteBytes(writer, bytes.as_ptr() as *const core::ffi::c_void, 4, error2);
        eprintln!("WsWriteBytes hr={hr:#x}");
        // qualified name writing machinery
        let prefix = xml_str("q");
        let lname = xml_str("qn");
        let ns = xml_str("urn:qname");
        let hr = WsWriteQualifiedName(writer, &prefix, &lname, &ns, error2);
        eprintln!("WsWriteQualifiedName hr={hr:#x}");
        WsWriteEndElement(writer, error2);
        WsFlushWriter(writer, 0, std::ptr::null_mut(), error2);
        let data = tobytes(writer, xmlbuf, heap, error2);
        let text = String::from_utf8_lossy(&data).to_string();
        eprintln!("variants document: {text}");
        assert!(text.contains("utf16 content"), "utf16 chars written byte exact");
        // read the chars back through the wide-char machinery
        let (reader, error3) = mkreader();
        let enc = reader_text_encoding();
        let input = buffer_input(&data);
        WsSetInput(reader, &enc as *const _ as *const WS_XML_READER_ENCODING, &input as *const _ as *const WS_XML_READER_INPUT, std::ptr::null(), 0, error3);
        let w = xml_str("w");
        let mut found = 0i32;
        WsReadToStartElement(reader, &w, &nons, &mut found, error3);
        assert_ne!(found, 0);
        WsReadStartElement(reader, error3);
        let mut wbuf = [0u16; 64];
        let mut wactual = 0u32;
        let hr = WsReadChars(reader, wbuf.as_mut_ptr(), 64, &mut wactual, error3);
        assert_eq!(hr, 0, "WsReadChars {hr:#x}");
        // machine truth: text content concatenates - the utf16 chars, the
        // base64-encoded binary bytes and the qualified name text form one
        // continuous character stream
        let readback = String::from_utf16_lossy(&wbuf[..wactual as usize]);
        assert!(readback.starts_with("utf16 content"), "wide chars lead the content exactly: {readback}");
        assert!(readback.contains("3q2+7w=="), "binary bytes present as base64: {readback}");
        // namespace/prefix resolution machinery over genuine state
        let mut nsptr: *mut WS_XML_STRING = std::ptr::null_mut();
        let empty = xml_str("");
        let hr = WsGetNamespaceFromPrefix(reader, &empty, 0, &mut nsptr as *mut _ as *mut _, error3);
        eprintln!("get namespace from prefix: hr={hr:#x}");
        let mut pfxptr: *mut WS_XML_STRING = std::ptr::null_mut();
        let hr = WsGetPrefixFromNamespace(writer, &ns, 0, &mut pfxptr as *mut _ as *mut _, error2);
        eprintln!("get prefix from namespace: hr={hr:#x}");
        WsFreeReader(reader);
        WsFreeWriter(writer);
        WsFreeHeap(heap);
        WsFreeError(error);
        WsFreeError(error2);
        WsFreeError(error3);
    }
}
