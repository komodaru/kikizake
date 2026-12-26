#![cfg(windows)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_INVALID_FUNCTION, ERROR_IO_PENDING, ERROR_NOT_FOUND, GENERIC_READ, GENERIC_WRITE,
    GetLastError, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CREATE_ALWAYS, CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING, WriteFile,
};
use windows_sys::Win32::System::IO::*;

unsafe extern "system" {
    fn GetCurrentThread() -> HANDLE;
}

static CALLBACK_COUNT: AtomicUsize = AtomicUsize::new(0);
static CALLBACK_ERROR: AtomicUsize = AtomicUsize::new(usize::MAX);
static CALLBACK_BYTES: AtomicUsize = AtomicUsize::new(usize::MAX);

unsafe extern "system" fn overlapped_completion(error: u32, bytes: u32, _overlapped: *mut OVERLAPPED) {
    CALLBACK_ERROR.store(error as usize, Ordering::SeqCst);
    CALLBACK_BYTES.store(bytes as usize, Ordering::SeqCst);
    CALLBACK_COUNT.fetch_add(1, Ordering::SeqCst);
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

#[test]
fn completion_port_posts_and_receives_single_and_multiple_packets() {
    unsafe {
        let port = CreateIoCompletionPort(INVALID_HANDLE_VALUE, ptr::null_mut(), 0, 1);
        assert!(!port.is_null());
        assert_ne!(port, INVALID_HANDLE_VALUE);

        assert_ne!(PostQueuedCompletionStatus(port, 0x1234, 0x5678, ptr::null()), 0);
        let mut bytes = 0u32;
        let mut key = 0usize;
        let mut overlapped = ptr::null_mut();
        assert_ne!(
            GetQueuedCompletionStatus(port, &mut bytes, &mut key, &mut overlapped, 1000),
            0
        );
        assert_eq!(bytes, 0x1234);
        assert_eq!(key, 0x5678);
        assert!(overlapped.is_null());

        assert_ne!(PostQueuedCompletionStatus(port, 1, 10, ptr::null()), 0);
        assert_ne!(PostQueuedCompletionStatus(port, 2, 20, ptr::null()), 0);
        let mut entries = [OVERLAPPED_ENTRY::default(), OVERLAPPED_ENTRY::default()];
        let mut removed = 0u32;
        assert_ne!(
            GetQueuedCompletionStatusEx(port, entries.as_mut_ptr(), entries.len() as u32, &mut removed, 1000, 0),
            0
        );
        assert_eq!(removed, 2);
        assert_eq!(entries[0].dwNumberOfBytesTransferred, 1);
        assert_eq!(entries[0].lpCompletionKey, 10);
        assert!(entries[0].lpOverlapped.is_null());
        assert_eq!(entries[1].dwNumberOfBytesTransferred, 2);
        assert_eq!(entries[1].lpCompletionKey, 20);
        assert!(entries[1].lpOverlapped.is_null());

        assert_ne!(CloseHandle(port), 0);
    }
}

#[test]
fn overlapped_file_completion_cancel_and_control_surfaces_execute() {
    unsafe {
        let nul_text = wide(r"\\.\NUL");
        let nul = CreateFileW(
            nul_text.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null(),
            OPEN_EXISTING,
            0,
            ptr::null_mut(),
        );
        assert_ne!(nul, INVALID_HANDLE_VALUE);
        assert!(!nul.is_null());
        let mut control_bytes = u32::MAX;
        assert_eq!(
            DeviceIoControl(
                nul,
                0,
                ptr::null(),
                0,
                ptr::null_mut(),
                0,
                &mut control_bytes,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(GetLastError(), ERROR_INVALID_FUNCTION);
        assert_ne!(CloseHandle(nul), 0);

        let path = std::env::temp_dir().join(format!("kikizake-overlapped-{}.bin", std::process::id()));
        let path_text = wide(&path.to_string_lossy());
        let file = CreateFileW(
            path_text.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            ptr::null(),
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED,
            ptr::null_mut(),
        );
        assert_ne!(file, INVALID_HANDLE_VALUE);
        assert!(!file.is_null());

        CALLBACK_COUNT.store(0, Ordering::SeqCst);
        CALLBACK_ERROR.store(usize::MAX, Ordering::SeqCst);
        CALLBACK_BYTES.store(usize::MAX, Ordering::SeqCst);
        assert_ne!(BindIoCompletionCallback(file, Some(overlapped_completion), 0), 0);

        let data: Vec<u8> = (0..64 * 1024).map(|i| (i * 31 % 251) as u8).collect();
        let mut overlapped = OVERLAPPED::default();
        let mut immediate = 0u32;
        let write_result = WriteFile(
            file,
            data.as_ptr(),
            data.len() as u32,
            &mut immediate,
            &mut overlapped,
        );
        if write_result == 0 {
            assert_eq!(GetLastError(), ERROR_IO_PENDING);
        }

        let mut transferred = 0u32;
        assert_ne!(GetOverlappedResult(file, &overlapped, &mut transferred, 1), 0);
        assert_eq!(transferred as usize, data.len());
        let mut transferred_ex = 0u32;
        assert_ne!(
            GetOverlappedResultEx(file, &overlapped, &mut transferred_ex, 1000, 0),
            0
        );
        assert_eq!(transferred_ex as usize, data.len());

        for _ in 0..1000 {
            if CALLBACK_COUNT.load(Ordering::SeqCst) != 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(CALLBACK_COUNT.load(Ordering::SeqCst), 1);
        assert_eq!(CALLBACK_ERROR.load(Ordering::SeqCst), 0);
        assert_eq!(CALLBACK_BYTES.load(Ordering::SeqCst), data.len());

        assert_ne!(CancelIo(file), 0);
        assert_eq!(CancelIoEx(file, &overlapped), 0);
        assert_eq!(GetLastError(), ERROR_NOT_FOUND);
        assert_eq!(CancelSynchronousIo(GetCurrentThread()), 0);
        assert_eq!(GetLastError(), ERROR_NOT_FOUND);

        assert_ne!(CloseHandle(file), 0);
        let _ = std::fs::remove_file(path);
    }
}
