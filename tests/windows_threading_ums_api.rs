#![cfg(windows)]

#[cfg(target_arch = "x86_64")]
use std::ptr;

#[cfg(target_arch = "x86_64")]
use windows_sys::Win32::Foundation::GetLastError;
#[cfg(target_arch = "x86_64")]
use windows_sys::Win32::System::Threading::*;

#[cfg(target_arch = "x86_64")]
#[test]
fn ums_api_surface_is_deprecated_and_rejects_invalid_or_unsupported_use() {
    unsafe {
        let mut completion_list = ptr::null_mut();
        if CreateUmsCompletionList(&mut completion_list) != 0 {
            assert!(!completion_list.is_null());
            assert_ne!(DeleteUmsCompletionList(completion_list), 0);
        } else {
            let error = GetLastError();
            assert!(error != 0);
            assert_eq!(DeleteUmsCompletionList(ptr::null()), 0);
        }

        let mut thread_context = ptr::null_mut();
        if CreateUmsThreadContext(&mut thread_context) != 0 {
            assert!(!thread_context.is_null());
            assert_ne!(DeleteUmsThreadContext(thread_context), 0);
        } else {
            let error = GetLastError();
            assert!(error != 0);
            assert_eq!(DeleteUmsThreadContext(ptr::null()), 0);
        }

        let mut dequeued = ptr::null_mut();
        assert_eq!(
            DequeueUmsCompletionListItems(ptr::null(), 0, &mut dequeued),
            0
        );
        assert_eq!(EnterUmsSchedulingMode(ptr::null()), 0);
        assert_eq!(ExecuteUmsThread(ptr::null_mut()), 0);
        assert!(GetCurrentUmsThread().is_null());
        assert!(GetNextUmsListItem(ptr::null_mut()).is_null());

        let mut completion_event = ptr::null_mut();
        assert_eq!(
            GetUmsCompletionListEvent(ptr::null(), &mut completion_event),
            0
        );

        let mut system_info = UMS_SYSTEM_THREAD_INFORMATION::default();
        assert_eq!(
            GetUmsSystemThreadInformation(GetCurrentThread(), &mut system_info),
            0
        );

        let mut user_context = 0usize;
        let mut returned = 0u32;
        assert_eq!(
            QueryUmsThreadInformation(
                ptr::null(),
                UmsThreadUserContext,
                &raw mut user_context as *mut core::ffi::c_void,
                size_of::<usize>() as u32,
                &mut returned,
            ),
            0
        );
        assert_eq!(
            SetUmsThreadInformation(
                ptr::null(),
                UmsThreadUserContext,
                &raw const user_context as *const core::ffi::c_void,
                size_of::<usize>() as u32,
            ),
            0
        );
        assert_eq!(UmsThreadYield(ptr::null()), 0);
    }
}

#[cfg(target_arch = "x86")]
#[test]
fn ums_api_surface_is_deprecated_and_rejects_invalid_or_unsupported_use() {}
