#![cfg(windows)]

use std::collections::VecDeque;
use std::ptr;
use std::slice;

use windows_sys::Win32::Networking::WebSocket::*;

static TEXT_SEND_CONTEXT: u8 = 1;
static TEXT_RECEIVE_CONTEXT: u8 = 2;
static BINARY_SEND_CONTEXT: u8 = 3;
static BINARY_RECEIVE_CONTEXT: u8 = 4;

#[derive(Default)]
struct Pumped {
    received: Vec<(WEB_SOCKET_BUFFER_TYPE, Vec<u8>, usize)>,
    send_completions: Vec<usize>,
}

unsafe fn copy_socket_data(buffer: &WEB_SOCKET_BUFFER) -> Vec<u8> {
    unsafe {
        let length = buffer.Data.ulBufferLength as usize;
        if length == 0 || buffer.Data.pbBuffer.is_null() {
            Vec::new()
        } else {
            slice::from_raw_parts(buffer.Data.pbBuffer, length).to_vec()
        }
    }
}

unsafe fn pump_actions(handle: WEB_SOCKET_HANDLE, transport: &mut VecDeque<u8>) -> Pumped {
    unsafe {
        let mut pumped = Pumped::default();
        for _ in 0..128 {
            let mut buffers = [WEB_SOCKET_BUFFER::default(); 8];
            let mut buffer_count = buffers.len() as u32;
            let mut action = WEB_SOCKET_NO_ACTION;
            let mut buffer_type = 0;
            let mut application_context = ptr::null_mut();
            let mut action_context = ptr::null_mut();
            assert_eq!(
                WebSocketGetAction(
                    handle,
                    WEB_SOCKET_ALL_ACTION_QUEUE,
                    buffers.as_mut_ptr(),
                    &mut buffer_count,
                    &mut action,
                    &mut buffer_type,
                    &mut application_context,
                    &mut action_context,
                ),
                0
            );
            if action == WEB_SOCKET_NO_ACTION {
                return pumped;
            }

            let mut transferred = 0u32;
            match action {
                WEB_SOCKET_SEND_TO_NETWORK_ACTION => {
                    for buffer in &buffers[..buffer_count as usize] {
                        let bytes = copy_socket_data(buffer);
                        transferred += bytes.len() as u32;
                        transport.extend(bytes);
                    }
                    assert!(transferred > 0);
                }
                WEB_SOCKET_RECEIVE_FROM_NETWORK_ACTION => {
                    for buffer in &buffers[..buffer_count as usize] {
                        let capacity = buffer.Data.ulBufferLength as usize;
                        let count = capacity.min(transport.len());
                        for index in 0..count {
                            buffer
                                .Data
                                .pbBuffer
                                .add(index)
                                .write(transport.pop_front().expect("transport byte"));
                        }
                        transferred += count as u32;
                        if count < capacity {
                            break;
                        }
                    }
                    assert!(transferred > 0);
                }
                WEB_SOCKET_INDICATE_RECEIVE_COMPLETE_ACTION => {
                    assert_eq!(buffer_count, 1);
                    pumped.received.push((
                        buffer_type,
                        copy_socket_data(&buffers[0]),
                        application_context as usize,
                    ));
                }
                WEB_SOCKET_INDICATE_SEND_COMPLETE_ACTION => {
                    pumped.send_completions.push(application_context as usize);
                }
                _ => panic!("unexpected WebSocket action {action}"),
            }
            WebSocketCompleteAction(handle, action_context, transferred);
        }
        panic!("WebSocket action pump did not quiesce");
    }
}

fn socket_data_buffer(data: &[u8]) -> WEB_SOCKET_BUFFER {
    let mut buffer = WEB_SOCKET_BUFFER::default();
    buffer.Data.pbBuffer = data.as_ptr() as *mut u8;
    buffer.Data.ulBufferLength = data.len() as u32;
    buffer
}

fn ascii_header(name: &'static [u8], value: &'static [u8]) -> WEB_SOCKET_HTTP_HEADER {
    WEB_SOCKET_HTTP_HEADER {
        pcName: name.as_ptr() as *mut u8,
        ulNameLength: name.len() as u32,
        pcValue: value.as_ptr() as *mut u8,
        ulValueLength: value.len() as u32,
    }
}

unsafe fn header_value(headers: &[WEB_SOCKET_HTTP_HEADER], wanted: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        for header in headers {
            let name =
                slice::from_raw_parts(header.pcName as *const u8, header.ulNameLength as usize);
            if name.eq_ignore_ascii_case(wanted) {
                return Some(
                    slice::from_raw_parts(
                        header.pcValue as *const u8,
                        header.ulValueLength as usize,
                    )
                    .to_vec(),
                );
            }
        }
        None
    }
}

fn context(value: &'static u8) -> *const core::ffi::c_void {
    (value as *const u8).cast()
}

fn u32_property(kind: WEB_SOCKET_PROPERTY_TYPE, value: *mut u32) -> WEB_SOCKET_PROPERTY {
    WEB_SOCKET_PROPERTY {
        Type: kind,
        pvValue: value.cast(),
        ulValueSize: std::mem::size_of::<u32>() as u32,
    }
}

unsafe fn perform_handshake(client: WEB_SOCKET_HANDLE, server: WEB_SOCKET_HANDLE) {
    unsafe {
        let selected_protocol = b"kikizake\0";
        let fallback_protocol = b"fallback\0";
        let protocols = [selected_protocol.as_ptr(), fallback_protocol.as_ptr()];
        let mut additional_headers = ptr::null_mut();
        let mut additional_count = 0u32;
        assert_eq!(
            WebSocketBeginClientHandshake(
                client,
                protocols.as_ptr(),
                protocols.len() as u32,
                ptr::null(),
                0,
                ptr::null(),
                0,
                &mut additional_headers,
                &mut additional_count,
            ),
            0
        );
        assert!(!additional_headers.is_null());
        assert!(additional_count >= 4);

        let mut request_headers =
            slice::from_raw_parts(additional_headers, additional_count as usize).to_vec();
        request_headers.push(ascii_header(b"Host", b"localhost"));
        assert_eq!(
            header_value(&request_headers, b"Sec-WebSocket-Version").as_deref(),
            Some(&b"13"[..])
        );
        assert_eq!(
            header_value(&request_headers, b"Upgrade").as_deref(),
            Some(&b"websocket"[..])
        );
        let key = header_value(&request_headers, b"Sec-WebSocket-Key").expect("websocket key");
        assert_eq!(key.len(), 24);

        let mut response_headers = ptr::null_mut();
        let mut response_count = 0u32;
        assert_eq!(
            WebSocketBeginServerHandshake(
                server,
                selected_protocol.as_ptr(),
                ptr::null(),
                0,
                request_headers.as_ptr(),
                request_headers.len() as u32,
                &mut response_headers,
                &mut response_count,
            ),
            0
        );
        assert!(!response_headers.is_null());
        assert!(response_count >= 3);
        let response = slice::from_raw_parts(response_headers, response_count as usize);
        assert!(header_value(response, b"Sec-WebSocket-Accept").is_some());
        assert_eq!(
            header_value(response, b"Sec-WebSocket-Protocol").as_deref(),
            Some(&b"kikizake"[..])
        );

        let mut selected_subprotocol = u32::MAX;
        assert_eq!(
            WebSocketEndClientHandshake(
                client,
                response_headers,
                response_count,
                ptr::null_mut(),
                ptr::null_mut(),
                &mut selected_subprotocol,
            ),
            0
        );
        assert_eq!(selected_subprotocol, 0);
        assert_eq!(WebSocketEndServerHandshake(server), 0);
    }
}

unsafe fn create_pair() -> (WEB_SOCKET_HANDLE, WEB_SOCKET_HANDLE) {
    unsafe {
        let mut receive_size = 1024u32;
        let mut send_size = 1024u32;
        let properties = [
            u32_property(
                WEB_SOCKET_RECEIVE_BUFFER_SIZE_PROPERTY_TYPE,
                &mut receive_size,
            ),
            u32_property(WEB_SOCKET_SEND_BUFFER_SIZE_PROPERTY_TYPE, &mut send_size),
        ];
        let mut client = ptr::null_mut();
        let mut server = ptr::null_mut();
        assert_eq!(
            WebSocketCreateClientHandle(properties.as_ptr(), properties.len() as u32, &mut client),
            0
        );
        assert_eq!(
            WebSocketCreateServerHandle(properties.as_ptr(), properties.len() as u32, &mut server),
            0
        );
        assert!(!client.is_null());
        assert!(!server.is_null());
        (client, server)
    }
}

#[test]
fn websocket_handshake_messages_actions_abort_and_delete_execute() {
    unsafe {
        let mut versions = [0u32; 8];
        let mut version_bytes = std::mem::size_of_val(&versions) as u32;
        assert_eq!(
            WebSocketGetGlobalProperty(
                WEB_SOCKET_SUPPORTED_VERSIONS_PROPERTY_TYPE,
                versions.as_mut_ptr().cast(),
                &mut version_bytes,
            ),
            0
        );
        assert_eq!(version_bytes % 4, 0);
        assert!(versions[..(version_bytes / 4) as usize].contains(&13));

        let mut keepalive = 0u32;
        let mut keepalive_bytes = std::mem::size_of::<u32>() as u32;
        assert_eq!(
            WebSocketGetGlobalProperty(
                WEB_SOCKET_KEEPALIVE_INTERVAL_PROPERTY_TYPE,
                (&raw mut keepalive).cast(),
                &mut keepalive_bytes,
            ),
            0
        );
        assert_eq!(keepalive_bytes, 4);
        assert!(keepalive >= 15000);

        let (client, server) = create_pair();
        perform_handshake(client, server);

        let text = b"hello websocket protocol component";
        let text_buffer = socket_data_buffer(text);
        let text_send_context = context(&TEXT_SEND_CONTEXT);
        assert_eq!(
            WebSocketSend(
                client,
                WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE,
                &text_buffer,
                text_send_context,
            ),
            0
        );
        let mut client_to_server = VecDeque::new();
        let text_sent = pump_actions(client, &mut client_to_server);
        assert_eq!(text_sent.send_completions, vec![text_send_context as usize]);
        assert!(client_to_server.len() > text.len());
        assert_eq!(client_to_server[0] & 0x8f, 0x81);
        assert_ne!(client_to_server[1] & 0x80, 0);

        let text_receive_context = context(&TEXT_RECEIVE_CONTEXT);
        assert_eq!(
            WebSocketReceive(server, ptr::null(), text_receive_context),
            0
        );
        let text_received = pump_actions(server, &mut client_to_server);
        assert_eq!(text_received.received.len(), 1);
        assert_eq!(
            text_received.received[0],
            (
                WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE,
                text.to_vec(),
                text_receive_context as usize,
            )
        );
        assert!(client_to_server.is_empty());

        let binary = [0u8, 1, 2, 3, 0xf0, 0x55, 0xaa, 0xff];
        let binary_buffer = socket_data_buffer(&binary);
        let binary_send_context = context(&BINARY_SEND_CONTEXT);
        assert_eq!(
            WebSocketSend(
                server,
                WEB_SOCKET_BINARY_MESSAGE_BUFFER_TYPE,
                &binary_buffer,
                binary_send_context,
            ),
            0
        );
        let mut server_to_client = VecDeque::new();
        let binary_sent = pump_actions(server, &mut server_to_client);
        assert_eq!(
            binary_sent.send_completions,
            vec![binary_send_context as usize]
        );
        assert!(server_to_client.len() > binary.len());
        assert_eq!(server_to_client[0] & 0x8f, 0x82);
        assert_eq!(server_to_client[1] & 0x80, 0);

        let binary_receive_context = context(&BINARY_RECEIVE_CONTEXT);
        assert_eq!(
            WebSocketReceive(client, ptr::null(), binary_receive_context),
            0
        );
        let binary_received = pump_actions(client, &mut server_to_client);
        assert_eq!(binary_received.received.len(), 1);
        assert_eq!(
            binary_received.received[0],
            (
                WEB_SOCKET_BINARY_MESSAGE_BUFFER_TYPE,
                binary.to_vec(),
                binary_receive_context as usize,
            )
        );
        assert!(server_to_client.is_empty());

        WebSocketAbortHandle(client);
        assert_ne!(WebSocketReceive(client, ptr::null(), ptr::null()), 0);
        WebSocketAbortHandle(server);
        WebSocketDeleteHandle(client);
        WebSocketDeleteHandle(server);
    }
}
