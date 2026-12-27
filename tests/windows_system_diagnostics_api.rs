#![cfg(windows)]

use std::mem::size_of;
use std::ptr;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Diagnostics::Ceip::CeipIsOptedIn;
use windows_sys::Win32::System::Performance::HardwareCounterProfiling::{
    DisableThreadProfiling, EnableThreadProfiling, QueryThreadProfiling, ReadThreadProfilingData,
    PERFORMANCE_DATA,
};
use windows_sys::Win32::System::Threading::GetCurrentThread;

#[test]
fn ceip_opt_in_query_executes() {
    unsafe {
        std::hint::black_box(CeipIsOptedIn());
    }
}

#[test]
fn thread_profiling_enable_query_read_and_disable_round_trip() {
    unsafe {
        let thread = GetCurrentThread();
        let mut enabled = true;
        assert_eq!(QueryThreadProfiling(thread, &raw mut enabled), ERROR_SUCCESS);
        assert!(!enabled);

        let mut profiling = ptr::null_mut();
        assert_eq!(EnableThreadProfiling(thread, 0, 0, &raw mut profiling), ERROR_SUCCESS);
        assert!(!profiling.is_null());
        assert_eq!(QueryThreadProfiling(thread, &raw mut enabled), ERROR_SUCCESS);
        assert!(enabled);

        let mut data = PERFORMANCE_DATA::default();
        data.Size = size_of::<PERFORMANCE_DATA>() as u16;
        data.Version = 1;
        assert_eq!(ReadThreadProfilingData(profiling, 0, &raw mut data), ERROR_SUCCESS);
        assert_eq!(DisableThreadProfiling(profiling), ERROR_SUCCESS);
        assert_eq!(QueryThreadProfiling(thread, &raw mut enabled), ERROR_SUCCESS);
        assert!(!enabled);
    }
}
