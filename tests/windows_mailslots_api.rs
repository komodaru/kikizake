#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_WRITE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, OPEN_EXISTING, ReadFile, WriteFile,
};
use windows_sys::Win32::System::Mailslots::*;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

#[test]
fn mailslot_ansi_and_wide_servers_accept_info_changes_and_messages() {
    unsafe {
        let base = format!("kikizake-mailslot-{}", std::process::id());
        let ansi_name = format!(r"\\.\mailslot\{}-ansi", base) + "\0";
        let server_a = CreateMailslotA(ansi_name.as_ptr(), 256, 50, ptr::null());
        assert_ne!(server_a, INVALID_HANDLE_VALUE);
        assert!(!server_a.is_null());

        let mut max_size = 0u32;
        let mut next_size = 0u32;
        let mut count = u32::MAX;
        let mut timeout = 0u32;
        assert_ne!(
            GetMailslotInfo(server_a, &mut max_size, &mut next_size, &mut count, &mut timeout),
            0
        );
        assert_eq!(max_size, 256);
        assert_eq!(next_size, u32::MAX);
        assert_eq!(count, 0);
        assert_eq!(timeout, 50);
        assert_ne!(SetMailslotInfo(server_a, 75), 0);
        timeout = 0;
        assert_ne!(
            GetMailslotInfo(server_a, &mut max_size, &mut next_size, &mut count, &mut timeout),
            0
        );
        assert_eq!(timeout, 75);
        assert_ne!(CloseHandle(server_a), 0);

        let wide_text = format!(r"\\.\mailslot\{}-wide", base);
        let wide_name = wide(&wide_text);
        let server_w = CreateMailslotW(wide_name.as_ptr(), 512, 100, ptr::null());
        assert_ne!(server_w, INVALID_HANDLE_VALUE);
        assert!(!server_w.is_null());

        let client = CreateFileW(
            wide_name.as_ptr(),
            GENERIC_WRITE,
            FILE_SHARE_READ,
            ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            ptr::null_mut(),
        );
        assert_ne!(client, INVALID_HANDLE_VALUE);
        assert!(!client.is_null());

        let message = b"kikizake mailslot round trip";
        let mut written = 0u32;
        assert_ne!(
            WriteFile(
                client,
                message.as_ptr(),
                message.len() as u32,
                &mut written,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(written as usize, message.len());

        max_size = 0;
        next_size = 0;
        count = 0;
        timeout = 0;
        assert_ne!(
            GetMailslotInfo(server_w, &mut max_size, &mut next_size, &mut count, &mut timeout),
            0
        );
        assert_eq!(max_size, 512);
        assert_eq!(next_size as usize, message.len());
        assert_eq!(count, 1);
        assert_eq!(timeout, 100);

        assert_ne!(SetMailslotInfo(server_w, 250), 0);
        timeout = 0;
        assert_ne!(
            GetMailslotInfo(server_w, &mut max_size, &mut next_size, &mut count, &mut timeout),
            0
        );
        assert_eq!(timeout, 250);
        assert_eq!(count, 1);

        let mut buffer = [0u8; 512];
        let mut read = 0u32;
        assert_ne!(
            ReadFile(
                server_w,
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                &mut read,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(read as usize, message.len());
        assert_eq!(&buffer[..read as usize], message);

        count = u32::MAX;
        next_size = 0;
        assert_ne!(
            GetMailslotInfo(server_w, &mut max_size, &mut next_size, &mut count, &mut timeout),
            0
        );
        assert_eq!(count, 0);
        assert_eq!(next_size, u32::MAX);

        assert_ne!(CloseHandle(client), 0);
        assert_ne!(CloseHandle(server_w), 0);
    }
}
