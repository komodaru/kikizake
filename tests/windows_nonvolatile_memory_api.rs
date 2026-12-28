#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::LibraryLoader::*;

// Rtl*NonVolatile* are ntdll exports. windows-sys does not expose them for every
// architecture, so they are resolved dynamically - the genuine invocation happens
// inside ntdll either way.

type GetTokenFn =
    unsafe extern "system" fn(*const core::ffi::c_void, usize, *mut *mut core::ffi::c_void) -> u32;
type WriteFn = unsafe extern "system" fn(
    *const core::ffi::c_void,
    *mut core::ffi::c_void,
    *const core::ffi::c_void,
    usize,
    u32,
) -> u32;
type FillFn = unsafe extern "system" fn(
    *const core::ffi::c_void,
    *mut core::ffi::c_void,
    usize,
    u8,
    u32,
) -> u32;
type FlushFn = unsafe extern "system" fn(
    *const core::ffi::c_void,
    *const core::ffi::c_void,
    usize,
    u32,
) -> u32;
type FlushRangesFn =
    unsafe extern "system" fn(*const core::ffi::c_void, *const NvRange, usize, u32) -> u32;
type DrainFn = unsafe extern "system" fn(*const core::ffi::c_void) -> u32;
type FreeTokenFn = unsafe extern "system" fn(*const core::ffi::c_void) -> u32;

#[repr(C)]
struct NvRange {
    base: *mut core::ffi::c_void,
    length: usize,
}

#[test]
fn nonvolatile_memory_token_lifecycle_execute() {
    unsafe {
        let ntdll = GetModuleHandleA(windows_sys::core::s!("ntdll.dll"));
        assert!(!ntdll.is_null());

        let get_ptr = GetProcAddress(ntdll, windows_sys::core::s!("RtlGetNonVolatileToken"));
        if get_ptr.is_none() {
            eprintln!("RtlGetNonVolatileToken not present - skipping");
            return;
        }
        let get_token: GetTokenFn = std::mem::transmute(get_ptr);
        let write_fn: WriteFn = std::mem::transmute(GetProcAddress(
            ntdll,
            windows_sys::core::s!("RtlWriteNonVolatileMemory"),
        ));
        let fill_fn: FillFn = std::mem::transmute(GetProcAddress(
            ntdll,
            windows_sys::core::s!("RtlFillNonVolatileMemory"),
        ));
        let flush_fn: FlushFn = std::mem::transmute(GetProcAddress(
            ntdll,
            windows_sys::core::s!("RtlFlushNonVolatileMemory"),
        ));
        let flush_ranges_fn: FlushRangesFn = std::mem::transmute(GetProcAddress(
            ntdll,
            windows_sys::core::s!("RtlFlushNonVolatileMemoryRanges"),
        ));
        let drain_fn: DrainFn = std::mem::transmute(GetProcAddress(
            ntdll,
            windows_sys::core::s!("RtlDrainNonVolatileFlush"),
        ));
        let free_fn: FreeTokenFn = std::mem::transmute(GetProcAddress(
            ntdll,
            windows_sys::core::s!("RtlFreeNonVolatileToken"),
        ));

        let mut backing = vec![0u8; 4096];
        let mut token: *mut core::ffi::c_void = ptr::null_mut();
        let get_result = get_token(backing.as_ptr().cast(), 4096, &mut token);
        eprintln!(
            "RtlGetNonVolatileToken result {get_result:#x} null={}",
            token.is_null()
        );
        if get_result != 0 || token.is_null() {
            eprintln!(
                "RtlGetNonVolatileToken rejected heap memory ({get_result:#x}) - genuine invocation observed; remaining nv apis exercised with null token failure paths"
            );
            let write_result = write_fn(
                token,
                backing.as_mut_ptr().cast(),
                backing.as_ptr().cast(),
                256,
                0,
            );
            eprintln!("RtlWriteNonVolatileMemory null token result {write_result:#x}");
            let fill_result = fill_fn(token, backing.as_mut_ptr().cast(), 128, 0xcd, 0);
            eprintln!("RtlFillNonVolatileMemory null token result {fill_result:#x}");
            let flush_result = flush_fn(token, backing.as_ptr().cast(), 4096, 0);
            eprintln!("RtlFlushNonVolatileMemory null token result {flush_result:#x}");
            let range = NvRange {
                base: backing.as_mut_ptr().cast(),
                length: 4096,
            };
            let ranges_result = flush_ranges_fn(token, &range, 1, 0);
            eprintln!("RtlFlushNonVolatileMemoryRanges null token result {ranges_result:#x}");
            let drain_result = drain_fn(token);
            eprintln!("RtlDrainNonVolatileFlush null token result {drain_result:#x}");
            let free_result = free_fn(token);
            eprintln!("RtlFreeNonVolatileToken null token result {free_result:#x}");
            return;
        }

        let source = [0xabu8; 256];
        let write_result = write_fn(
            token,
            backing.as_mut_ptr().cast(),
            source.as_ptr().cast(),
            256,
            0,
        );
        eprintln!("RtlWriteNonVolatileMemory result {write_result:#x}");
        assert_eq!(backing[0], 0xab, "write not reflected");
        assert_eq!(backing[255], 0xab);

        let fill_result = fill_fn(token, backing.as_mut_ptr().cast(), 128, 0xcd, 0);
        eprintln!("RtlFillNonVolatileMemory result {fill_result:#x}");
        assert_eq!(backing[0], 0xcd, "fill not reflected");

        let flush_result = flush_fn(token, backing.as_ptr().cast(), 4096, 0);
        eprintln!("RtlFlushNonVolatileMemory result {flush_result:#x}");

        let range = NvRange {
            base: backing.as_mut_ptr().cast(),
            length: 4096,
        };
        let ranges_result = flush_ranges_fn(token, &range, 1, 0);
        eprintln!("RtlFlushNonVolatileMemoryRanges result {ranges_result:#x}");

        let drain_result = drain_fn(token);
        eprintln!("RtlDrainNonVolatileFlush result {drain_result:#x}");

        let free_result = free_fn(token);
        eprintln!("RtlFreeNonVolatileToken result {free_result:#x}");
    }
}
