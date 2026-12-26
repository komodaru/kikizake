#![cfg(windows)]

use std::ptr;
use std::thread;

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_PIPE_CONNECTED, ERROR_PIPE_LOCAL, GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE,
    INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Security::RevertToSelf;
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FlushFileBuffers, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows_sys::Win32::System::Pipes::*;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn pipe_name(text: &str) -> (Vec<u16>, Vec<u8>) {
    (wide(text), text.bytes().chain(Some(0)).collect())
}

fn accept_connected(result: i32, error: u32) {
    assert!(result != 0 || error == ERROR_PIPE_CONNECTED);
}

unsafe fn write_message(handle: HANDLE, message: &[u8]) {
    unsafe {
        let mut written = 0u32;
        assert_ne!(
            WriteFile(
                handle,
                message.as_ptr().cast(),
                message.len() as u32,
                &mut written,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(written as usize, message.len());
    }
}

unsafe fn read_message(handle: HANDLE, buffer: &mut [u8]) -> usize {
    unsafe {
        let mut read = 0u32;
        assert_ne!(
            ReadFile(
                handle,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
                ptr::null_mut(),
            ),
            0
        );
        read as usize
    }
}

#[test]
fn anonymous_pipe_create_write_peek_and_read_roundtrip() {
    unsafe {
        let mut read_handle = ptr::null_mut();
        let mut write_handle = ptr::null_mut();
        assert_ne!(CreatePipe(&mut read_handle, &mut write_handle, ptr::null(), 0), 0);
        assert!(!read_handle.is_null());
        assert!(!write_handle.is_null());

        let message = b"anonymous pipe payload";
        write_message(write_handle, message);

        let mut peeked = [0u8; 64];
        let mut peek_read = 0u32;
        let mut available = 0u32;
        let mut _left_in_message = 0u32;
        assert_ne!(
            PeekNamedPipe(
                read_handle,
                peeked.as_mut_ptr().cast(),
                peeked.len() as u32,
                &mut peek_read,
                &mut available,
                &mut _left_in_message,
            ),
            0
        );
        assert_eq!(peek_read as usize, message.len());
        assert_eq!(available as usize, message.len());
        assert_eq!(&peeked[..message.len()], message);

        let mut output = [0u8; 64];
        let read = read_message(read_handle, &mut output);
        assert_eq!(&output[..read], message);
        assert_ne!(CloseHandle(read_handle), 0);
        assert_ne!(CloseHandle(write_handle), 0);
    }
}

#[test]
fn named_pipe_connection_queries_state_ids_impersonation_and_transaction_execute() {
    unsafe {
        let text = format!(r"\\.\pipe\kikizake-query-{}", std::process::id());
        let (name_wide, name_ansi) = pipe_name(&text);
        let server = CreateNamedPipeW(
            name_wide.as_ptr(),
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            4,
            512,
            512,
            1000,
            ptr::null(),
        );
        assert_ne!(server, INVALID_HANDLE_VALUE);
        assert!(!server.is_null());

        let server_bits = server as usize;
        let connect_thread = thread::spawn(move || {
            let server = server_bits as HANDLE;
            let result = ConnectNamedPipe(server, ptr::null_mut());
            let error = GetLastError();
            (result, error)
        });
        assert_ne!(WaitNamedPipeA(name_ansi.as_ptr(), 1000), 0);
        assert_ne!(WaitNamedPipeW(name_wide.as_ptr(), 1000), 0);
        let client = CreateFileW(
            name_wide.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            ptr::null_mut(),
        );
        assert_ne!(client, INVALID_HANDLE_VALUE);
        assert!(!client.is_null());
        let (connect_result, connect_error) = connect_thread.join().expect("ConnectNamedPipe thread");
        accept_connected(connect_result, connect_error);

        let mut flags = 0u32;
        let mut out_size = 0u32;
        let mut in_size = 0u32;
        let mut max_instances = 0u32;
        assert_ne!(GetNamedPipeInfo(server, &mut flags, &mut out_size, &mut in_size, &mut max_instances), 0);
        assert_ne!(flags & PIPE_SERVER_END, 0);
        assert_ne!(flags & PIPE_TYPE_MESSAGE, 0);
        assert_eq!(out_size, 512);
        assert_eq!(in_size, 512);
        assert_eq!(max_instances, 4);
        assert_ne!(GetNamedPipeInfo(client, &mut flags, &mut out_size, &mut in_size, &mut max_instances), 0);
        assert_eq!(flags & PIPE_SERVER_END, 0);
        assert_ne!(flags & PIPE_TYPE_MESSAGE, 0);

        let mut state = 0u32;
        let mut instances = 0u32;
        assert_ne!(
            GetNamedPipeHandleStateW(
                server,
                &mut state,
                &mut instances,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            ),
            0
        );
        assert_ne!(state & PIPE_READMODE_MESSAGE, 0);
        assert_eq!(instances, 1);
        assert_ne!(
            GetNamedPipeHandleStateA(
                client,
                &mut state,
                &mut instances,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            ),
            0
        );
        assert_eq!(instances, 1);

        let message_mode = PIPE_READMODE_MESSAGE;
        assert_ne!(SetNamedPipeHandleState(client, &message_mode, ptr::null(), ptr::null()), 0);
        state = 0;
        assert_ne!(
            GetNamedPipeHandleStateA(
                client,
                &mut state,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            ),
            0
        );
        assert_ne!(state & PIPE_READMODE_MESSAGE, 0);

        let mut client_pid = 0u32;
        let mut server_pid = 0u32;
        let mut client_session = u32::MAX;
        let mut server_session = u32::MAX;
        assert_ne!(GetNamedPipeClientProcessId(server, &mut client_pid), 0);
        assert_ne!(GetNamedPipeServerProcessId(server, &mut server_pid), 0);
        assert_ne!(GetNamedPipeClientSessionId(server, &mut client_session), 0);
        assert_ne!(GetNamedPipeServerSessionId(server, &mut server_session), 0);
        assert_eq!(client_pid, std::process::id());
        assert_eq!(server_pid, std::process::id());
        assert_eq!(client_session, server_session);

        let mut computer_a = [0u8; 256];
        let computer_a_result =
            GetNamedPipeClientComputerNameA(server, computer_a.as_mut_ptr().cast(), computer_a.len() as u32);
        if computer_a_result == 0 {
            assert_eq!(GetLastError(), ERROR_PIPE_LOCAL);
        }
        let mut computer_w = [0u16; 256];
        let computer_w_result =
            GetNamedPipeClientComputerNameW(server, computer_w.as_mut_ptr(), computer_w.len() as u32);
        if computer_w_result == 0 {
            assert_eq!(GetLastError(), ERROR_PIPE_LOCAL);
        }

        write_message(client, b"pipe-impersonation-request");
        let mut peeked = [0u8; 64];
        let mut peek_read = 0u32;
        let mut available = 0u32;
        let mut left_in_message = u32::MAX;
        assert_ne!(
            PeekNamedPipe(
                server,
                peeked.as_mut_ptr().cast(),
                peeked.len() as u32,
                &mut peek_read,
                &mut available,
                &mut left_in_message,
            ),
            0
        );
        assert_eq!(peek_read as usize, b"pipe-impersonation-request".len());
        assert_eq!(available as usize, b"pipe-impersonation-request".len());
        assert_eq!(left_in_message, 0);
        assert_eq!(&peeked[..peek_read as usize], b"pipe-impersonation-request");

        let mut input = [0u8; 64];
        let read = read_message(server, &mut input);
        assert_eq!(&input[..read], b"pipe-impersonation-request");
        assert_ne!(ImpersonateNamedPipeClient(server), 0);
        assert_ne!(RevertToSelf(), 0);

        let server_bits = server as usize;
        let transaction_thread = thread::spawn(move || {
            let server = server_bits as HANDLE;
            let mut input = [0u8; 64];
            let read = read_message(server, &mut input);
            let request = input[..read].to_vec();
            write_message(server, b"pipe-transaction-response");
            request
        });
        let transaction_request = b"pipe-transaction-request";
        let mut transaction_output = [0u8; 64];
        let mut transaction_read = 0u32;
        assert_ne!(
            TransactNamedPipe(
                client,
                transaction_request.as_ptr().cast(),
                transaction_request.len() as u32,
                transaction_output.as_mut_ptr().cast(),
                transaction_output.len() as u32,
                &mut transaction_read,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(&transaction_output[..transaction_read as usize], b"pipe-transaction-response");
        let server_request = transaction_thread.join().expect("TransactNamedPipe server thread");
        assert_eq!(server_request.as_slice(), transaction_request);

        assert_ne!(CloseHandle(client), 0);
        assert_ne!(DisconnectNamedPipe(server), 0);
        assert_ne!(CloseHandle(server), 0);
    }
}

#[test]
fn call_named_pipe_wide_and_ascii_complete_message_transactions() {
    unsafe {
        let text = format!(r"\\.\pipe\kikizake-call-{}", std::process::id());
        let (name_wide, name_ansi) = pipe_name(&text);
        let server = CreateNamedPipeA(
            name_ansi.as_ptr(),
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            512,
            512,
            1000,
            ptr::null(),
        );
        assert_ne!(server, INVALID_HANDLE_VALUE);
        assert!(!server.is_null());

        let server_bits = server as usize;
        let server_thread = thread::spawn(move || {
            let server = server_bits as HANDLE;
            for (expected, response) in [
                (b"wide-request".as_slice(), b"wide-response".as_slice()),
                (b"ansi-request".as_slice(), b"ansi-response".as_slice()),
            ] {
                let connected = ConnectNamedPipe(server, ptr::null_mut());
                accept_connected(connected, GetLastError());
                let mut input = [0u8; 64];
                let read = read_message(server, &mut input);
                assert_eq!(&input[..read], expected);
                write_message(server, response);
                assert_ne!(FlushFileBuffers(server), 0);
                assert_ne!(DisconnectNamedPipe(server), 0);
            }
        });

        let wide_request = b"wide-request";
        let mut wide_output = [0u8; 64];
        let mut wide_read = 0u32;
        assert_ne!(
            CallNamedPipeW(
                name_wide.as_ptr(),
                wide_request.as_ptr().cast(),
                wide_request.len() as u32,
                wide_output.as_mut_ptr().cast(),
                wide_output.len() as u32,
                &mut wide_read,
                2000,
            ),
            0
        );
        assert_eq!(&wide_output[..wide_read as usize], b"wide-response");

        let ansi_request = b"ansi-request";
        let mut ansi_output = [0u8; 64];
        let mut ansi_read = 0u32;
        assert_ne!(
            CallNamedPipeA(
                name_ansi.as_ptr(),
                ansi_request.as_ptr().cast(),
                ansi_request.len() as u32,
                ansi_output.as_mut_ptr().cast(),
                ansi_output.len() as u32,
                &mut ansi_read,
                2000,
            ),
            0
        );
        assert_eq!(&ansi_output[..ansi_read as usize], b"ansi-response");
        server_thread.join().expect("CallNamedPipe server thread");
        assert_ne!(CloseHandle(server), 0);
    }
}
