//! `Drop` for the test's `ComPtr`: IUnknown::Release (vtable slot 2), the vtable read as
//! `*mut *mut c_void`, with `transmute_copy`.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_dxc_version3_api.rs, windows_fxc_include_api.rs. Each tests/*.rs is its own crate, so
//! this is written against the including test's own items, named through `crate::`.

use std::ffi::c_void;
use std::mem::transmute_copy;

use crate::ComPtr;

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let vtable = *(self.0 as *mut *mut *mut c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute_copy(&*vtable.add(2));
                release(self.0);
            }
        }
    }
}
