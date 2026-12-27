#![cfg(windows)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_LOGON_FAILURE, ERROR_PRIVILEGE_NOT_HELD, HANDLE, WAIT_OBJECT_0,
};
use windows_sys::Win32::Security::{
    DuplicateToken, DuplicateTokenEx, SecurityImpersonation, TokenPrimary, TOKEN_ALL_ACCESS,
    TOKEN_DUPLICATE, TOKEN_QUERY,
};
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, PeekMessageW, MSG, PM_NOREMOVE, WS_POPUP,
};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

unsafe extern "system" fn constant_remote_thread(_parameter: *mut core::ffi::c_void) -> u32 {
    42
}

fn wait_and_close_process(info: &PROCESS_INFORMATION) {
    unsafe {
        assert_eq!(WaitForSingleObject(info.hProcess, 5000), WAIT_OBJECT_0);
        assert_ne!(CloseHandle(info.hThread), 0);
        assert_ne!(CloseHandle(info.hProcess), 0);
    }
}

fn wait_and_close_thread(thread: HANDLE, expected_exit_code: u32) {
    unsafe {
        assert_eq!(WaitForSingleObject(thread, 5000), WAIT_OBJECT_0);
        let mut exit_code = 0u32;
        assert_ne!(GetExitCodeThread(thread, &mut exit_code), 0);
        assert_eq!(exit_code, expected_exit_code);
        assert_ne!(CloseHandle(thread), 0);
    }
}

#[test]
fn remote_thread_apis_can_create_threads_in_the_current_process() {
    unsafe {
        let mut thread_id = 0u32;
        let thread = CreateRemoteThread(
            GetCurrentProcess(),
            ptr::null(),
            0,
            Some(constant_remote_thread),
            ptr::null(),
            0,
            &mut thread_id,
        );
        assert!(!thread.is_null());
        assert_ne!(thread_id, 0);
        wait_and_close_thread(thread, 42);

        thread_id = 0;
        let thread = CreateRemoteThreadEx(
            GetCurrentProcess(),
            ptr::null(),
            0,
            Some(constant_remote_thread),
            ptr::null(),
            0,
            ptr::null_mut(),
            &mut thread_id,
        );
        assert!(!thread.is_null());
        assert_ne!(thread_id, 0);
        wait_and_close_thread(thread, 42);
    }
}

struct AttachProbe {
    ready: AtomicUsize,
    stop: AtomicUsize,
}

unsafe extern "system" fn attach_input_worker(parameter: *mut core::ffi::c_void) -> u32 {
    unsafe {
        let probe = &*(parameter as *const AttachProbe);
        let mut message = MSG::default();
        PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_NOREMOVE);
        probe.ready.store(1, Ordering::SeqCst);
        while probe.stop.load(Ordering::SeqCst) == 0 {
            Sleep(1);
        }
    }
    0
}

#[test]
fn attach_thread_input_links_two_threads_that_have_message_queues() {
    unsafe {
        let probe = AttachProbe {
            ready: AtomicUsize::new(0),
            stop: AtomicUsize::new(0),
        };
        let worker = CreateThread(
            ptr::null(),
            0,
            Some(attach_input_worker),
            &raw const probe as *const core::ffi::c_void,
            0,
            ptr::null_mut(),
        );
        assert!(!worker.is_null());

        let deadline = Instant::now() + Duration::from_secs(5);
        while probe.ready.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            std::thread::yield_now();
        }
        assert_eq!(probe.ready.load(Ordering::SeqCst), 1);

        let mut message = MSG::default();
        PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_NOREMOVE);
        let worker_id = GetThreadId(worker);
        assert_ne!(worker_id, 0);
        assert_ne!(worker_id, GetCurrentThreadId());
        assert_ne!(AttachThreadInput(GetCurrentThreadId(), worker_id, 1), 0);
        assert_ne!(AttachThreadInput(GetCurrentThreadId(), worker_id, 0), 0);

        probe.stop.store(1, Ordering::SeqCst);
        assert_eq!(WaitForSingleObject(worker, 5000), WAIT_OBJECT_0);
        assert_ne!(CloseHandle(worker), 0);
    }
}

#[test]
fn get_process_handle_from_hwnd_is_called_for_a_window_owned_by_this_process() {
    unsafe {
        let class = wide("STATIC");
        let title = wide("kikizake-threading-hwnd");
        let window = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!window.is_null());
        let process = GetProcessHandleFromHwnd(window);
        if !process.is_null() {
            assert_ne!(CloseHandle(process), 0);
        }
        assert_ne!(DestroyWindow(window), 0);
    }
}

fn duplicate_current_primary_token() -> HANDLE {
    unsafe {
        let mut process_token = ptr::null_mut();
        assert_ne!(
            OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_DUPLICATE | TOKEN_QUERY,
                &mut process_token,
            ),
            0
        );
        let mut primary_token = ptr::null_mut();
        assert_ne!(
            DuplicateTokenEx(
                process_token,
                TOKEN_ALL_ACCESS,
                ptr::null(),
                SecurityImpersonation,
                TokenPrimary,
                &mut primary_token,
            ),
            0
        );
        assert_ne!(CloseHandle(process_token), 0);
        assert!(!primary_token.is_null());
        primary_token
    }
}

#[test]
fn create_process_as_user_ansi_and_wide_launch_cmd_with_the_current_users_token() {
    unsafe {
        let token = duplicate_current_primary_token();

        let mut startup = STARTUPINFOA::default();
        startup.cb = size_of::<STARTUPINFOA>() as u32;
        let mut command = b"cmd.exe /c exit 0\0".to_vec();
        let mut info = PROCESS_INFORMATION::default();
        let created = CreateProcessAsUserA(
            token,
            ptr::null(),
            command.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            0,
            ptr::null(),
            ptr::null(),
            &startup,
            &mut info,
        );
        assert_ne!(created, 0, "CreateProcessAsUserA error {}", GetLastError());
        wait_and_close_process(&info);

        let mut startup = STARTUPINFOW::default();
        startup.cb = size_of::<STARTUPINFOW>() as u32;
        let mut command = wide("cmd.exe /c exit 0");
        let mut info = PROCESS_INFORMATION::default();
        let created = CreateProcessAsUserW(
            token,
            ptr::null(),
            command.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            0,
            ptr::null(),
            ptr::null(),
            &startup,
            &mut info,
        );
        assert_ne!(created, 0, "CreateProcessAsUserW error {}", GetLastError());
        wait_and_close_process(&info);
        assert_ne!(CloseHandle(token), 0);
    }
}

#[test]
fn create_process_with_token_and_logon_exercise_privileged_and_invalid_credential_paths() {
    unsafe {
        let token = duplicate_current_primary_token();
        let mut startup = STARTUPINFOW::default();
        startup.cb = size_of::<STARTUPINFOW>() as u32;
        let mut command = wide("cmd.exe /c exit 0");
        let mut info = PROCESS_INFORMATION::default();
        if CreateProcessWithTokenW(
            token,
            0,
            ptr::null(),
            command.as_mut_ptr(),
            0,
            ptr::null(),
            ptr::null(),
            &startup,
            &mut info,
        ) != 0
        {
            wait_and_close_process(&info);
        } else {
            assert_eq!(GetLastError(), ERROR_PRIVILEGE_NOT_HELD);
        }
        assert_ne!(CloseHandle(token), 0);

        let username = wide("zz_kikizake_no_user");
        let domain = wide(".");
        let password = wide("");
        let mut command = wide("cmd.exe /c exit 0");
        let mut startup = STARTUPINFOW::default();
        startup.cb = size_of::<STARTUPINFOW>() as u32;
        let mut info = PROCESS_INFORMATION::default();
        assert_eq!(
            CreateProcessWithLogonW(
                username.as_ptr(),
                domain.as_ptr(),
                password.as_ptr(),
                0,
                ptr::null(),
                command.as_mut_ptr(),
                0,
                ptr::null(),
                ptr::null(),
                &startup,
                &mut info,
            ),
            0
        );
        assert_eq!(GetLastError(), ERROR_LOGON_FAILURE);
    }
}

#[test]
fn set_thread_token_assigns_and_clears_an_impersonation_token() {
    unsafe {
        let mut process_token = ptr::null_mut();
        assert_ne!(
            OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_DUPLICATE | TOKEN_QUERY,
                &mut process_token,
            ),
            0
        );
        let mut impersonation_token = ptr::null_mut();
        assert_ne!(
            DuplicateToken(
                process_token,
                SecurityImpersonation,
                &mut impersonation_token
            ),
            0
        );
        assert_ne!(SetThreadToken(ptr::null(), impersonation_token), 0);
        assert_ne!(SetThreadToken(ptr::null(), ptr::null_mut()), 0);
        assert_ne!(CloseHandle(impersonation_token), 0);
        assert_ne!(CloseHandle(process_token), 0);
    }
}
