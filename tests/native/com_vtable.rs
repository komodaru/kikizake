//! `vtable_method`: a COM interface vtable slot read as its method type.
//!
//! One copy for the native smoke tests that need raw vtable entry points.
//! Each tests/*.rs is its own crate, so this module is compiled into the
//! crate that includes it.

#![allow(dead_code)]

use std::ffi::c_void;
use std::mem::transmute_copy;

pub unsafe fn vtable_method<T: Copy>(object: *mut c_void, slot: usize) -> T {
    // SAFETY: object is a live COM interface and slot is a documented method slot.
    let table = unsafe { *(object as *mut *const *const c_void) };
    // SAFETY: Caller selects the documented slot and matching function type.
    let address = unsafe { *table.add(slot) };
    // SAFETY: The selected vtable entry has the requested ABI and signature.
    unsafe { transmute_copy::<*const c_void, T>(&address) }
}

/// Read a COM entry while retaining the stricter checks used by the D3D10/DXGI tests.
pub unsafe fn checked_vtable<T: Copy>(object: *mut c_void, slot: usize) -> T {
    assert!(!object.is_null());
    assert_eq!(std::mem::size_of::<T>(), std::mem::size_of::<*const c_void>());
    unsafe { vtable_method(object, slot) }
}

/// QueryInterface uses slot 0 and returns its owned reference (or the actual null result).
/// The caller supplies a live object and the ABI-compatible GUID type used by its fixture.
pub unsafe fn query_interface<G>(object: *mut c_void, iid: &G) -> (i32, *mut c_void) {
    let query: unsafe extern "system" fn(*mut c_void, *const G, *mut *mut c_void) -> i32 =
        unsafe { checked_vtable(object, 0) };
    let mut result = std::ptr::null_mut();
    let hr = unsafe { query(object, iid, &raw mut result) };
    (hr, result)
}

/// The caller selects the documented type of a non-null GetProcAddress result.
pub unsafe fn optional_export<T: Copy>(address: *mut c_void) -> Option<T> {
    if address.is_null() {
        None
    } else {
        unsafe { Some(transmute_copy::<*mut c_void, T>(&address)) }
    }
}
