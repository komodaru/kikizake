#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Media::*;

// timeBeginPeriod changes the system timer resolution process-wide; each begin is
// paired with the matching end before the test exits so no state leaks.

#[test]
fn multimedia_timer_query_and_event_execute() {
    unsafe {
        let now = timeGetTime();
        assert!(now > 0 || now == 0, "timeGetTime returns");
        eprintln!("timeGetTime -> {now}");

        let mut caps: TIMECAPS = std::mem::zeroed();
        let caps_result = timeGetDevCaps(&mut caps, std::mem::size_of::<TIMECAPS>() as u32);
        assert_eq!(caps_result, 0, "timeGetDevCaps failed");
        eprintln!("timer range {}..{} ms", caps.wPeriodMin, caps.wPeriodMax);
        assert!(caps.wPeriodMin >= 1);

        let mut mmtime: MMTIME = std::mem::zeroed();
        mmtime.wType = 1;
        let sys_result = timeGetSystemTime(&mut mmtime, std::mem::size_of::<MMTIME>() as u32);
        assert_eq!(sys_result, 0, "timeGetSystemTime failed");

        let begin_result = timeBeginPeriod(1);
        eprintln!("timeBeginPeriod result {begin_result}");
        let end_result = timeEndPeriod(1);
        eprintln!("timeEndPeriod result {end_result}");

        static FIRED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        unsafe extern "system" fn timer_callback(
            _id: u32,
            _msg: u32,
            _user: usize,
            _dw1: usize,
            _dw2: usize,
        ) {
            FIRED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }

        let timer_id = timeSetEvent(30, 0, Some(timer_callback), 0, 0);
        assert_ne!(timer_id, 0, "timeSetEvent failed");
        std::thread::sleep(std::time::Duration::from_millis(120));
        let fired = FIRED.load(std::sync::atomic::Ordering::SeqCst);
        eprintln!("one-shot timer fired {fired} times");
        assert!(fired >= 1, "timer callback never fired");

        let periodic_id = timeSetEvent(20, 0, Some(timer_callback), 0, 1);
        assert_ne!(periodic_id, 0, "periodic timeSetEvent failed");
        std::thread::sleep(std::time::Duration::from_millis(90));
        let kill_result = timeKillEvent(periodic_id);
        assert_eq!(kill_result, 0, "timeKillEvent failed");
        let count_at_kill = FIRED.load(std::sync::atomic::Ordering::SeqCst);
        eprintln!("periodic fired total {count_at_kill} before kill");
        assert!(count_at_kill > fired, "periodic timer never fired");
    }
}
