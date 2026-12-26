#![cfg(windows)]

use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::*;

struct FiberTransfer {
    main_fiber: *mut core::ffi::c_void,
    ran: usize,
}

unsafe extern "system" fn fiber_entry(parameter: *mut core::ffi::c_void) {
    let transfer = unsafe { &mut *(parameter as *mut FiberTransfer) };
    transfer.ran += 1;
    unsafe { SwitchToFiber(transfer.main_fiber) };
}

#[test]
fn fibers_round_trip_through_normal_and_extended_creation() {
    unsafe {
        assert_eq!(IsThreadAFiber(), 0);

        let mut normal = FiberTransfer {
            main_fiber: ptr::null_mut(),
            ran: 0,
        };
        let main_fiber = ConvertThreadToFiber(ptr::null());
        assert!(!main_fiber.is_null());
        assert_ne!(IsThreadAFiber(), 0);
        normal.main_fiber = main_fiber;
        let child_fiber = CreateFiber(
            0,
            Some(fiber_entry),
            &raw mut normal as *mut core::ffi::c_void,
        );
        assert!(!child_fiber.is_null());
        SwitchToFiber(child_fiber);
        assert_eq!(normal.ran, 1);
        DeleteFiber(child_fiber);
        assert_ne!(ConvertFiberToThread(), 0);
        assert_eq!(IsThreadAFiber(), 0);

        let mut extended = FiberTransfer {
            main_fiber: ptr::null_mut(),
            ran: 0,
        };
        let main_fiber = ConvertThreadToFiberEx(ptr::null(), 0);
        assert!(!main_fiber.is_null());
        assert_ne!(IsThreadAFiber(), 0);
        extended.main_fiber = main_fiber;
        let child_fiber = CreateFiberEx(
            0,
            0,
            0,
            Some(fiber_entry),
            &raw mut extended as *mut core::ffi::c_void,
        );
        assert!(!child_fiber.is_null());
        SwitchToFiber(child_fiber);
        assert_eq!(extended.ran, 1);
        DeleteFiber(child_fiber);
        assert_ne!(ConvertFiberToThread(), 0);
        assert_eq!(IsThreadAFiber(), 0);
    }
}

unsafe extern "system" fn created_thread_entry(parameter: *mut core::ffi::c_void) -> u32 {
    unsafe { &*(parameter as *const AtomicUsize) }.store(1, Ordering::SeqCst);
    42
}

#[test]
fn created_threads_suspend_resume_and_return_an_exit_code() {
    unsafe {
        let probe = AtomicUsize::new(0);
        let mut thread_id = 0u32;
        let thread = CreateThread(
            ptr::null(),
            0,
            Some(created_thread_entry),
            &raw const probe as *const AtomicUsize as *const core::ffi::c_void,
            THREAD_CREATE_SUSPENDED,
            &mut thread_id,
        );
        assert!(!thread.is_null());
        assert_ne!(thread_id, 0);
        assert_ne!(SuspendThread(thread), u32::MAX);
        assert_ne!(ResumeThread(thread), u32::MAX);
        assert_ne!(ResumeThread(thread), u32::MAX);
        assert_eq!(WaitForSingleObject(thread, 1000), WAIT_OBJECT_0);
        assert_eq!(probe.load(Ordering::SeqCst), 1);
        let mut exit_code = 0u32;
        assert_ne!(GetExitCodeThread(thread, &mut exit_code), 0);
        assert_eq!(exit_code, 42);
        assert_ne!(CloseHandle(thread), 0);
    }
}

fn close_process_handles(info: &PROCESS_INFORMATION) {
    unsafe {
        assert_ne!(CloseHandle(info.hThread), 0);
        assert_ne!(CloseHandle(info.hProcess), 0);
    }
}

fn assert_terminated_gui_process(info: &PROCESS_INFORMATION) {
    unsafe {
        assert_eq!(WaitForInputIdle(info.hProcess, 5000), 0);
        assert_ne!(TerminateProcess(info.hProcess, 9), 0);
        assert_eq!(WaitForSingleObject(info.hProcess, 5000), WAIT_OBJECT_0);
        let mut exit_code = 0u32;
        assert_ne!(GetExitCodeProcess(info.hProcess, &mut exit_code), 0);
        assert_eq!(exit_code, 9);
    }
}

#[test]
fn ansi_and_wide_process_creation_launch_input_idle_processes() {
    unsafe {
        let mut startup = STARTUPINFOA::default();
        startup.cb = size_of::<STARTUPINFOA>() as u32;
        let mut command = b"winver.exe\0".to_vec();
        let mut info = PROCESS_INFORMATION::default();
        assert_ne!(
            CreateProcessA(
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
            ),
            0
        );
        assert_ne!(info.dwProcessId, 0);
        assert_ne!(info.dwThreadId, 0);
        assert_terminated_gui_process(&info);
        close_process_handles(&info);

        let mut startup = STARTUPINFOW::default();
        startup.cb = size_of::<STARTUPINFOW>() as u32;
        let mut command: Vec<u16> = "winver.exe"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut info = PROCESS_INFORMATION::default();
        assert_ne!(
            CreateProcessW(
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
            ),
            0
        );
        assert_ne!(info.dwProcessId, 0);
        assert_ne!(info.dwThreadId, 0);
        assert_terminated_gui_process(&info);
        close_process_handles(&info);
    }
}
