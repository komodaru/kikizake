#![cfg(windows)]

use std::mem::size_of;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Media::{
    timeBeginPeriod, timeEndPeriod, timeGetDevCaps, timeGetSystemTime, timeGetTime, timeKillEvent,
    timeSetEvent, MMSYSERR_NOERROR, MMTIME, TIMECAPS, TIMERR_NOERROR, TIME_MS, TIME_ONESHOT,
};

static TIMER_CALLBACKS: AtomicUsize = AtomicUsize::new(0);

unsafe extern "system" fn timer_callback(
    _timer_id: u32,
    _message: u32,
    _user: usize,
    _dw1: usize,
    _dw2: usize,
) {
    TIMER_CALLBACKS.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn multimedia_timer_caps_period_time_and_callbacks_execute() {
    unsafe {
        let mut caps = TIMECAPS::default();
        assert_eq!(
            timeGetDevCaps(&raw mut caps, size_of::<TIMECAPS>() as u32),
            MMSYSERR_NOERROR
        );
        assert!(caps.wPeriodMin > 0);
        assert!(caps.wPeriodMin <= caps.wPeriodMax);

        let mut system_time = MMTIME {
            wType: TIME_MS,
            ..MMTIME::default()
        };
        assert_eq!(
            timeGetSystemTime(&raw mut system_time, size_of::<MMTIME>() as u32),
            MMSYSERR_NOERROR
        );
        let _milliseconds = system_time.u.ms;
        let _observed_ticks = timeGetTime();

        let period = caps.wPeriodMin;
        assert_eq!(timeBeginPeriod(period), TIMERR_NOERROR);
        assert_eq!(timeEndPeriod(period), TIMERR_NOERROR);

        TIMER_CALLBACKS.store(0, Ordering::SeqCst);
        let killed_timer = timeSetEvent(5_000, 0, Some(timer_callback), 0, TIME_ONESHOT);
        assert_ne!(killed_timer, 0);
        assert_eq!(timeKillEvent(killed_timer), TIMERR_NOERROR);
        assert_eq!(TIMER_CALLBACKS.load(Ordering::SeqCst), 0);

        let callback_timer = timeSetEvent(5, 0, Some(timer_callback), 0, TIME_ONESHOT);
        assert_ne!(callback_timer, 0);
        let deadline = Instant::now() + Duration::from_secs(2);
        while TIMER_CALLBACKS.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(TIMER_CALLBACKS.load(Ordering::SeqCst) > 0);
    }
}
