//! `assert_blob_contents` (an IDxcBlob's bytes) and `assert_encoding` (an IDxcBlobEncoding's code page).
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_dxc_library_api.rs, windows_dxc_library_more_api.rs, windows_dxc_utils_api.rs,
//! windows_dxc_utils_extended_api.rs. Each tests/*.rs is its own crate, so this is written against
//! the including test's own items, named through `crate::`.

use std::ffi::c_void;

use crate::{assert_hresult, method};

pub unsafe fn assert_blob_contents(blob: *mut c_void, expected: &[u8]) {
    // IDxcBlob::GetBufferPointer/GetBufferSize are vtable slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_pointer: GetBufferPointer = unsafe { method(blob, 3) };
    let get_size: GetBufferSize = unsafe { method(blob, 4) };
    let pointer = unsafe { get_pointer(blob) };
    let size = unsafe { get_size(blob) };
    assert_eq!(size, expected.len(), "blob buffer size differs");
    assert!(!pointer.is_null(), "blob has a null buffer pointer");
    let actual = unsafe { std::slice::from_raw_parts(pointer.cast::<u8>(), size) };
    assert_eq!(actual, expected, "blob buffer bytes differ");
}

pub unsafe fn assert_encoding(blob: *mut c_void, expected_code_page: u32) {
    // IDxcBlobEncoding::GetEncoding follows IDxcBlob's two methods (slot 5).
    type GetEncoding = unsafe extern "system" fn(*mut c_void, *mut i32, *mut u32) -> i32;
    let get_encoding: GetEncoding = unsafe { method(blob, 5) };
    let mut known = 0;
    let mut code_page = 0;
    let status = unsafe { get_encoding(blob, &mut known, &mut code_page) };
    assert_hresult(status, "IDxcBlobEncoding::GetEncoding");
    assert_ne!(known, 0, "blob encoding was not reported as known");
    assert_eq!(code_page, expected_code_page);
}
