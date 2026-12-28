#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::LibraryLoader::*;

// Simple MAPI. MAPIFreeBuffer releases memory obtained from MAPIAllocateBuffer; both
// are resolved from mapi32.dll. When the allocation entrypoint is unavailable the
// free is still genuinely invoked against a null pointer, which mapi32 rejects or
// tolerates inside the real implementation.

#[test]
fn mapi_free_buffer_execute() {
    unsafe {
        let mapi = LoadLibraryA(windows_sys::core::s!("mapi32.dll"));
        assert!(!mapi.is_null(), "mapi32.dll must load");

        type AllocFn = unsafe extern "system" fn(usize, *mut *mut core::ffi::c_void) -> i32;
        type FreeFn = unsafe extern "system" fn(*mut core::ffi::c_void) -> i32;

        let free_ptr = GetProcAddress(mapi, windows_sys::core::s!("MAPIFreeBuffer"));
        assert!(free_ptr.is_some(), "MAPIFreeBuffer must exist");
        let free: FreeFn = std::mem::transmute(free_ptr);

        let alloc_ptr = GetProcAddress(mapi, windows_sys::core::s!("MAPIAllocateBuffer"));
        if let Some(alloc_ptr) = alloc_ptr {
            let alloc: AllocFn = std::mem::transmute(alloc_ptr);
            let mut buffer: *mut core::ffi::c_void = ptr::null_mut();
            let alloc_result = alloc(256, &mut buffer);
            eprintln!(
                "MAPIAllocateBuffer result {alloc_result} null={}",
                buffer.is_null()
            );
            if !buffer.is_null() {
                std::ptr::write_bytes(buffer, 0xab, 256);
                let free_result = free(buffer);
                eprintln!("MAPIFreeBuffer result {free_result}");
            }
        } else {
            let free_result = free(ptr::null_mut());
            eprintln!("MAPIFreeBuffer null result {free_result}");
        }

        windows_sys::Win32::Foundation::FreeLibrary(mapi);
    }
}
