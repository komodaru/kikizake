#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_INSUFFICIENT_BUFFER, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::SystemInformation::GROUP_AFFINITY;
use windows_sys::Win32::System::Threading::*;

#[test]
fn proc_thread_attribute_lists_initialize_update_and_delete() {
    unsafe {
        let mut size = 0usize;
        assert_eq!(
            InitializeProcThreadAttributeList(ptr::null_mut(), 1, 0, &mut size),
            0
        );
        assert_eq!(GetLastError(), ERROR_INSUFFICIENT_BUFFER);
        assert!(size > 0);

        let mut storage = vec![0u128; size.div_ceil(size_of::<u128>())];
        let list = storage.as_mut_ptr() as *mut core::ffi::c_void;
        assert_ne!(InitializeProcThreadAttributeList(list, 1, 0, &mut size), 0);
        let preferred_node = 0u16;
        assert_ne!(
            UpdateProcThreadAttribute(
                list,
                0,
                PROC_THREAD_ATTRIBUTE_PREFERRED_NODE as usize,
                &raw const preferred_node as *const core::ffi::c_void,
                size_of::<u16>(),
                ptr::null_mut(),
                ptr::null(),
            ),
            0
        );
        DeleteProcThreadAttributeList(list);
    }
}

#[test]
fn numa_node_processor_masks_are_reported_in_legacy_and_grouped_forms() {
    unsafe {
        let mut mask = GROUP_AFFINITY::default();
        assert_ne!(GetNumaNodeProcessorMaskEx(0, &mut mask), 0);
        assert_ne!(mask.Mask, 0);

        let mut required = 0u16;
        assert_eq!(
            GetNumaNodeProcessorMask2(0, ptr::null_mut(), 0, &mut required),
            0
        );
        assert_eq!(GetLastError(), ERROR_INSUFFICIENT_BUFFER);
        assert!(required > 0);
        let mut masks = vec![GROUP_AFFINITY::default(); required as usize];
        assert_ne!(
            GetNumaNodeProcessorMask2(0, masks.as_mut_ptr(), required, &mut required),
            0
        );
        assert!(required >= 1);
        assert!(masks[..required as usize]
            .iter()
            .any(|entry| entry.Mask != 0));
    }
}

#[test]
fn winexec_launches_a_short_lived_command() {
    unsafe {
        let result = WinExec(b"cmd.exe /c exit 0\0".as_ptr(), 0);
        assert!(result > 31);
    }
}

#[cfg(target_arch = "x86_64")]
#[test]
fn wow64_suspend_thread_suspends_a_wow64_child_thread() {
    unsafe {
        let mut startup = STARTUPINFOA::default();
        startup.cb = size_of::<STARTUPINFOA>() as u32;
        let mut command = b"\"C:/Windows/SysWOW64/cmd.exe\" /c timeout /t 30 /nobreak\0".to_vec();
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

        let suspend_result = Wow64SuspendThread(info.hThread);
        assert_ne!(suspend_result, u32::MAX);
        assert_ne!(ResumeThread(info.hThread), u32::MAX);
        assert_ne!(TerminateProcess(info.hProcess, 9), 0);
        assert_eq!(WaitForSingleObject(info.hProcess, 5000), WAIT_OBJECT_0);
        assert_ne!(CloseHandle(info.hThread), 0);
        assert_ne!(CloseHandle(info.hProcess), 0);
    }
}

#[cfg(target_arch = "x86")]
#[test]
fn wow64_suspend_thread_reports_unsupported_or_invalid_use_in_wow64() {
    unsafe {
        assert_eq!(Wow64SuspendThread(ptr::null_mut()), u32::MAX);
    }
}
