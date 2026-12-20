//! The D3D9 tests' `symbol` (an export as its function type) and `vtable_method` (a vtable slot as its
//! method type).
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_d3d9_adapter_api.rs, windows_d3d9_device_api.rs, windows_d3d9on12.rs. Each tests/*.rs is
//! its own crate, so this is written against the including test's own items, named through
//! `crate::`.

#![allow(dead_code)] // (windows_d3d9_device_api.rs calls only vtable_method)

use std::ffi::c_void;
use std::mem::transmute_copy;

use crate::GetProcAddress;

pub unsafe fn symbol<T: Copy>(module: *mut c_void, name: &'static [u8]) -> Option<T> {
    // SAFETY: Caller supplies a live module and a NUL-terminated symbol name.
    let address = unsafe { GetProcAddress(module, name.as_ptr()) };
    if address.is_null() {
        None
    } else {
        // SAFETY: T is selected to match the documented export signature.
        Some(unsafe { transmute_copy::<*mut c_void, T>(&address) })
    }
}

pub unsafe fn vtable_method<T: Copy>(object: *mut c_void, slot: usize) -> T {
    // SAFETY: object is a live COM interface and slot is a documented method slot.
    let table = unsafe { *(object as *mut *const *const c_void) };
    // SAFETY: Caller selects the documented slot and matching function type.
    let address = unsafe { *table.add(slot) };
    // SAFETY: The selected vtable entry has the requested ABI and signature.
    unsafe { transmute_copy::<*const c_void, T>(&address) }
}
