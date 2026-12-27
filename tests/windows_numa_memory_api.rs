#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::LibraryLoader::*;

#[test]
fn numa_memory_information_queries_execute() {
    unsafe {
        let kernel = GetModuleHandleA(windows_sys::core::s!("kernel32.dll"));
        assert!(!kernel.is_null());

        type NumapNodeFn = unsafe extern "system" fn(u16, *mut u32) -> windows_sys::core::BOOL;
        type NumaValueFn = unsafe extern "system" fn(u16, *mut f64) -> windows_sys::core::BOOL;

        let closest_ptr = GetProcAddress(
            kernel,
            windows_sys::core::s!("GetNumaNodeMemoryClosestInitiatorNode"),
        );
        let rbw_ptr = GetProcAddress(
            kernel,
            windows_sys::core::s!("GetNumaNodeMemoryReadBandwidth"),
        );
        let wbw_ptr = GetProcAddress(
            kernel,
            windows_sys::core::s!("GetNumaNodeMemoryWriteBandwidth"),
        );
        let rl_ptr = GetProcAddress(
            kernel,
            windows_sys::core::s!("GetNumaNodeMemoryReadLatency"),
        );
        let wl_ptr = GetProcAddress(
            kernel,
            windows_sys::core::s!("GetNumaNodeMemoryWriteLatency"),
        );

        if closest_ptr.is_none() {
            eprintln!("numa memory information APIs not present on this Windows build - skipping");
            return;
        }

        let closest: NumapNodeFn = std::mem::transmute(closest_ptr);
        let mut initiator = 0u32;
        let closest_ok = closest(0, &mut initiator);
        eprintln!(
            "GetNumaNodeMemoryClosestInitiatorNode result {closest_ok} initiator {initiator}"
        );

        if let Some(f) = rbw_ptr {
            let f: NumaValueFn = std::mem::transmute(f);
            let mut value = 0.0f64;
            let ok = f(0, &mut value);
            eprintln!("GetNumaNodeMemoryReadBandwidth result {ok} value {value}");
        }
        if let Some(f) = wbw_ptr {
            let f: NumaValueFn = std::mem::transmute(f);
            let mut value = 0.0f64;
            let ok = f(0, &mut value);
            eprintln!("GetNumaNodeMemoryWriteBandwidth result {ok} value {value}");
        }
        if let Some(f) = rl_ptr {
            let f: NumaValueFn = std::mem::transmute(f);
            let mut value = 0.0f64;
            let ok = f(0, &mut value);
            eprintln!("GetNumaNodeMemoryReadLatency result {ok} value {value}");
        }
        if let Some(f) = wl_ptr {
            let f: NumaValueFn = std::mem::transmute(f);
            let mut value = 0.0f64;
            let ok = f(0, &mut value);
            eprintln!("GetNumaNodeMemoryWriteLatency result {ok} value {value}");
        }

        let _ = ptr::null::<u8>();
    }
}
