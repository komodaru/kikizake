#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::System::StationsAndDesktops::*;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn nul_terminated(text: &str) -> Vec<u8> {
    text.bytes().chain(std::iter::once(0)).collect()
}

static STATION_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static DESKTOP_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static WINDOW_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static FOUND_WINSTA0: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

unsafe extern "system" fn enum_station_w_callback(
    name: windows_sys::core::PCWSTR,
    _lparam: LPARAM,
) -> i32 {
    unsafe {
        STATION_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut len = 0usize;
        while *name.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(name, len);
        let target: Vec<u16> = "winsta0".encode_utf16().collect();
        if slice.len() >= 7
            && slice[..7]
                .iter()
                .zip(target.iter())
                .all(|(a, b)| (*a | 0x20) == (*b | 0x20))
        {
            FOUND_WINSTA0.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        1
    }
}

unsafe extern "system" fn enum_desktop_w_callback(
    _name: windows_sys::core::PCWSTR,
    _lparam: LPARAM,
) -> i32 {
    DESKTOP_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_station_a_callback(
    _name: windows_sys::core::PCSTR,
    _lparam: LPARAM,
) -> i32 {
    STATION_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_desktop_a_callback(
    _name: windows_sys::core::PCSTR,
    _lparam: LPARAM,
) -> i32 {
    DESKTOP_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_window_callback(_hwnd: HWND, _lparam: LPARAM) -> i32 {
    WINDOW_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    1
}

#[test]
fn window_station_and_desktop_enumeration_execute() {
    unsafe {
        STATION_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        assert_ne!(EnumWindowStationsW(Some(enum_station_w_callback), 0), 0);
        let wide_count = STATION_COUNT.load(std::sync::atomic::Ordering::SeqCst);
        assert!(wide_count >= 1, "no window stations enumerated");
        assert!(
            FOUND_WINSTA0.load(std::sync::atomic::Ordering::SeqCst),
            "winsta0 not found in enumeration"
        );

        STATION_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        assert_ne!(EnumWindowStationsA(Some(enum_station_a_callback), 0), 0);
        assert_eq!(
            STATION_COUNT.load(std::sync::atomic::Ordering::SeqCst),
            wide_count
        );

        let process_station = GetProcessWindowStation();
        assert!(!process_station.is_null());

        DESKTOP_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        assert_ne!(
            EnumDesktopsW(process_station, Some(enum_desktop_w_callback), 0),
            0
        );
        let wide_desktops = DESKTOP_COUNT.load(std::sync::atomic::Ordering::SeqCst);
        assert!(wide_desktops >= 1, "no desktops enumerated");

        DESKTOP_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        assert_ne!(
            EnumDesktopsA(process_station, Some(enum_desktop_a_callback), 0),
            0
        );
        assert_eq!(
            DESKTOP_COUNT.load(std::sync::atomic::Ordering::SeqCst),
            wide_desktops
        );

        let thread_desktop = GetThreadDesktop(GetCurrentThreadId());
        assert!(!thread_desktop.is_null());

        let winsta0_name = wide_string("winsta0");
        let opened_station = OpenWindowStationW(winsta0_name.as_ptr(), 0, 0x0001);
        assert!(
            !opened_station.is_null(),
            "OpenWindowStationW winsta0 failed"
        );
        assert_ne!(CloseWindowStation(opened_station), 0);

        let winsta0_a = nul_terminated("winsta0");
        let opened_station_a = OpenWindowStationA(winsta0_a.as_ptr(), 0, 0x0001);
        assert!(!opened_station_a.is_null());
        assert_ne!(CloseWindowStation(opened_station_a), 0);

        let default_name = wide_string("Default");
        let opened_desktop = OpenDesktopW(default_name.as_ptr(), 0, 0, 0x0001);
        assert!(!opened_desktop.is_null(), "OpenDesktopW Default failed");
        assert_ne!(CloseDesktop(opened_desktop), 0);

        let default_a = nul_terminated("Default");
        let opened_desktop_a = OpenDesktopA(default_a.as_ptr(), 0, 0, 0x0001);
        assert!(!opened_desktop_a.is_null());
        assert_ne!(CloseDesktop(opened_desktop_a), 0);

        let input_desktop = OpenInputDesktop(0, 0, 0x0001);
        if !input_desktop.is_null() {
            assert_ne!(CloseDesktop(input_desktop), 0);
        } else {
            eprintln!("OpenInputDesktop returned null - no interactive desktop in this session");
        }
    }
}

#[test]
fn created_desktop_information_and_thread_assignment_execute() {
    unsafe {
        let unique = format!("kikizake-test-{}", std::process::id());
        let desktop_name = wide_string(&unique);
        let desktop = CreateDesktopW(
            desktop_name.as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            0,
            0x10000000,
            ptr::null_mut(),
        );
        assert!(
            !desktop.is_null(),
            "CreateDesktopW failed with {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut name_buf = vec![0u16; 256];
        let mut needed = 0u32;
        let info_ok =
            GetUserObjectInformationW(desktop, 2, name_buf.as_mut_ptr().cast(), 512, &mut needed);
        assert_ne!(info_ok, 0, "GetUserObjectInformationW UOI_NAME failed");
        assert!(needed > 2);

        let desktop_a = CreateDesktopA(
            nul_terminated(&format!("kikizake-test-a-{}", std::process::id())).as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            0,
            0x10000000,
            ptr::null_mut(),
        );
        assert!(!desktop_a.is_null(), "CreateDesktopA failed");

        let mut name_buf_a = vec![0u8; 256];
        let mut needed_a = 0u32;
        let info_a_ok = GetUserObjectInformationA(
            desktop_a,
            2,
            name_buf_a.as_mut_ptr().cast(),
            256,
            &mut needed_a,
        );
        assert_ne!(info_a_ok, 0);

        let desktop_ex = CreateDesktopExW(
            wide_string(&format!("kikizake-test-ex-{}", std::process::id())).as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            0,
            0x10000000,
            ptr::null_mut(),
            0,
            ptr::null(),
        );
        assert!(!desktop_ex.is_null(), "CreateDesktopExW failed");

        let desktop_ex_a = CreateDesktopExA(
            nul_terminated(&format!("kikizake-test-exa-{}", std::process::id())).as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            0,
            0x10000000,
            ptr::null_mut(),
            0,
            ptr::null(),
        );
        assert!(!desktop_ex_a.is_null(), "CreateDesktopExA failed");

        WINDOW_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        let enum_ok = EnumDesktopWindows(desktop, Some(enum_window_callback), 0);
        eprintln!(
            "EnumDesktopWindows result {enum_ok} count {}",
            WINDOW_COUNT.load(std::sync::atomic::Ordering::SeqCst)
        );

        let original_desktop = GetThreadDesktop(GetCurrentThreadId());
        assert!(!original_desktop.is_null());
        assert_ne!(SetThreadDesktop(desktop), 0, "SetThreadDesktop failed");
        assert_ne!(
            SetThreadDesktop(original_desktop),
            0,
            "SetThreadDesktop restore failed"
        );

        let switch_result = SwitchDesktop(ptr::null_mut());
        assert_eq!(switch_result, 0, "SwitchDesktop with null handle must fail");

        let set_process_result = SetProcessWindowStation(ptr::null_mut());
        assert_eq!(
            set_process_result, 0,
            "SetProcessWindowStation with null handle must fail"
        );

        let mut flags: u32 = 0;
        let uoi_flags_ok =
            GetUserObjectInformationW(desktop, 1, (&raw mut flags).cast(), 4, &mut needed);
        eprintln!("GetUserObjectInformationW UOI_FLAGS result {uoi_flags_ok}");
        let suoi_result = SetUserObjectInformationW(desktop, 1, (&raw mut flags).cast(), 4);
        eprintln!("SetUserObjectInformationW UOI_FLAGS result {suoi_result}");
        let suoi_a_result = SetUserObjectInformationA(desktop_a, 1, (&raw mut flags).cast(), 4);
        eprintln!("SetUserObjectInformationA UOI_FLAGS result {suoi_a_result}");

        assert_ne!(CloseDesktop(desktop), 0);
        assert_ne!(CloseDesktop(desktop_a), 0);
        assert_ne!(CloseDesktop(desktop_ex), 0);
        assert_ne!(CloseDesktop(desktop_ex_a), 0);
    }
}

#[test]
fn created_window_station_and_broadcast_execute() {
    unsafe {
        let station_name = wide_string(&format!("kikizake-sta-{}", std::process::id()));
        let station = CreateWindowStationW(station_name.as_ptr(), 0, 0x0200, ptr::null_mut());
        if station.is_null() {
            eprintln!(
                "CreateWindowStationW failed with {} - privilege-dependent",
                windows_sys::Win32::Foundation::GetLastError()
            );
        } else {
            assert_ne!(CloseWindowStation(station), 0);
        }
        let station_a = CreateWindowStationA(
            nul_terminated(&format!("kikizake-staa-{}", std::process::id())).as_ptr(),
            0,
            0x10000000,
            ptr::null_mut(),
        );
        if !station_a.is_null() {
            assert_ne!(CloseWindowStation(station_a), 0);
        }

        let private_message = WM_USER + 0x667;
        let mut recipients: u32 = 0x00000001;
        let sent = BroadcastSystemMessageW(0, &mut recipients, private_message, 0, 0);
        eprintln!("BroadcastSystemMessageW result {sent}");
        let sent_a = BroadcastSystemMessageA(0, &mut recipients, private_message, 0, 0);
        eprintln!("BroadcastSystemMessageA result {sent_a}");
        let sent_ex =
            BroadcastSystemMessageExW(0, &mut recipients, private_message, 0, 0, ptr::null_mut());
        eprintln!("BroadcastSystemMessageExW result {sent_ex}");
        let sent_ex_a =
            BroadcastSystemMessageExA(0, &mut recipients, private_message, 0, 0, ptr::null_mut());
        eprintln!("BroadcastSystemMessageExA result {sent_ex_a}");
    }
}
