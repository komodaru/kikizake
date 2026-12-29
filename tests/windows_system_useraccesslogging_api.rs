#![cfg(windows)]

mod native {
    pub mod dynamic;
}

use std::mem::transmute;

use native::dynamic::Module;
use windows_sys::Win32::System::UserAccessLogging::UAL_DATA_BLOB;

type UalBlobFn = unsafe extern "system" fn(*const UAL_DATA_BLOB) -> i32;

// UalRegisterProduct is reference-only: a successful call records persistent
// product-registration state on the machine.
#[test]
fn user_access_logging_malformed_blobs_execute_deterministic_error_paths() {
    let Some(module) = Module::load(b"ualapi.dll\0") else {
        eprintln!("skip: ualapi.dll is not installed");
        return;
    };
    let (Some(start), Some(stop), Some(instrument)) = (
        module.proc(b"UalStart\0"),
        module.proc(b"UalStop\0"),
        module.proc(b"UalInstrument\0"),
    ) else {
        eprintln!("skip: ualapi.dll lacks the expected exports");
        return;
    };
    let start: UalBlobFn = unsafe { transmute(start) };
    let stop: UalBlobFn = unsafe { transmute(stop) };
    let instrument: UalBlobFn = unsafe { transmute(instrument) };

    unsafe {
        let blob = UAL_DATA_BLOB::default();
        for operation in [start, stop, instrument] {
            let result = operation(&raw const blob);
            assert_ne!(result, 0, "a zero-sized UAL blob must not be accepted");
        }
    }
}
