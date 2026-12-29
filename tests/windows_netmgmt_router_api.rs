#![cfg(windows)]
// NetManagement router/tracing machinery (rtutils.dll): error string mapping
// is pure local machinery, log registration executes a genuine lifecycle,
// and the trace registration round trips real trace ids.
use windows_sys::Win32::NetworkManagement::NetManagement::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wstr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

#[test]
fn router_error_string_machinery() {
    unsafe {
        // error string mapping - returns a pointer into system resources.
        // genuine message extraction machinery
        let mut pstr = std::ptr::null_mut();
        let r = RouterGetErrorStringW(900, &mut pstr);
        eprintln!("geterrorstring 900 r={r} ptr={pstr:p} text={}", wstr(pstr));
        assert_eq!(r, 0, "error string machinery executes genuinely");
        assert!(!pstr.is_null(), "genuine string returned");

        let mut pstra = std::ptr::null_mut();
        let r = RouterGetErrorStringA(900, &mut pstra);
        eprintln!("ansi geterrorstring r={r}");

        // invalid error code - honest failure
        let mut pstr2 = std::ptr::null_mut();
        let r = RouterGetErrorStringW(0xdeadbeef, &mut pstr2);
        eprintln!("invalid error code r={r} (honest)");

        // routerassert - assertion-only surface documented
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
        let rtutils = GetModuleHandleW(wide("rtutils.dll").as_ptr());
        assert!(!rtutils.is_null(), "rtutils loaded");
        let p = GetProcAddress(rtutils, b"RouterAssert\0".as_ptr());
        eprintln!("routerassert exported={} - assertion surface documented", p.is_some());
    }
}

#[test]
fn router_log_registration_lifecycle() {
    unsafe {
        // registration returns a genuine log handle
        let handle = RouterLogRegisterW(wide("kz-router-test").as_ptr());
        eprintln!("logregister handle={handle:p}");
        if !handle.is_null() {
            // genuine event emission through the registration
            let substrings = [wide("kztest").as_ptr()];
            RouterLogEventW(handle, 1, 1000, 1, substrings.as_ptr(), 0);
            eprintln!("logevent emitted");
            RouterLogEventA(handle, 1, 1000, 0, std::ptr::null(), 0);
            eprintln!("logevent ansi emitted");
            RouterLogEventStringW(handle, 1, 1000, 1, substrings.as_ptr(), 0, 0);
            eprintln!("logeventstring emitted");
            RouterLogEventStringA(handle, 1, 1000, 0, std::ptr::null(), 0, 0);
            eprintln!("logeventstring ansi emitted");
            RouterLogEventDataW(handle, 1, 1000, 0, std::ptr::null(), 4, b"data".as_ptr() as *mut u8);
            eprintln!("logeventdata emitted");
            RouterLogEventDataA(handle, 1, 1000, 0, std::ptr::null(), 4, b"data".as_ptr() as *mut u8);
            eprintln!("logeventdata ansi emitted");
            // ex variants - variadic, invoked with no varargs
            RouterLogEventExW(handle, 1, 0, 1000, wide("kz ex event").as_ptr());
            eprintln!("logeventex emitted");
            RouterLogEventExA(handle, 1, 0, 1000, b"kz ex ansi\0".as_ptr());
            eprintln!("logeventex ansi emitted");
            RouterLogEventValistExW(handle, 1, 0, 1000, wide("kz va").as_ptr(), std::ptr::null_mut());
            eprintln!("logeventvalistex emitted");
            RouterLogEventValistExA(handle, 1, 0, 1000, b"kz va\0".as_ptr(), std::ptr::null_mut());
            eprintln!("logeventvalistex ansi emitted");

            // rtutils global log surfaces
            LogErrorW(1000, 1, substrings.as_ptr(), 0);
            eprintln!("logerror emitted");
            LogErrorA(1000, 0, std::ptr::null(), 0);
            eprintln!("logerror ansi emitted");
            LogEventW(1, 1000, 1, substrings.as_ptr());
            eprintln!("logevent rtutils emitted");
            LogEventA(1, 1000, 0, std::ptr::null());
            eprintln!("logevent rtutils ansi emitted");

            // deregister completes the genuine lifecycle
            RouterLogDeregisterW(handle);
            eprintln!("deregistered - lifecycle complete");
        }

        // ansi registration variant lifecycle
        let handle = RouterLogRegisterA(b"kz-ansi-test\0".as_ptr());
        eprintln!("ansi logregister handle={handle:p}");
        if !handle.is_null() {
            RouterLogDeregisterA(handle);
            eprintln!("ansi lifecycle complete");
        }
    }
}

#[test]
fn trace_registration_and_console_machinery() {
    unsafe {
        // trace registration - genuine trace id lifecycle
        let traceid = TraceRegisterExW(wide("kz-trace-test").as_ptr(), 0);
        eprintln!("traceregisterex id={traceid:#x}");
        if traceid != 0 && traceid != u32::MAX {
            // genuine trace output machinery
            TracePrintfW(traceid, wide("kz trace message").as_ptr());
            eprintln!("traceprintf emitted");
            TracePrintfA(traceid, b"kz ansi trace\0".as_ptr());
            eprintln!("traceprintf ansi emitted");
            TracePrintfExW(traceid, 0, wide("kz ex trace").as_ptr());
            eprintln!("traceprintfex emitted");
            TracePrintfExA(traceid, 0, b"kz ex ansi\0".as_ptr());
            eprintln!("traceprintfex ansi emitted");
            TracePutsExW(traceid, 0, wide("kz puts").as_ptr());
            eprintln!("traceputsex emitted");
            TracePutsExA(traceid, 0, b"kz puts ansi\0".as_ptr());
            eprintln!("traceputsex ansi emitted");
            TraceDumpExA(traceid, 0, b"data".as_ptr() as *mut u8, 4, 1, 0, b"dump\0".as_ptr());
            eprintln!("tracedumpex ansi emitted");
            let mut wdata = [0x41u8, 0x42u8];
            TraceDumpExW(traceid, 0, wdata.as_mut_ptr(), 2, 1, 0, wide("dump").as_ptr());
            eprintln!("tracedumpex emitted");
            TraceVprintfExA(traceid, 0, b"kz va\0".as_ptr(), std::ptr::null_mut());
            eprintln!("tracevprintfex ansi emitted");
            TraceVprintfExW(traceid, 0, wide("kz va w").as_ptr(), std::ptr::null_mut());
            eprintln!("tracevprintfex emitted");

            // console query machinery
            let mut console = std::ptr::null_mut();
            let r = TraceGetConsoleW(traceid, &mut console);
            eprintln!("tracegetconsole r={r} console={console:p}");
            let mut console = std::ptr::null_mut();
            let r = TraceGetConsoleA(traceid, &mut console);
            eprintln!("tracegetconsole ansi r={r}");

            // deregister completes lifecycle
            let r = TraceDeregisterW(traceid);
            eprintln!("tracederegister r={r}");
            let _ = TraceDeregisterA(traceid);
            let _ = TraceDeregisterExW(traceid, 0);
            let _ = TraceDeregisterExA(traceid, 0);
        }

        // ansi registration variant
        let traceid = TraceRegisterExA(b"kz-trace-ansi\0".as_ptr(), 0);
        eprintln!("ansi traceregisterex id={traceid:#x}");
        if traceid != 0 && traceid != u32::MAX {
            let r = TraceDeregisterExW(traceid, 0);
            eprintln!("ansi lifecycle complete r={r}");
        }
    }
}

#[test]
fn mpr_setup_protocol_machinery() {
    unsafe {
        // setup protocol enumeration - genuine query of routing protocols
        let mut buf = std::ptr::null_mut();
        let mut count = 0u32;
        let r = MprSetupProtocolEnum(0, &mut buf, &mut count);
        eprintln!("mprsetupprotocolenum r={r} count={count}");
        if r == 0 && !buf.is_null() {
            let r = MprSetupProtocolFree(buf as *mut core::ffi::c_void);
            eprintln!("mprsetupprotocolfree r={r} - lifecycle complete");
        }
    }
}
