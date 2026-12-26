#![cfg(windows)]

use std::ptr;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_PIPE_CONNECTED, ERROR_PIPE_LOCAL, GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Security::RevertToSelf;
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows_sys::Win32::System::Pipes::*;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

type EchoResult = (u32, u32, u32, u32);

fn spawn_pipe_echo(server: HANDLE, response: &'static [u8], connect: bool) -> mpsc::Receiver<EchoResult> {
    let (tx, rx) = mpsc::channel();
    let server_raw = server as usize;
    thread::spawn(move || unsafe {
        let server = server_raw as HANDLE;
        let connected = !connect || ConnectNamedPipe(server, ptr::null_mut()) != 0 || GetLastError() == ERROR_PIPE_CONNECTED;
        let mut request = [0u8; 128];
        let mut read = 0u32;
        let read_ok = if connected {
            ReadFile(
                server,
                request.as_mut_ptr(),
                request.len() as u32,
                &mut read,
                ptr::null_mut(),
            )
        } else {
            0
        };
        let mut written = 0u32;
        let write_ok = if read_ok != 0 {
            WriteFile(
                server,
                response.as_ptr(),
                response.len() as u32,
                &mut written,
                ptr::null_mut(),
            )
        } else {
            0
        };
        let _ = tx.send((read_ok as u32, read, write_ok as u32, written));
    });
    rx
}

fn assert_pipe_echo(rx: &mpsc::Receiver<EchoResult>, response_len: usize) {
    match rx.recv_timeout(Duration::from_secs(3)) {
        Ok((read_ok, read, write_ok, written)) => {
            assert_ne!(read_ok, 0);
            assert!(read > 0);
            assert_ne!(write_ok, 0);
            assert_eq!(written as usize, response_len);
        }
        Err(error) => panic!("pipe echo server did not finish: {error}"),
    }
}

#[test]
fn anonymous_pipe_peek_info_and_roundtrip_execute() {
    unsafe {
        let mut read_pipe = ptr::null_mut();
        let mut write_pipe = ptr::null_mut();
        assert_ne!(CreatePipe(&mut read_pipe, &mut write_pipe, ptr::null(), 0), 0);
        assert!(!read_pipe.is_null());
        assert!(!write_pipe.is_null());

        let mut flags = 0;
        let mut out_buffer_size = 0;
        let mut in_buffer_size = 0;
        let mut max_instances = 0;
        assert_ne!(
            GetNamedPipeInfo(
                read_pipe,
                &mut flags,
                &mut out_buffer_size,
                &mut in_buffer_size,
                &mut max_instances,
            ),
            0
        );

        let message = b"kikizake anonymous pipe";
        let mut written = 0u32;
        assert_ne!(
            WriteFile(
                write_pipe,
                message.as_ptr(),
                message.len() as u32,
                &mut written,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(written as usize, message.len());

        let mut peeked = [0u8; 64];
        let mut peek_read = 0u32;
        let mut available = 0u32;
        let mut left = u32::MAX;
        assert_ne!(
            PeekNamedPipe(
                read_pipe,
                peeked.as_mut_ptr() as *mut core::ffi::c_void,
                peeked.len() as u32,
                &mut peek_read,
                &mut available,
                &mut left,
            ),
            0
        );
        assert_eq!(peek_read as usize, message.len());
        assert_eq!(available as usize, message.len());
        assert_eq!(&peeked[..peek_read as usize], message);

        let mut buffer = [0u8; 64];
        let mut read = 0u32;
        assert_ne!(
            ReadFile(
                read_pipe,
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                &mut read,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(read as usize, message.len());
        assert_eq!(&buffer[..read as usize], message);

        assert_ne!(CloseHandle(read_pipe), 0);
        assert_ne!(CloseHandle(write_pipe), 0);
    }
}

#[test]
fn named_pipe_transact_state_identity_and_impersonation_execute() {
    unsafe {
        let pipe_text = format!(r"\\.\pipe\kikizake-pipes-{}-transact", std::process::id());
        let pipe_name = wide(&pipe_text);
        let server = CreateNamedPipeW(
            pipe_name.as_ptr(),
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            256,
            256,
            1000,
            ptr::null(),
        );
        assert_ne!(server, INVALID_HANDLE_VALUE);
        assert!(!server.is_null());

        assert_ne!(WaitNamedPipeW(pipe_name.as_ptr(), 1000), 0);
        let client = CreateFileW(
            pipe_name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            ptr::null_mut(),
        );
        assert_ne!(client, INVALID_HANDLE_VALUE);
        assert!(!client.is_null());

        let connected = ConnectNamedPipe(server, ptr::null_mut());
        assert!(connected != 0 || GetLastError() == ERROR_PIPE_CONNECTED);

        let mut flags = 0;
        let mut out_buffer_size = 0;
        let mut in_buffer_size = 0;
        let mut max_instances = 0;
        assert_ne!(
            GetNamedPipeInfo(
                server,
                &mut flags,
                &mut out_buffer_size,
                &mut in_buffer_size,
                &mut max_instances,
            ),
            0
        );
        assert_ne!(flags & PIPE_SERVER_END, 0);
        assert_ne!(flags & PIPE_TYPE_MESSAGE, 0);
        assert_eq!(max_instances, 1);

        let mut state = 0;
        let mut instances = 0;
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
        assert_eq!(instances, 1);

        let mut state_a = 0;
        let mut instances_a = 0;
        assert_ne!(
            GetNamedPipeHandleStateA(
                client,
                &mut state_a,
                &mut instances_a,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            ),
            0
        );
        assert_eq!(instances_a, 1);

        let byte_mode = PIPE_READMODE_BYTE | PIPE_WAIT;
        assert_ne!(
            SetNamedPipeHandleState(client, &byte_mode, ptr::null(), ptr::null()),
            0
        );
        assert_ne!(
            GetNamedPipeHandleStateA(
                client,
                &mut state_a,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                0,
            ),
            0
        );
        assert_eq!(state_a & PIPE_READMODE_MESSAGE, 0);
        let mode = PIPE_READMODE_MESSAGE | PIPE_WAIT;
        assert_ne!(
            SetNamedPipeHandleState(client, &mode, ptr::null(), ptr::null()),
            0
        );

        let mut total_available = u32::MAX;
        assert_ne!(
            PeekNamedPipe(
                client,
                ptr::null_mut(),
                0,
                ptr::null_mut(),
                &mut total_available,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(total_available, 0);

        let echo = spawn_pipe_echo(server, b"pong", false);
        let request = b"ping";
        let mut response = [0u8; 128];
        let mut response_read = 0u32;
        assert_ne!(
            TransactNamedPipe(
                client,
                request.as_ptr() as *const core::ffi::c_void,
                request.len() as u32,
                response.as_mut_ptr() as *mut core::ffi::c_void,
                response.len() as u32,
                &mut response_read,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(response_read, 4);
        assert_eq!(&response[..response_read as usize], b"pong");
        assert_pipe_echo(&echo, 4);

        let mut user_w = [0u16; 256];
        assert_ne!(
            GetNamedPipeHandleStateW(
                server,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                user_w.as_mut_ptr(),
                user_w.len() as u32,
            ),
            0
        );
        assert!(user_w.iter().any(|word| *word != 0));
        let mut user_a = [0u8; 256];
        assert_ne!(
            GetNamedPipeHandleStateA(
                server,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                user_a.as_mut_ptr(),
                user_a.len() as u32,
            ),
            0
        );
        assert!(user_a.iter().any(|byte| *byte != 0));

        let mut client_process = 0u32;
        assert_ne!(GetNamedPipeClientProcessId(server, &mut client_process), 0);
        assert_eq!(client_process, std::process::id());
        let mut client_session = u32::MAX;
        assert_ne!(GetNamedPipeClientSessionId(server, &mut client_session), 0);

        let mut server_process = 0u32;
        assert_ne!(GetNamedPipeServerProcessId(client, &mut server_process), 0);
        assert_eq!(server_process, std::process::id());
        let mut server_session = u32::MAX;
        assert_ne!(GetNamedPipeServerSessionId(client, &mut server_session), 0);
        assert_eq!(server_session, client_session);

        let mut computer_a = [0u8; 256];
        assert_eq!(
            GetNamedPipeClientComputerNameA(server, computer_a.as_mut_ptr(), computer_a.len() as u32),
            0
        );
        assert_eq!(GetLastError(), ERROR_PIPE_LOCAL);
        let mut computer_w = [0u16; 256];
        assert_eq!(
            GetNamedPipeClientComputerNameW(server, computer_w.as_mut_ptr(), computer_w.len() as u32),
            0
        );
        assert_eq!(GetLastError(), ERROR_PIPE_LOCAL);

        assert_ne!(ImpersonateNamedPipeClient(server), 0);
        assert_ne!(RevertToSelf(), 0);

        assert_ne!(DisconnectNamedPipe(server), 0);
        assert_ne!(CloseHandle(client), 0);
        assert_ne!(CloseHandle(server), 0);
    }
}

#[test]
fn named_pipe_call_and_wait_entry_points_roundtrip() {
    unsafe {
        let base = format!("kikizake-pipes-{}", std::process::id());

        let ansi_text = format!(r"\\.\pipe\{}-ansi", base) + "\0";
        let server_a = CreateNamedPipeA(
            ansi_text.as_ptr(),
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            256,
            256,
            1000,
            ptr::null(),
        );
        assert_ne!(server_a, INVALID_HANDLE_VALUE);
        assert!(!server_a.is_null());
        let echo_a = spawn_pipe_echo(server_a, b"ansi-pong", true);
        assert_ne!(WaitNamedPipeA(ansi_text.as_ptr(), 1000), 0);
        let request_a = b"ansi-ping";
        let mut response_a = [0u8; 128];
        let mut read_a = 0u32;
        assert_ne!(
            CallNamedPipeA(
                ansi_text.as_ptr(),
                request_a.as_ptr() as *const core::ffi::c_void,
                request_a.len() as u32,
                response_a.as_mut_ptr() as *mut core::ffi::c_void,
                response_a.len() as u32,
                &mut read_a,
                1000,
            ),
            0
        );
        assert_eq!(read_a, 9);
        assert_eq!(&response_a[..read_a as usize], b"ansi-pong");
        assert_pipe_echo(&echo_a, 9);
        assert_ne!(DisconnectNamedPipe(server_a), 0);
        assert_ne!(CloseHandle(server_a), 0);

        let wide_text = format!(r"\\.\pipe\{}-wide", base);
        let wide_name = wide(&wide_text);
        let server_w = CreateNamedPipeW(
            wide_name.as_ptr(),
            PIPE_ACCESS_DUPLEX,
            PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            256,
            256,
            1000,
            ptr::null(),
        );
        assert_ne!(server_w, INVALID_HANDLE_VALUE);
        assert!(!server_w.is_null());
        let echo_w = spawn_pipe_echo(server_w, b"wide-pong", true);
        assert_ne!(WaitNamedPipeW(wide_name.as_ptr(), 1000), 0);
        let request_w = b"wide-ping";
        let mut response_w = [0u8; 128];
        let mut read_w = 0u32;
        assert_ne!(
            CallNamedPipeW(
                wide_name.as_ptr(),
                request_w.as_ptr() as *const core::ffi::c_void,
                request_w.len() as u32,
                response_w.as_mut_ptr() as *mut core::ffi::c_void,
                response_w.len() as u32,
                &mut read_w,
                1000,
            ),
            0
        );
        assert_eq!(read_w, 9);
        assert_eq!(&response_w[..read_w as usize], b"wide-pong");
        assert_pipe_echo(&echo_w, 9);
        assert_ne!(DisconnectNamedPipe(server_w), 0);
        assert_ne!(CloseHandle(server_w), 0);
    }
}
