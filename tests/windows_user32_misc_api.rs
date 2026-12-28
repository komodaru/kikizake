#![cfg(windows)]
#![allow(non_snake_case)]

use std::ptr;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_A, VK_S};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn wsprintf_formatting_execute() {
    unsafe {
        let mut bufa = [0u8; 128];
        let fmt: Vec<u8> = b"value %d and %s\0".to_vec();
        let arg: Vec<u8> = b"text\0".to_vec();
        let len = wsprintfA(bufa.as_mut_ptr(), fmt.as_ptr(), 42, arg.as_ptr());
        eprintln!(
            "wsprintfA len {len} buf {}",
            String::from_utf8_lossy(&bufa[..len as usize])
        );
        assert_eq!(&bufa[..len as usize], b"value 42 and text");

        let mut bufw = [0u16; 128];
        let fmtw = wide_string("value %d");
        let lenw = wsprintfW(bufw.as_mut_ptr(), fmtw.as_ptr(), 42);
        eprintln!("wsprintfW len {lenw}");
        assert_eq!(String::from_utf16_lossy(&bufw[..lenw as usize]), "value 42");

        let mut bufa2 = [0u8; 128];
        let len2 = wvsprintfA(
            bufa2.as_mut_ptr(),
            fmt.as_ptr(),
            [42usize, arg.as_ptr() as usize].as_ptr() as _,
        );
        eprintln!("wvsprintfA len {len2}");
        let mut bufw2 = [0u16; 128];
        let fmtw2 = wide_string("value %d");
        let lenw2 = wvsprintfW(bufw2.as_mut_ptr(), fmtw2.as_ptr(), [42usize].as_ptr() as _);
        eprintln!("wvsprintfW len {lenw2}");
    }
}

#[test]
fn timers_accelerators_and_thread_windows_execute() {
    unsafe {
        // hidden window for timer ownership
        static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let class = wide_string(&format!("kikizake-timer-{}-{}", std::process::id(), n));
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(DefWindowProcW);
        wc.lpszClassName = class.as_ptr();
        assert_ne!(RegisterClassExW(&wc), 0);
        let hwnd = CreateWindowExW(
            0,
            class.as_ptr(),
            ptr::null(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            100,
            100,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!hwnd.is_null());

        let timer = SetTimer(hwnd, 99, 60000, None);
        assert_ne!(timer, 0, "SetTimer failed");
        let coalesced = SetCoalescableTimer(hwnd, 98, 60000, None, 1000);
        assert_ne!(coalesced, 0, "SetCoalescableTimer failed");
        assert_ne!(KillTimer(hwnd, 99), 0, "KillTimer failed");
        assert_ne!(KillTimer(hwnd, 98), 0, "KillTimer coalesced failed");

        // accelerator tables - owned resources
        let accel = ACCEL {
            fVirt: FVIRTKEY | FCONTROL,
            key: VK_S as u16,
            cmd: 1001,
        };
        let table = CreateAcceleratorTableW(&accel as *const _ as *mut _, 1);
        assert!(!table.is_null(), "CreateAcceleratorTableW failed");
        let copied = CopyAcceleratorTableW(table, ptr::null_mut(), 0);
        eprintln!("CopyAcceleratorTableW count {copied}");
        let mut buf = [std::mem::zeroed::<ACCEL>(); 4];
        let got = CopyAcceleratorTableW(table, buf.as_mut_ptr(), 4);
        assert_eq!(got, 1, "copy returns one accel");
        assert_eq!(buf[0].cmd, 1001, "accel round-trips");
        assert_ne!(
            DestroyAcceleratorTable(table),
            0,
            "DestroyAcceleratorTable failed"
        );

        let accel_a = ACCEL {
            fVirt: FVIRTKEY,
            key: VK_A as u16,
            cmd: 1002,
        };
        let table_a = CreateAcceleratorTableA(&accel_a as *const _ as *mut _, 1);
        assert!(!table_a.is_null(), "CreateAcceleratorTableA failed");
        eprintln!(
            "CopyAcceleratorTableA count {}",
            CopyAcceleratorTableA(table_a, ptr::null_mut(), 0)
        );
        DestroyAcceleratorTable(table_a);

        // LoadAccelerators failure - no such resource
        let la = LoadAcceleratorsW(
            ptr::null_mut(),
            wide_string("kikizake-no-such-accel").as_ptr(),
        );
        assert!(la.is_null(), "LoadAcceleratorsW nonexistent fails");
        let la_a = LoadAcceleratorsA(ptr::null_mut(), b"kikizake-no-such-accel\0".as_ptr() as _);
        assert!(la_a.is_null(), "LoadAcceleratorsA nonexistent fails");

        // thread window enumeration - genuine enumeration of this thread's windows
        static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        unsafe extern "system" fn enum_thread_cb(
            _hwnd: windows_sys::Win32::Foundation::HWND,
            _lp: isize,
        ) -> i32 {
            COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            1
        }
        COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
        let tid = windows_sys::Win32::System::Threading::GetCurrentThreadId();
        let en = EnumThreadWindows(tid, Some(enum_thread_cb), 0);
        eprintln!(
            "EnumThreadWindows result {en} count {}",
            COUNT.load(std::sync::atomic::Ordering::SeqCst)
        );

        // system window queries - read only
        let desktop = GetDesktopWindow();
        eprintln!("GetDesktopWindow null={}", desktop.is_null());
        let shell = GetShellWindow();
        eprintln!("GetShellWindow null={}", shell.is_null());
        let fg = GetForegroundWindow();
        eprintln!("GetForegroundWindow null={}", fg.is_null());

        // class string queries
        let mut cbuf = [0u16; 64];
        let cn = RealGetWindowClassW(hwnd, cbuf.as_mut_ptr(), 64);
        assert!(cn > 0, "RealGetWindowClassW returns the class");
        let mut cabuf = [0u8; 64];
        let cna = RealGetWindowClassA(hwnd, cabuf.as_mut_ptr(), 64);
        eprintln!("RealGetWindowClassA len {cna}");

        // internal window text
        let title = wide_string("internal-title");
        SetWindowTextW(hwnd, title.as_ptr());
        let mut ibuf = [0u16; 64];
        let ilen = InternalGetWindowText(hwnd, ibuf.as_mut_ptr(), 64);
        assert!(ilen > 0, "InternalGetWindowText returns text");

        // window state queries
        eprintln!("IsGUIThread {}", IsGUIThread(1));
        eprintln!("IsHungAppWindow {}", IsHungAppWindow(hwnd));
        eprintln!("IsProcessDPIAware {}", IsProcessDPIAware());

        DestroyWindow(hwnd);
        UnregisterClassW(class.as_ptr(), ptr::null_mut());
    }
}
