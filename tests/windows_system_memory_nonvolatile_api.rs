#![cfg(windows)]

mod native {
    pub mod dynamic;
}

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr;

use native::dynamic::Module;

type RtlDrainNonVolatileFlushFn = unsafe extern "system" fn(*const c_void) -> u32;
type RtlFillNonVolatileMemoryFn =
    unsafe extern "system" fn(*const c_void, *mut c_void, usize, u8, u32) -> u32;
type RtlFlushNonVolatileMemoryFn =
    unsafe extern "system" fn(*const c_void, *const c_void, usize, u32) -> u32;
type RtlFlushNonVolatileMemoryRangesFn =
    unsafe extern "system" fn(*const c_void, *const NvMemoryRange, usize, u32) -> u32;
type RtlFreeNonVolatileTokenFn = unsafe extern "system" fn(*const c_void) -> u32;
type RtlGetNonVolatileTokenFn =
    unsafe extern "system" fn(*const c_void, usize, *mut *mut c_void) -> u32;
type RtlWriteNonVolatileMemoryFn =
    unsafe extern "system" fn(*const c_void, *mut c_void, *const c_void, usize, u32) -> u32;

#[repr(C)]
struct NvMemoryRange {
    base_address: *mut c_void,
    length: usize,
}

#[test]
fn nonvolatile_memory_token_and_flush_paths_execute() {
    let Some(module) = Module::load(b"ntdll.dll\0") else {
        eprintln!("skip: ntdll.dll is unavailable");
        return;
    };
    macro_rules! proc {
        ($name:literal, $ty:ty) => {
            match module.proc(concat!($name, "\0").as_bytes()) {
                Some(proc) => unsafe { transmute::<*mut c_void, $ty>(proc) },
                None => {
                    eprintln!(concat!("skip: ", $name, " is unavailable"));
                    return;
                }
            }
        };
    }
    let drain: RtlDrainNonVolatileFlushFn =
        proc!("RtlDrainNonVolatileFlush", RtlDrainNonVolatileFlushFn);
    let fill: RtlFillNonVolatileMemoryFn =
        proc!("RtlFillNonVolatileMemory", RtlFillNonVolatileMemoryFn);
    let flush: RtlFlushNonVolatileMemoryFn =
        proc!("RtlFlushNonVolatileMemory", RtlFlushNonVolatileMemoryFn);
    let flush_ranges: RtlFlushNonVolatileMemoryRangesFn = proc!(
        "RtlFlushNonVolatileMemoryRanges",
        RtlFlushNonVolatileMemoryRangesFn
    );
    let free_token: RtlFreeNonVolatileTokenFn =
        proc!("RtlFreeNonVolatileToken", RtlFreeNonVolatileTokenFn);
    let get_token: RtlGetNonVolatileTokenFn =
        proc!("RtlGetNonVolatileToken", RtlGetNonVolatileTokenFn);
    let write: RtlWriteNonVolatileMemoryFn =
        proc!("RtlWriteNonVolatileMemory", RtlWriteNonVolatileMemoryFn);

    unsafe {
        let mut memory = [0u8; 256];
        let source = [0xa5u8; 256];
        let mut token = ptr::null_mut();
        let token_status = get_token(memory.as_ptr().cast(), memory.len(), &raw mut token);
        if token_status == 0 && !token.is_null() {
            assert_eq!(
                fill(token, memory.as_mut_ptr().cast(), memory.len(), 1, 0),
                0
            );
            assert!(memory.iter().all(|byte| *byte == 1));
            assert_eq!(
                write(
                    token,
                    memory.as_mut_ptr().cast(),
                    source.as_ptr().cast(),
                    source.len(),
                    0
                ),
                0
            );
            assert!(memory.iter().all(|byte| *byte == 0xa5));
            assert_eq!(flush(token, memory.as_ptr().cast(), memory.len(), 0), 0);
            let range = NvMemoryRange {
                base_address: memory.as_mut_ptr().cast(),
                length: memory.len(),
            };
            assert_eq!(flush_ranges(token, &raw const range, 1, 0), 0);
            assert_eq!(drain(token), 0);
            assert_eq!(free_token(token), 0);
        } else {
            assert_ne!(token_status, 0);
            assert_ne!(drain(ptr::null()), 0);
            assert_ne!(
                fill(ptr::null(), memory.as_mut_ptr().cast(), memory.len(), 1, 0),
                0
            );
            assert_ne!(
                flush(ptr::null(), memory.as_ptr().cast(), memory.len(), 0),
                0
            );
            let range = NvMemoryRange {
                base_address: memory.as_mut_ptr().cast(),
                length: memory.len(),
            };
            assert_ne!(flush_ranges(ptr::null(), &raw const range, 1, 0), 0);
            assert_ne!(free_token(ptr::null()), 0);
            assert_ne!(
                write(
                    ptr::null(),
                    memory.as_mut_ptr().cast(),
                    source.as_ptr().cast(),
                    source.len(),
                    0
                ),
                0
            );
        }
    }
}
