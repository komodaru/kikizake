#![cfg(windows)]

use std::mem::{size_of, size_of_val};
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM};
use windows_sys::Win32::System::StationsAndDesktops::*;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentThreadId};

const WINSTA_ENUMDESKTOPS_RIGHT: u32 = 0x0001;
const WINSTA_READATTRIBUTES_RIGHT: u32 = 0x0002;
const WINSTA_ENUMERATE_RIGHT: u32 = 0x0100;
const UOI_TIMERPROC_EXCEPTION_SUPPRESSION: i32 = 7;

static WINSTA_A_COUNT: AtomicUsize = AtomicUsize::new(0);
static WINSTA_W_COUNT: AtomicUsize = AtomicUsize::new(0);
static DESKTOP_A_COUNT: AtomicUsize = AtomicUsize::new(0);
static DESKTOP_W_COUNT: AtomicUsize = AtomicUsize::new(0);
static WINDOW_COUNT: AtomicUsize = AtomicUsize::new(0);

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn ansi(text: &str) -> Vec<u8> {
    text.bytes().chain(Some(0)).collect()
}

unsafe extern "system" fn enum_winsta_a(
    _name: windows_sys::core::PCSTR,
    _param: LPARAM,
) -> windows_sys::core::BOOL {
    WINSTA_A_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_winsta_w(
    _name: windows_sys::core::PCWSTR,
    _param: LPARAM,
) -> windows_sys::core::BOOL {
    WINSTA_W_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_desktop_a(
    _name: windows_sys::core::PCSTR,
    _param: LPARAM,
) -> windows_sys::core::BOOL {
    DESKTOP_A_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_desktop_w(
    _name: windows_sys::core::PCWSTR,
    _param: LPARAM,
) -> windows_sys::core::BOOL {
    DESKTOP_W_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

unsafe extern "system" fn enum_window(_window: HWND, _param: LPARAM) -> windows_sys::core::BOOL {
    WINDOW_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

#[test]
fn window_stations_enumerate_open_query_and_reassign_execute() {
    unsafe {
        let station = GetProcessWindowStation();
        assert!(!station.is_null());

        let mut needed = 0u32;
        let mut name_w = [0u16; 256];
        assert_ne!(
            GetUserObjectInformationW(
                station,
                UOI_NAME,
                name_w.as_mut_ptr() as *mut core::ffi::c_void,
                size_of_val(&name_w) as u32,
                &mut needed,
            ),
            0
        );
        assert!(needed > 0);
        assert_ne!(name_w[0], 0);
        let mut name_a = [0u8; 256];
        assert_ne!(
            GetUserObjectInformationA(
                station,
                UOI_TYPE,
                name_a.as_mut_ptr() as *mut core::ffi::c_void,
                name_a.len() as u32,
                &mut needed,
            ),
            0
        );
        assert!(needed > 0);
        assert_ne!(name_a[0], 0);

        let suppress = 1i32;
        assert_ne!(
            SetUserObjectInformationW(
                GetCurrentProcess(),
                UOI_TIMERPROC_EXCEPTION_SUPPRESSION,
                &raw const suppress as *const core::ffi::c_void,
                size_of::<i32>() as u32,
            ),
            0
        );
        assert_ne!(
            SetUserObjectInformationA(
                GetCurrentProcess(),
                UOI_TIMERPROC_EXCEPTION_SUPPRESSION,
                &raw const suppress as *const core::ffi::c_void,
                size_of::<i32>() as u32,
            ),
            0
        );

        let winsta_a = WINSTA_A_COUNT.load(Ordering::SeqCst);
        assert_ne!(EnumWindowStationsA(Some(enum_winsta_a), 0), 0);
        assert!(WINSTA_A_COUNT.load(Ordering::SeqCst) > winsta_a);
        let winsta_w = WINSTA_W_COUNT.load(Ordering::SeqCst);
        assert_ne!(EnumWindowStationsW(Some(enum_winsta_w), 0), 0);
        assert!(WINSTA_W_COUNT.load(Ordering::SeqCst) > winsta_w);

        let access =
            WINSTA_ENUMDESKTOPS_RIGHT | WINSTA_READATTRIBUTES_RIGHT | WINSTA_ENUMERATE_RIGHT;
        let winsta0_w_text = wide("WinSta0");
        let opened_w = OpenWindowStationW(winsta0_w_text.as_ptr(), 0, access);
        assert!(!opened_w.is_null());
        assert_ne!(SetProcessWindowStation(opened_w), 0);
        assert_ne!(SetProcessWindowStation(station), 0);
        assert_ne!(CloseWindowStation(opened_w), 0);
        let winsta0_a_text = ansi("WinSta0");
        let opened_a = OpenWindowStationA(winsta0_a_text.as_ptr(), 0, access);
        assert!(!opened_a.is_null());
        assert_ne!(CloseWindowStation(opened_a), 0);

        let unique_w = format!("KikizakeStationW{}", std::process::id());
        let unique_w_text = wide(&unique_w);
        let created_w = CreateWindowStationW(unique_w_text.as_ptr(), 0, access, ptr::null());
        if created_w.is_null() {
            assert_ne!(GetLastError(), 0);
        } else {
            assert_ne!(CloseWindowStation(created_w), 0);
        }
        let unique_a = format!("KikizakeStationA{}", std::process::id());
        let unique_a_text = ansi(&unique_a);
        let created_a = CreateWindowStationA(unique_a_text.as_ptr(), 0, access, ptr::null());
        if created_a.is_null() {
            assert_ne!(GetLastError(), 0);
        } else {
            assert_ne!(CloseWindowStation(created_a), 0);
        }
    }
}

#[test]
fn desktops_create_open_enumerate_and_thread_assignment_execute() {
    unsafe {
        let station = GetProcessWindowStation();
        assert!(!station.is_null());
        let original = GetThreadDesktop(GetCurrentThreadId());
        assert!(!original.is_null());

        let desktop_a = DESKTOP_A_COUNT.load(Ordering::SeqCst);
        assert_ne!(EnumDesktopsA(station, Some(enum_desktop_a), 0), 0);
        assert!(DESKTOP_A_COUNT.load(Ordering::SeqCst) > desktop_a);
        let desktop_w = DESKTOP_W_COUNT.load(Ordering::SeqCst);
        assert_ne!(EnumDesktopsW(station, Some(enum_desktop_w), 0), 0);
        assert!(DESKTOP_W_COUNT.load(Ordering::SeqCst) > desktop_w);
        assert_ne!(EnumDesktopWindows(original, Some(enum_window), 0), 0);

        let access =
            DESKTOP_ENUMERATE | DESKTOP_READOBJECTS | DESKTOP_WRITEOBJECTS | DESKTOP_CREATEWINDOW;
        let pid = std::process::id();

        let thread_name = format!("KikizakeThreadDesktop{pid}");
        let thread_name_w = wide(&thread_name);
        let thread_desktop = CreateDesktopW(
            thread_name_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            access,
            ptr::null(),
        );
        assert!(!thread_desktop.is_null());
        assert_ne!(SetThreadDesktop(thread_desktop), 0);
        assert_eq!(GetThreadDesktop(GetCurrentThreadId()), thread_desktop);
        assert_ne!(SetThreadDesktop(original), 0);
        assert_ne!(CloseDesktop(thread_desktop), 0);

        let create_a_name = ansi(&format!("KikizakeDesktopA{pid}"));
        let created_a = CreateDesktopA(
            create_a_name.as_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            access,
            ptr::null(),
        );
        assert!(!created_a.is_null());
        assert_ne!(CloseDesktop(created_a), 0);

        let create_ex_w_name = wide(&format!("KikizakeDesktopXW{pid}"));
        let created_ex_w = CreateDesktopExW(
            create_ex_w_name.as_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            access,
            ptr::null(),
            0,
            ptr::null(),
        );
        assert!(!created_ex_w.is_null());
        assert_ne!(CloseDesktop(created_ex_w), 0);

        let create_ex_a_name = ansi(&format!("KikizakeDesktopXA{pid}"));
        let created_ex_a = CreateDesktopExA(
            create_ex_a_name.as_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            access,
            ptr::null(),
            0,
            ptr::null(),
        );
        assert!(!created_ex_a.is_null());
        assert_ne!(CloseDesktop(created_ex_a), 0);

        let open_name = format!("KikizakeOpenDesktop{pid}");
        let open_name_w = wide(&open_name);
        let open_base = CreateDesktopW(
            open_name_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            access,
            ptr::null(),
        );
        assert!(!open_base.is_null());
        let opened_w = OpenDesktopW(
            open_name_w.as_ptr(),
            0,
            0,
            DESKTOP_ENUMERATE | DESKTOP_READOBJECTS,
        );
        assert!(!opened_w.is_null());
        assert_ne!(CloseDesktop(opened_w), 0);
        let open_name_a = ansi(&open_name);
        let opened_a = OpenDesktopA(
            open_name_a.as_ptr(),
            0,
            0,
            DESKTOP_ENUMERATE | DESKTOP_READOBJECTS,
        );
        assert!(!opened_a.is_null());
        assert_ne!(CloseDesktop(opened_a), 0);
        assert_ne!(CloseDesktop(open_base), 0);

        let input = OpenInputDesktop(0, 0, DESKTOP_READOBJECTS);
        if input.is_null() {
            assert_ne!(GetLastError(), 0);
        } else {
            assert_ne!(CloseDesktop(input), 0);
        }

        assert_eq!(SwitchDesktop(ptr::null_mut()), 0);
        assert_ne!(GetLastError(), 0);
    }
}

#[test]
fn broadcast_system_message_zero_recipient_surface_execute() {
    unsafe {
        let mut recipients_w = 0u32;
        assert_eq!(BroadcastSystemMessageW(0, &mut recipients_w, 0, 0, 0), 0);
        let mut recipients_a = 0u32;
        assert_eq!(BroadcastSystemMessageA(0, &mut recipients_a, 0, 0, 0), 0);

        let mut ex_w = BSMINFO {
            cbSize: size_of::<BSMINFO>() as u32,
            ..BSMINFO::default()
        };
        let mut ex_recipients_w = 0u32;
        assert_eq!(
            BroadcastSystemMessageExW(0, &mut ex_recipients_w, 0, 0, 0, &mut ex_w),
            0
        );
        let mut ex_a = BSMINFO {
            cbSize: size_of::<BSMINFO>() as u32,
            ..BSMINFO::default()
        };
        let mut ex_recipients_a = 0u32;
        assert_eq!(
            BroadcastSystemMessageExA(0, &mut ex_recipients_a, 0, 0, 0, &mut ex_a),
            0
        );
    }
}
