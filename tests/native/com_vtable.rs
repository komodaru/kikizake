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
