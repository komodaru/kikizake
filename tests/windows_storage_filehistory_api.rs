#![cfg(windows)]

mod native {
    pub mod dynamic;
}

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr;

use native::dynamic::Module;
use windows_sys::Win32::Storage::FileHistory::FH_SERVICE_PIPE_HANDLE;

type ServiceCall = unsafe extern "system" fn(FH_SERVICE_PIPE_HANDLE) -> i32;
type FhServiceOpenPipeFn = unsafe extern "system" fn(i32, *mut FH_SERVICE_PIPE_HANDLE) -> i32;
type FhServiceStartBackupFn = unsafe extern "system" fn(FH_SERVICE_PIPE_HANDLE, i32) -> i32;
type FhServiceStopBackupFn = unsafe extern "system" fn(FH_SERVICE_PIPE_HANDLE, i32) -> i32;

fn wide_service() -> Option<(Module, FhServiceOpenPipeFn, ServiceCall)> {
    let module = Module::load(b"fhsvcctl.dll\0")?;
    let open = unsafe {
        transmute::<*mut c_void, FhServiceOpenPipeFn>(module.proc(b"FhServiceOpenPipe\0")?)
    };
    let close =
        unsafe { transmute::<*mut c_void, ServiceCall>(module.proc(b"FhServiceClosePipe\0")?) };
    Some((module, open, close))
}

#[test]
fn file_history_pipe_open_close_and_invalid_handle_error_paths_execute() {
    let Some((module, open, close)) = wide_service() else {
        eprintln!("skip: fhsvcctl.dll is not installed");
        return;
    };
    macro_rules! proc {
        ($name:literal, $ty:ty) => {
            unsafe {
                transmute::<*mut c_void, $ty>(module.proc(concat!($name, "\0").as_bytes()).unwrap())
            }
        };
    }
    let reload: ServiceCall = proc!("FhServiceReloadConfiguration", ServiceCall);
    let start: FhServiceStartBackupFn = proc!("FhServiceStartBackup", FhServiceStartBackupFn);
    let stop: FhServiceStopBackupFn = proc!("FhServiceStopBackup", FhServiceStopBackupFn);
    let block: ServiceCall = proc!("FhServiceBlockBackup", ServiceCall);
    let unblock: ServiceCall = proc!("FhServiceUnblockBackup", ServiceCall);

    unsafe {
        let mut pipe = ptr::null_mut();
        let open_result = open(0, &raw mut pipe);
        if open_result == 0 {
            assert!(!pipe.is_null());
            assert_eq!(close(pipe), 0);
        }

        assert_ne!(close(ptr::null_mut()), 0);
        assert_ne!(reload(ptr::null_mut()), 0);
        assert_ne!(start(ptr::null_mut(), 1), 0);
        assert_ne!(stop(ptr::null_mut(), 1), 0);
        assert_ne!(block(ptr::null_mut()), 0);
        assert_ne!(unblock(ptr::null_mut()), 0);
    }
}
