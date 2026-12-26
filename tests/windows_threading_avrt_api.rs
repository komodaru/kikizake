#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{
    GetLastError, ERROR_SERVICE_DISABLED, ERROR_SERVICE_NOT_ACTIVE,
};
use windows_sys::Win32::System::Threading::*;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

#[test]
fn multimedia_thread_characteristics_and_priorities_round_trip() {
    unsafe {
        let mut task_index = u32::MAX;
        let handle = AvSetMmThreadCharacteristicsA(b"Audio\0".as_ptr(), &mut task_index);
        assert!(!handle.is_null());
        assert_ne!(task_index, u32::MAX);
        let mut responsiveness = u32::MAX;
        assert_ne!(AvQuerySystemResponsiveness(handle, &mut responsiveness), 0);
        assert!(responsiveness <= 100);
        assert_ne!(AvSetMmThreadPriority(handle, AVRT_PRIORITY_NORMAL), 0);
        assert_ne!(AvRevertMmThreadCharacteristics(handle), 0);

        let audio = wide("Audio");
        let pro_audio = wide("Pro Audio");
        let mut task_index = u32::MAX;
        let handle = AvSetMmThreadCharacteristicsW(audio.as_ptr(), &mut task_index);
        assert!(!handle.is_null());
        assert_ne!(task_index, u32::MAX);
        assert_ne!(AvRevertMmThreadCharacteristics(handle), 0);

        let mut task_index = u32::MAX;
        let handle = AvSetMmMaxThreadCharacteristicsA(
            b"Audio\0".as_ptr(),
            b"Pro Audio\0".as_ptr(),
            &mut task_index,
        );
        assert!(!handle.is_null());
        assert_ne!(task_index, u32::MAX);
        assert_ne!(AvRevertMmThreadCharacteristics(handle), 0);

        let mut task_index = u32::MAX;
        let handle =
            AvSetMmMaxThreadCharacteristicsW(audio.as_ptr(), pro_audio.as_ptr(), &mut task_index);
        assert!(!handle.is_null());
        assert_ne!(task_index, u32::MAX);
        assert_ne!(AvRevertMmThreadCharacteristics(handle), 0);
    }
}

fn delete_ordering_group_if_created(created: i32, context: windows_sys::Win32::Foundation::HANDLE) {
    if created != 0 {
        assert!(!context.is_null());
        assert_ne!(unsafe { AvRtDeleteThreadOrderingGroup(context) }, 0);
    }
}

#[test]
fn thread_ordering_group_apis_create_groups_or_report_disabled_service() {
    unsafe {
        let period = 100_000i64;
        let timeout = 100_000i64;

        let mut context = ptr::null_mut();
        let mut guid = windows_sys::core::GUID::default();
        let created = AvRtCreateThreadOrderingGroup(&mut context, &period, &mut guid, &timeout);
        if created == 0 {
            let error = GetLastError();
            assert!(matches!(
                error,
                ERROR_SERVICE_DISABLED | ERROR_SERVICE_NOT_ACTIVE
            ));
        }
        delete_ordering_group_if_created(created, context);

        let mut context = ptr::null_mut();
        let mut guid = windows_sys::core::GUID::default();
        let created = AvRtCreateThreadOrderingGroupExA(
            &mut context,
            &period,
            &mut guid,
            &timeout,
            b"Audio\0".as_ptr(),
        );
        if created == 0 {
            let error = GetLastError();
            assert!(matches!(
                error,
                ERROR_SERVICE_DISABLED | ERROR_SERVICE_NOT_ACTIVE
            ));
        }
        delete_ordering_group_if_created(created, context);

        let task = wide("Audio");
        let mut context = ptr::null_mut();
        let mut guid = windows_sys::core::GUID::default();
        let created = AvRtCreateThreadOrderingGroupExW(
            &mut context,
            &period,
            &mut guid,
            &timeout,
            task.as_ptr(),
        );
        if created == 0 {
            let error = GetLastError();
            assert!(matches!(
                error,
                ERROR_SERVICE_DISABLED | ERROR_SERVICE_NOT_ACTIVE
            ));
        }
        delete_ordering_group_if_created(created, context);

        let mut join_context = ptr::null_mut();
        assert_eq!(AvRtJoinThreadOrderingGroup(&mut join_context, &guid, 0), 0);
        assert_eq!(AvRtWaitOnThreadOrderingGroup(ptr::null_mut()), 0);
        assert_eq!(AvRtLeaveThreadOrderingGroup(ptr::null_mut()), 0);
        assert_eq!(AvRtDeleteThreadOrderingGroup(ptr::null_mut()), 0);
    }
}
