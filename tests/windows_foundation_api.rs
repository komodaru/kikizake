#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{
    CloseHandle, CompareObjectHandles, DuplicateHandle, FreeLibrary, GetHandleInformation,
    GetLastError, GlobalFree, LocalFree, RtlNtStatusToDosError, SetHandleInformation,
    SetLastError, SetLastErrorEx, SysAddRefString, SysAllocString, SysAllocStringByteLen,
    SysAllocStringLen, SysFreeString, SysReAllocString, SysReAllocStringLen, SysReleaseString,
    SysStringByteLen, SysStringLen, DUPLICATE_SAME_ACCESS, ERROR_ACCESS_DENIED,
    ERROR_INVALID_PARAMETER, HANDLE_FLAG_INHERIT, STATUS_ACCESS_DENIED, S_OK,
};
use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;
use windows_sys::Win32::System::Memory::{GlobalAlloc, LocalAlloc, GMEM_MOVEABLE, GMEM_ZEROINIT, LPTR};
use windows_sys::Win32::System::Threading::{CreateEventW, GetCurrentProcess};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

#[test]
fn handle_functions_duplicate_compare_and_control_inheritance() {
    unsafe {
        let event = CreateEventW(ptr::null(), 0, 0, ptr::null());
        assert!(!event.is_null());

        let mut flags = 0;
        assert_ne!(GetHandleInformation(event, &raw mut flags), 0);
        assert_eq!(flags & HANDLE_FLAG_INHERIT, 0);
        assert_ne!(SetHandleInformation(event, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT), 0);
        assert_ne!(GetHandleInformation(event, &raw mut flags), 0);
        assert_ne!(flags & HANDLE_FLAG_INHERIT, 0);

        assert_ne!(CompareObjectHandles(event, event), 0);
        let process = GetCurrentProcess();
        let mut duplicate = ptr::null_mut();
        assert_ne!(
            DuplicateHandle(
                process,
                event,
                process,
                &raw mut duplicate,
                0,
                0,
                DUPLICATE_SAME_ACCESS,
            ),
            0
        );
        assert!(!duplicate.is_null());
        assert_ne!(CompareObjectHandles(event, duplicate), 0);

        assert_ne!(CloseHandle(duplicate), 0);
        assert_ne!(CloseHandle(event), 0);
    }
}

#[test]
fn library_load_count_can_be_released() {
    unsafe {
        let name = wide("kernel32.dll");
        let module = LoadLibraryW(name.as_ptr());
        assert!(!module.is_null());
        assert_ne!(FreeLibrary(module), 0);
    }
}

#[test]
fn global_and_local_allocated_memory_free_successfully() {
    unsafe {
        let global = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, 23);
        assert!(!global.is_null());
        assert!(GlobalFree(global).is_null());

        let local = LocalAlloc(LPTR, 23);
        assert!(!local.is_null());
        assert!(LocalFree(local).is_null());
    }
}

#[test]
fn error_and_status_functions_round_trip_thread_error_state() {
    unsafe {
        SetLastError(ERROR_ACCESS_DENIED);
        assert_eq!(GetLastError(), ERROR_ACCESS_DENIED);
        SetLastErrorEx(ERROR_INVALID_PARAMETER, 0);
        assert_eq!(GetLastError(), ERROR_INVALID_PARAMETER);
        assert_eq!(RtlNtStatusToDosError(STATUS_ACCESS_DENIED), ERROR_ACCESS_DENIED);
        SetLastError(0);
    }
}

#[test]
fn bstr_allocation_pinning_and_reallocation_use_exact_lengths() {
    unsafe {
        let initial = wide("initial");
        let pinned = SysAllocString(initial.as_ptr());
        assert!(!pinned.is_null());
        assert_eq!(SysStringLen(pinned), 7);
        assert_eq!(SysStringByteLen(pinned), 14);
        assert_eq!(SysAddRefString(pinned), S_OK);
        SysFreeString(pinned);
        SysReleaseString(pinned);

        let binary = SysAllocStringByteLen(b"abc".as_ptr(), 3);
        assert!(!binary.is_null());
        assert_eq!(SysStringByteLen(binary), 3);
        SysFreeString(binary);

        let three = wide("abc");
        let mut value = SysAllocStringLen(three.as_ptr(), 3);
        assert!(!value.is_null());
        assert_eq!(SysStringLen(value), 3);
        assert_eq!(SysStringByteLen(value), 6);

        let replacement = wide("replacement");
        assert_ne!(SysReAllocString(&raw mut value, replacement.as_ptr()), 0);
        assert!(!value.is_null());
        assert_eq!(SysStringLen(value), 11);
        assert_eq!(SysStringByteLen(value), 22);

        let short = wide("xy");
        assert_ne!(SysReAllocStringLen(&raw mut value, short.as_ptr(), 2), 0);
        assert_eq!(SysStringLen(value), 2);
        assert_eq!(SysStringByteLen(value), 4);
        assert_eq!(std::slice::from_raw_parts(value, 2), [b'x' as u16, b'y' as u16]);
        SysFreeString(value);
    }
}
