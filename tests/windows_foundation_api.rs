#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;
use windows_sys::Win32::System::Memory::{GMEM_ZEROINIT, GlobalAlloc, LPTR, LocalAlloc};
use windows_sys::Win32::System::Threading::{CreateEventW, GetCurrentProcess};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

unsafe fn bstr_units(value: windows_sys::core::BSTR, len: usize) -> Vec<u16> {
    unsafe { std::slice::from_raw_parts(value, len).to_vec() }
}

#[test]
fn handle_duplication_information_comparison_library_and_close_execute() {
    unsafe {
        let event = CreateEventW(ptr::null(), 1, 0, ptr::null());
        assert!(!event.is_null());
        let process = GetCurrentProcess();
        let mut duplicate = ptr::null_mut();
        assert_ne!(
            DuplicateHandle(
                process,
                event,
                process,
                &mut duplicate,
                0,
                0,
                DUPLICATE_SAME_ACCESS,
            ),
            0
        );
        assert!(!duplicate.is_null());
        assert_ne!(CompareObjectHandles(event, duplicate), 0);

        let other = CreateEventW(ptr::null(), 1, 0, ptr::null());
        assert!(!other.is_null());
        assert_eq!(CompareObjectHandles(event, other), 0);
        assert_ne!(CloseHandle(other), 0);

        let mut flags = u32::MAX;
        assert_ne!(GetHandleInformation(duplicate, &mut flags), 0);
        assert_eq!(flags & HANDLE_FLAG_INHERIT, 0);
        assert_ne!(
            SetHandleInformation(duplicate, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT),
            0
        );
        flags = 0;
        assert_ne!(GetHandleInformation(duplicate, &mut flags), 0);
        assert_ne!(flags & HANDLE_FLAG_INHERIT, 0);
        assert_ne!(SetHandleInformation(duplicate, HANDLE_FLAG_INHERIT, 0), 0);
        flags = u32::MAX;
        assert_ne!(GetHandleInformation(duplicate, &mut flags), 0);
        assert_eq!(flags & HANDLE_FLAG_INHERIT, 0);

        assert_ne!(CloseHandle(duplicate), 0);
        assert_ne!(CloseHandle(event), 0);

        let kernel32 = wide("kernel32.dll");
        let module = LoadLibraryW(kernel32.as_ptr());
        assert!(!module.is_null());
        assert_ne!(FreeLibrary(module), 0);
    }
}

#[test]
fn thread_error_and_status_translation_roundtrip() {
    unsafe {
        SetLastError(12345);
        assert_eq!(GetLastError(), 12345);
        SetLastErrorEx(23456, 0);
        assert_eq!(GetLastError(), 23456);

        assert_eq!(RtlNtStatusToDosError(0), ERROR_SUCCESS);
        assert_eq!(
            RtlNtStatusToDosError(0xC000000Du32 as i32),
            ERROR_INVALID_PARAMETER
        );
        assert_eq!(
            RtlNtStatusToDosError(0xC0000034u32 as i32),
            ERROR_FILE_NOT_FOUND
        );
        assert_eq!(RtlNtStatusToDosError(0xC0000005u32 as i32), ERROR_NOACCESS);
        SetLastError(ERROR_SUCCESS);
    }
}

#[test]
fn global_and_local_free_release_zeroed_allocations() {
    unsafe {
        let global = GlobalAlloc(GMEM_ZEROINIT, 32);
        assert!(!global.is_null());
        assert!(GlobalFree(global).is_null());

        let local = LocalAlloc(LPTR, 32);
        assert!(!local.is_null());
        assert!(LocalFree(local).is_null());
    }
}

#[test]
fn bstr_allocation_reallocation_pinning_and_lengths_execute() {
    unsafe {
        let text = wide("kikizake");
        let value = SysAllocString(text.as_ptr());
        assert!(!value.is_null());
        assert_eq!(SysStringLen(value), 8);
        assert_eq!(SysStringByteLen(value), 16);
        assert_eq!(bstr_units(value, 8), text[..8]);

        let exact_source = wide("abcdef");
        let exact = SysAllocStringLen(exact_source.as_ptr(), 3);
        assert!(!exact.is_null());
        assert_eq!(SysStringLen(exact), 3);
        assert_eq!(bstr_units(exact, 3), [b'a' as u16, b'b' as u16, b'c' as u16]);
        assert_eq!(*exact.add(3), 0);
        SysFreeString(exact);

        let byte_input = b"abcdef\0";
        let byte_string = SysAllocStringByteLen(byte_input.as_ptr(), 6);
        assert!(!byte_string.is_null());
        assert_eq!(SysStringByteLen(byte_string), 6);
        assert_eq!(SysStringLen(byte_string), 3);
        SysFreeString(byte_string);

        let initial = wide("one");
        let mut reallocated = SysAllocString(initial.as_ptr());
        assert!(!reallocated.is_null());
        let replacement = wide("twolonger");
        assert_ne!(SysReAllocString(&mut reallocated, replacement.as_ptr()), 0);
        assert_eq!(SysStringLen(reallocated), 9);
        assert_eq!(bstr_units(reallocated, 9), replacement[..9]);
        let shortened_source = wide("xyz-hidden");
        assert_ne!(SysReAllocStringLen(&mut reallocated, shortened_source.as_ptr(), 3), 0);
        assert_eq!(SysStringLen(reallocated), 3);
        assert_eq!(bstr_units(reallocated, 3), [b'x' as u16, b'y' as u16, b'z' as u16]);
        SysFreeString(reallocated);

        let pin_text = wide("pinned");
        let pinned = SysAllocString(pin_text.as_ptr());
        assert!(!pinned.is_null());
        assert_eq!(SysAddRefString(pinned), 0);
        SysFreeString(pinned);
        assert_eq!(SysStringLen(pinned), 6);
        assert_eq!(bstr_units(pinned, 6), pin_text[..6]);
        SysReleaseString(pinned);

        SysFreeString(value);
    }
}
