#![cfg(windows)]

use windows::Win32::Media::{IReferenceClock, IReferenceClockTimerControl};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::core::{GUID, Interface};

// CLSID_SystemReferenceClock - the DirectShow system clock implemented by quartz.dll.
const CLSID_SYSTEM_REFERENCE_CLOCK: GUID = GUID::from_u128(0xe436ebb1_524f_11ce_9f53_0020af0ba770);

#[test]
fn reference_clock_time_and_advisories_execute() {
    unsafe {
        let init = CoInitializeEx(None, COINIT_MULTITHREADED);
        if init.is_err() {
            eprintln!("com init failed - skipping");
            return;
        }

        let clock: windows::core::Result<IReferenceClock> =
            CoCreateInstance(&CLSID_SYSTEM_REFERENCE_CLOCK, None, CLSCTX_INPROC_SERVER);
        match clock {
            Ok(clock) => {
                let t1 = clock.GetTime();
                eprintln!("IReferenceClock.GetTime -> {:?}", t1);
                assert!(t1.is_ok(), "GetTime failed");
                let t2 = clock.GetTime().expect("second GetTime failed");
                assert!(t2 >= t1.unwrap(), "clock must not go backwards");

                let event = windows_sys::Win32::System::Threading::CreateEventW(
                    std::ptr::null(),
                    0,
                    0,
                    std::ptr::null(),
                );
                assert!(!event.is_null(), "event creation failed");
                let cookie =
                    clock.AdviseTime(t2, 10000i64, windows::Win32::Foundation::HANDLE(event as _));
                eprintln!("AdviseTime -> {cookie:?}");
                if let Ok(cookie) = cookie {
                    let un = clock.Unadvise(cookie);
                    eprintln!("Unadvise oneshot -> {un:?}");
                }

                let sem = windows_sys::Win32::System::Threading::CreateSemaphoreW(
                    std::ptr::null(),
                    0,
                    16,
                    std::ptr::null(),
                );
                assert!(!sem.is_null(), "semaphore creation failed");
                let pcookie = clock.AdvisePeriodic(
                    t2 + 100000,
                    100000,
                    windows::Win32::Foundation::HANDLE(sem as _),
                );
                eprintln!("AdvisePeriodic -> {pcookie:?}");
                if let Ok(pcookie) = pcookie {
                    let un = clock.Unadvise(pcookie);
                    eprintln!("Unadvise periodic -> {un:?}");
                }
                windows_sys::Win32::Foundation::CloseHandle(sem);
                windows_sys::Win32::Foundation::CloseHandle(event);

                let control: windows::core::Result<IReferenceClockTimerControl> = clock.cast();
                match control {
                    Ok(control) => {
                        let res = control.GetDefaultTimerResolution();
                        eprintln!("GetDefaultTimerResolution -> {res:?}");
                        if let Ok(res) = res {
                            let set = control.SetDefaultTimerResolution(res);
                            eprintln!("SetDefaultTimerResolution same-value -> {set:?}");
                        }
                    }
                    Err(e) => eprintln!("IReferenceClockTimerControl not available: {e}"),
                }
            }
            Err(e) => {
                eprintln!("system reference clock not creatable ({e}) - quartz unavailable");
                return;
            }
        }

        CoUninitialize();
    }
}
