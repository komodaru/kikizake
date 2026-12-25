#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_PRIVILEGE_NOT_HELD, ERROR_SUCCESS, FILETIME, GetLastError, SYSTEMTIME,
};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_TIME_ZONE_NAME,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::System::Time::*;

fn system_time(year: u16, month: u16, day: u16, hour: u16, minute: u16, second: u16, milliseconds: u16) -> SYSTEMTIME {
    SYSTEMTIME {
        wYear: year,
        wMonth: month,
        wDayOfWeek: 0,
        wDay: day,
        wHour: hour,
        wMinute: minute,
        wSecond: second,
        wMilliseconds: milliseconds,
    }
}

fn assert_same_wallclock(actual: &SYSTEMTIME, expected: &SYSTEMTIME) {
    assert_eq!(actual.wYear, expected.wYear);
    assert_eq!(actual.wMonth, expected.wMonth);
    assert_eq!(actual.wDay, expected.wDay);
    assert_eq!(actual.wHour, expected.wHour);
    assert_eq!(actual.wMinute, expected.wMinute);
    assert_eq!(actual.wSecond, expected.wSecond);
    assert_eq!(actual.wMilliseconds, expected.wMilliseconds);
}

fn disable_time_zone_privilege() {
    unsafe {
        let mut token = ptr::null_mut();
        assert_ne!(
            OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token),
            0
        );
        assert!(!token.is_null());
        let mut luid = Default::default();
        assert_ne!(LookupPrivilegeValueW(ptr::null(), SE_TIME_ZONE_NAME, &mut luid), 0);
        let mut privileges = TOKEN_PRIVILEGES::default();
        privileges.PrivilegeCount = 1;
        privileges.Privileges[0] = LUID_AND_ATTRIBUTES {
            Luid: luid,
            Attributes: 0,
        };
        assert_ne!(
            AdjustTokenPrivileges(token, 0, &privileges, 0, ptr::null_mut(), ptr::null_mut()),
            0
        );
        assert_ne!(CloseHandle(token), 0);
    }
}

fn same_bytes<T>(left: &T, right: &T) -> bool {
    unsafe {
        let size = std::mem::size_of::<T>();
        let left = std::slice::from_raw_parts(std::ptr::from_ref(left).cast::<u8>(), size);
        let right = std::slice::from_raw_parts(std::ptr::from_ref(right).cast::<u8>(), size);
        left == right
    }
}

#[test]
fn filetime_systemtime_roundtrip_preserves_milliseconds() {
    unsafe {
        let expected = system_time(2024, 2, 29, 12, 34, 56, 789);
        let mut file_time = FILETIME::default();
        assert_ne!(SystemTimeToFileTime(&expected, &mut file_time), 0);
        assert_ne!((file_time.dwHighDateTime, file_time.dwLowDateTime), (0, 0));

        let mut actual = SYSTEMTIME::default();
        assert_ne!(FileTimeToSystemTime(&file_time, &mut actual), 0);
        assert_same_wallclock(&actual, &expected);
    }
}

#[test]
fn timezone_information_enumeration_effective_years_and_setters_execute() {
    unsafe {
        disable_time_zone_privilege();
        let mut timezone = TIME_ZONE_INFORMATION::default();
        assert_ne!(GetTimeZoneInformation(&mut timezone), TIME_ZONE_ID_INVALID);
        let mut dynamic = DYNAMIC_TIME_ZONE_INFORMATION::default();
        assert_ne!(GetDynamicTimeZoneInformation(&mut dynamic), TIME_ZONE_ID_INVALID);

        let original_timezone = timezone;
        let original_dynamic = dynamic;
        let static_set = SetTimeZoneInformation(&original_timezone);
        let static_error = GetLastError();
        let dynamic_set = SetDynamicTimeZoneInformation(&original_dynamic);
        let dynamic_error = GetLastError();
        if static_set == 0 {
            assert!(matches!(static_error, ERROR_PRIVILEGE_NOT_HELD | ERROR_ACCESS_DENIED));
        }
        if dynamic_set == 0 {
            assert!(matches!(dynamic_error, ERROR_PRIVILEGE_NOT_HELD | ERROR_ACCESS_DENIED));
        }
        if static_set != 0 || dynamic_set != 0 {
            let _ = SetDynamicTimeZoneInformation(&original_dynamic);
        }
        let mut after = DYNAMIC_TIME_ZONE_INFORMATION::default();
        assert_ne!(GetDynamicTimeZoneInformation(&mut after), TIME_ZONE_ID_INVALID);
        assert!(same_bytes(&after, &original_dynamic));

        let mut first = 0u32;
        let mut last = 0u32;
        let mut found_effective_range = false;
        for index in 0..512u32 {
            let mut enumerated = DYNAMIC_TIME_ZONE_INFORMATION::default();
            if EnumDynamicTimeZoneInformation(index, &mut enumerated) != ERROR_SUCCESS {
                break;
            }
            if GetDynamicTimeZoneInformationEffectiveYears(&enumerated, &mut first, &mut last) == ERROR_SUCCESS {
                assert!(first <= last);
                assert_ne!(first, 0);
                found_effective_range = true;
                break;
            }
        }
        assert!(found_effective_range);

        let mut year_timezone = TIME_ZONE_INFORMATION::default();
        assert_ne!(GetTimeZoneInformationForYear(2024, &dynamic, &mut year_timezone), 0);
    }
}

#[test]
fn timezone_specific_and_local_time_conversions_roundtrip() {
    unsafe {
        let mut timezone = TIME_ZONE_INFORMATION::default();
        assert_ne!(GetTimeZoneInformation(&mut timezone), TIME_ZONE_ID_INVALID);
        let mut dynamic = DYNAMIC_TIME_ZONE_INFORMATION::default();
        assert_ne!(GetDynamicTimeZoneInformation(&mut dynamic), TIME_ZONE_ID_INVALID);

        let utc = system_time(2024, 1, 15, 12, 0, 0, 0);
        let mut local = SYSTEMTIME::default();
        assert_ne!(SystemTimeToTzSpecificLocalTime(&timezone, &utc, &mut local), 0);
        let mut roundtrip = SYSTEMTIME::default();
        assert_ne!(TzSpecificLocalTimeToSystemTime(&timezone, &local, &mut roundtrip), 0);
        assert_same_wallclock(&roundtrip, &utc);

        let mut local_ex = SYSTEMTIME::default();
        assert_ne!(SystemTimeToTzSpecificLocalTimeEx(&dynamic, &utc, &mut local_ex), 0);
        let mut roundtrip_ex = SYSTEMTIME::default();
        assert_ne!(TzSpecificLocalTimeToSystemTimeEx(&dynamic, &local_ex, &mut roundtrip_ex), 0);
        assert_same_wallclock(&roundtrip_ex, &utc);

        let local_wallclock = system_time(2024, 6, 15, 12, 34, 56, 789);
        let mut local_file_time = FILETIME::default();
        assert_ne!(
            LocalSystemTimeToLocalFileTime(&timezone, &local_wallclock, &mut local_file_time),
            0
        );
        assert_ne!((local_file_time.dwHighDateTime, local_file_time.dwLowDateTime), (0, 0));
        let mut local_roundtrip = SYSTEMTIME::default();
        assert_ne!(
            LocalFileTimeToLocalSystemTime(&timezone, &local_file_time, &mut local_roundtrip),
            0
        );
        assert_same_wallclock(&local_roundtrip, &local_wallclock);
    }
}
