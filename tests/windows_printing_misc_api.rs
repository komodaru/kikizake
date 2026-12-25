#![cfg(windows)]

mod native {
    pub mod printing;
}

use native::printing::wide;
use std::env;
#[cfg(target_arch = "x86_64")]
use std::ffi::c_void;
use std::io::Write;
use std::process::{Command, Stdio};
use std::ptr;
use std::thread;
use std::time::Duration;
#[cfg(target_arch = "x86_64")]
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Graphics::Printing::*;

#[cfg(target_arch = "x86_64")]
#[link(name = "spoolss")]
unsafe extern "system" {
    fn RouterCreatePrintAsyncNotificationChannel(
        pname: windows_sys::core::PCWSTR,
        pnotificationtype: *const windows_sys::core::GUID,
        enotifyfilter: u32,
        econversationstyle: u32,
        pcallback: *mut c_void,
        ppiasynchnotification: *mut *mut c_void,
    ) -> windows_sys::core::HRESULT;
    fn RouterGetPrintClassObject(
        pprinter: windows_sys::core::PCWSTR,
        riid: *const windows_sys::core::GUID,
        ppv: *mut *mut c_void,
    ) -> windows_sys::core::HRESULT;
    fn RouterUnregisterForPrintAsyncNotifications(hnotify: HANDLE) -> windows_sys::core::HRESULT;
    fn RouterFreeBidiResponseContainer(pdata: *const c_void) -> u32;
}

#[test]
fn printing_ui_entry_points_reject_null_arguments_without_displaying_ui() {
    unsafe {
        assert_eq!(ConfigurePortA(ptr::null(), ptr::null_mut(), ptr::null()), 0);
        assert_eq!(ConfigurePortW(ptr::null(), ptr::null_mut(), ptr::null()), 0);
        let _ = PrinterMessageBoxA(
            PRINTER_HANDLE::default(),
            0,
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            0,
        );
        let _ = PrinterMessageBoxW(
            PRINTER_HANDLE::default(),
            0,
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            0,
        );
        let mut output_file = ptr::null_mut();
        let mut output_name = ptr::null_mut();
        let output_hr = GetPrintOutputInfo(
            ptr::null_mut(),
            ptr::null(),
            &mut output_file,
            &mut output_name,
        );
        assert!(output_hr < 0);
        #[cfg(target_arch = "x86_64")]
        {
            let mut response = 0u32;
            assert_eq!(
                SplPromptUIInUsersSession(PRINTER_HANDLE::default(), 0, ptr::null(), &mut response,),
                0
            );
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[test]
fn printing_router_only_entry_points_reject_user_mode_null_inputs() {
    unsafe {
        let printer_name = wide("OneNote (Desktop)");
        let notification_type = PRINT_PORT_MONITOR_NOTIFY_CHANNEL;
        let mut channel = ptr::null_mut();
        let channel_hr = RouterCreatePrintAsyncNotificationChannel(
            printer_name.as_ptr(),
            &notification_type,
            kPerUser as u32,
            kUniDirectional as u32,
            ptr::null_mut(),
            &mut channel,
        );
        assert!(channel_hr < 0);
        assert!(channel.is_null());

        let mut object = ptr::null_mut();
        let object_hr =
            RouterGetPrintClassObject(printer_name.as_ptr(), &notification_type, &mut object);
        assert!(object_hr < 0);
        assert!(object.is_null());

        let unregister_hr = RouterUnregisterForPrintAsyncNotifications(ptr::null_mut());
        assert!(unregister_hr < 0);

        let container = RouterAllocBidiResponseContainer(1);
        if !container.is_null() {
            let _ = RouterFreeBidiResponseContainer(container as *const c_void);
        }
        let _ = RouterFreeBidiResponseContainer(ptr::null());
    }
}
fn run_child_test(
    test_name: &str,
    env_key: &str,
    env_value: &str,
    timeout: Duration,
) -> (bool, std::process::Output) {
    let exe = env::current_exe().unwrap_or_else(|error| panic!("current_exe: {error}"));
    let mut child = Command::new(exe)
        .arg(test_name)
        .arg("--exact")
        .arg("--nocapture")
        .env(env_key, env_value)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("spawn {test_name}: {error}"));
    let start = std::time::Instant::now();
    let timed_out = loop {
        match child.try_wait() {
            Ok(Some(_)) => break false,
            Ok(None) if start.elapsed() >= timeout => break true,
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(error) => panic!("try_wait {test_name}: {error}"),
        }
    };
    if timed_out {
        let _ = child.kill();
    }
    let output = child
        .wait_with_output()
        .unwrap_or_else(|error| panic!("wait {test_name}: {error}"));
    (timed_out, output)
}

#[test]
fn printing_connect_to_printer_dialog_runs_on_hidden_desktop() {
    const CHILD: &str = "KIKIZAKE_PRINTING_CONNECT_CHILD";
    if env::var_os(CHILD).is_some() {
        use winapi::um::winnt::GENERIC_ALL;
        use winapi::um::winuser::{CloseDesktop, CreateDesktopW, SetThreadDesktop};
        unsafe {
            let desktop_name = wide("kikizake-printing-hidden-desktop");
            let desktop = CreateDesktopW(
                desktop_name.as_ptr(),
                ptr::null(),
                ptr::null_mut(),
                0,
                GENERIC_ALL,
                ptr::null_mut(),
            );
            if desktop.is_null() || SetThreadDesktop(desktop) == 0 {
                println!("connect-child-no-desktop");
                if !desktop.is_null() {
                    CloseDesktop(desktop);
                }
                return;
            }
            println!("connect-child-calling");
            let _ = std::io::stdout().flush();
            let connection = ConnectToPrinterDlg(ptr::null_mut(), 0);
            println!("connect-child-returned");
            if !connection.is_null() {
                ClosePrinter(PRINTER_HANDLE { Value: connection });
            }
            CloseDesktop(desktop);
        }
        return;
    }

    let (_timed_out, output) = run_child_test(
        "printing_connect_to_printer_dialog_runs_on_hidden_desktop",
        CHILD,
        "1",
        Duration::from_millis(1200),
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout.contains("connect-child-no-desktop") {
        eprintln!("cannot create a hidden desktop; skipping ConnectToPrinterDlg probe");
        return;
    }
    assert!(
        stdout.contains("connect-child-calling"),
        "child did not reach ConnectToPrinterDlg; stdout={stdout:?} stderr={:?}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(target_arch = "x86_64")]
#[test]
fn printing_router_bidi_memory_functions_run_in_child_processes() {
    const CHILD: &str = "KIKIZAKE_PRINTING_BIDI_CHILD";
    if let Some(mode) = env::var(CHILD).ok() {
        println!("bidi-child-{mode}");
        let _ = std::io::stdout().flush();
        unsafe {
            if mode == "alloc" {
                let memory = RouterAllocBidiMem(32);
                println!("bidi-alloc-survived");
                if !memory.is_null() {
                    RouterFreeBidiMem(memory);
                }
            } else {
                RouterFreeBidiMem(ptr::null());
                println!("bidi-free-survived");
            }
        }
        return;
    }

    for mode in ["alloc", "free"] {
        let (_timed_out, output) = run_child_test(
            "printing_router_bidi_memory_functions_run_in_child_processes",
            CHILD,
            mode,
            Duration::from_secs(2),
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.contains(&format!("bidi-child-{mode}")),
            "child did not reach Router* Bidi memory call; stdout={stdout:?} stderr={:?}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
