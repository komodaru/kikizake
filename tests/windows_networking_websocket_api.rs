#![cfg(windows)]

use std::collections::VecDeque;
use std::mem::size_of_val;
use std::ptr;
use std::slice;

use windows_sys::Win32::Foundation::S_OK;
use windows_sys::Win32::Networking::WebSocket::{
    WebSocketAbortHandle, WebSocketBeginClientHandshake, WebSocketBeginServerHandshake,
    WebSocketCompleteAction, WebSocketCreateClientHandle, WebSocketCreateServerHandle,
    WebSocketDeleteHandle, WebSocketEndClientHandshake, WebSocketEndServerHandshake,
    WebSocketGetAction, WebSocketGetGlobalProperty, WebSocketReceive, WebSocketSend,
    WEB_SOCKET_ALL_ACTION_QUEUE, WEB_SOCKET_BUFFER, WEB_SOCKET_HANDLE, WEB_SOCKET_HTTP_HEADER,
    WEB_SOCKET_INDICATE_RECEIVE_COMPLETE_ACTION, WEB_SOCKET_INDICATE_SEND_COMPLETE_ACTION,
    WEB_SOCKET_NO_ACTION, WEB_SOCKET_RECEIVE_FROM_NETWORK_ACTION, WEB_SOCKET_SEND_TO_NETWORK_ACTION,
    WEB_SOCKET_SUPPORTED_VERSIONS_PROPERTY_TYPE, WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE,
};

#[derive(Default)]
struct MemoryTransport {
    bytes: VecDeque<u8>,
}

impl MemoryTransport {
    fn write(&mut self, data: &[u8]) -> usize {
        self.bytes.extend(data);
        data.len()
    }

    fn read(&mut self, output: &mut [u8]) -> usize {
        let count = output.len().min(self.bytes.len());
        for byte in &mut output[..count] {
            *byte = self.bytes.pop_front().expect("count is bounded by the queue length");
        }
        count
    }
}

fn static_header(name: &'static [u8], value: &'static [u8]) -> WEB_SOCKET_HTTP_HEADER {
    WEB_SOCKET_HTTP_HEADER {
        pcName: name.as_ptr() as *mut _,
        ulNameLength: name.len() as u32,
        pcValue: value.as_ptr() as *mut _,
        ulValueLength: value.len() as u32,
    }
}

fn run_loop(handle: WEB_SOCKET_HANDLE, transport: &mut MemoryTransport, received: &mut Vec<u8>) {
    unsafe {
        let mut send_completed = false;
        loop {
            let mut buffers = [WEB_SOCKET_BUFFER::default(); 2];
            let mut buffer_count = buffers.len() as u32;
            let mut action = WEB_SOCKET_NO_ACTION;
            let mut buffer_type = 0;
            let mut action_context = ptr::null_mut();
            let result = WebSocketGetAction(
                handle,
                WEB_SOCKET_ALL_ACTION_QUEUE,
                buffers.as_mut_ptr(),
                &raw mut buffer_count,
                &raw mut action,
                &raw mut buffer_type,
                ptr::null_mut(),
                &raw mut action_context,
            );
            assert_eq!(result, S_OK, "WebSocketGetAction failed with {result:#x}");

            let mut bytes_transferred = 0u32;
            match action {
                WEB_SOCKET_NO_ACTION => {}
                WEB_SOCKET_RECEIVE_FROM_NETWORK_ACTION => {
                    assert!(buffer_count > 0);
                    for buffer in &buffers[..buffer_count as usize] {
                        let length = buffer.Data.ulBufferLength as usize;
                        let data = slice::from_raw_parts_mut(buffer.Data.pbBuffer, length);
                        let count = transport.read(data);
                        bytes_transferred += count as u32;
                        if count < length {
                            break;
                        }
                    }
                }
                WEB_SOCKET_INDICATE_RECEIVE_COMPLETE_ACTION => {
                    assert_eq!(buffer_count, 1);
                    assert_eq!(buffer_type, WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE);
                    let data = slice::from_raw_parts(
                        buffers[0].Data.pbBuffer,
                        buffers[0].Data.ulBufferLength as usize,
                    );
                    received.extend_from_slice(data);
                }
                WEB_SOCKET_SEND_TO_NETWORK_ACTION => {
                    for buffer in &buffers[..buffer_count as usize] {
                        let data = slice::from_raw_parts(
                            buffer.Data.pbBuffer,
                            buffer.Data.ulBufferLength as usize,
                        );
                        bytes_transferred += transport.write(data) as u32;
                    }
                }
                WEB_SOCKET_INDICATE_SEND_COMPLETE_ACTION => {
                    send_completed = true;
                }
                unexpected => panic!("unexpected WebSocket action {unexpected}"),
            }

            WebSocketCompleteAction(handle, action_context, bytes_transferred);
            if action == WEB_SOCKET_NO_ACTION {
                break;
            }
        }
        assert!(send_completed || !received.is_empty());
    }
}

#[test]
fn websocket_client_server_handshake_and_message_round_trip_in_memory() {
    unsafe {
        let mut versions = [0u32; 8];
        let mut version_bytes = size_of_val(&versions) as u32;
        assert_eq!(
            WebSocketGetGlobalProperty(
                WEB_SOCKET_SUPPORTED_VERSIONS_PROPERTY_TYPE,
                versions.as_mut_ptr().cast(),
                &raw mut version_bytes,
            ),
            S_OK
        );
        assert!(version_bytes >= 4);
        assert_eq!(version_bytes % 4, 0);
        assert!(versions[..version_bytes as usize / 4].iter().any(|version| *version != 0));

        let mut client = ptr::null_mut();
        assert_eq!(WebSocketCreateClientHandle(ptr::null(), 0, &raw mut client), S_OK);
        assert!(!client.is_null());
        let mut server = ptr::null_mut();
        assert_eq!(WebSocketCreateServerHandle(ptr::null(), 0, &raw mut server), S_OK);
        assert!(!server.is_null());

        let mut client_additional_headers = ptr::null_mut();
        let mut client_additional_count = 0;
        assert_eq!(
            WebSocketBeginClientHandshake(
                client,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                &raw mut client_additional_headers,
                &raw mut client_additional_count,
            ),
            S_OK
        );
        assert!(client_additional_count > 0);
        assert!(!client_additional_headers.is_null());
        let mut client_headers = slice::from_raw_parts(
            client_additional_headers,
            client_additional_count as usize,
        )
        .to_vec();
        client_headers.push(static_header(b"Host", b"localhost"));

        let mut server_additional_headers = ptr::null_mut();
        let mut server_additional_count = 0;
        assert_eq!(
            WebSocketBeginServerHandshake(
                server,
                ptr::null(),
                ptr::null(),
                0,
                client_headers.as_ptr(),
                client_headers.len() as u32,
                &raw mut server_additional_headers,
                &raw mut server_additional_count,
            ),
            S_OK
        );
        assert!(server_additional_count > 0);
        assert!(!server_additional_headers.is_null());

        assert_eq!(
            WebSocketEndClientHandshake(
                client,
                server_additional_headers,
                server_additional_count,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            ),
            S_OK
        );
        assert_eq!(WebSocketEndServerHandshake(server), S_OK);

        let payload = b"Hello, WebSocket!";
        let mut send_buffer = WEB_SOCKET_BUFFER::default();
        send_buffer.Data.pbBuffer = payload.as_ptr() as *mut _;
        send_buffer.Data.ulBufferLength = payload.len() as u32;
        assert_eq!(
            WebSocketSend(
                client,
                WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE,
                &raw const send_buffer,
                ptr::null(),
            ),
            S_OK
        );

        let mut transport = MemoryTransport::default();
        let mut client_received = Vec::new();
        run_loop(client, &mut transport, &mut client_received);
        assert!(client_received.is_empty());
        assert!(!transport.bytes.is_empty());

        assert_eq!(WebSocketReceive(server, ptr::null(), ptr::null()), S_OK);
        let mut server_received = Vec::new();
        run_loop(server, &mut transport, &mut server_received);
        assert_eq!(server_received, payload);
        assert!(transport.bytes.is_empty());

        WebSocketDeleteHandle(client);
        WebSocketDeleteHandle(server);

        let mut aborted = ptr::null_mut();
        assert_eq!(WebSocketCreateClientHandle(ptr::null(), 0, &raw mut aborted), S_OK);
        WebSocketAbortHandle(aborted);
        WebSocketDeleteHandle(aborted);
    }
}
