//! `Drop` for the D3D9 tests' `ComPtr`: IUnknown::Release (vtable slot 2), its address read first.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_d3d9_adapter_api.rs, windows_d3d9_device_api.rs. Each tests/*.rs is its own crate, so
//! this is written against the including test's own items, named through `crate::`.

use std::ffi::c_void;
use std::mem::transmute_copy;

use crate::ComPtr;

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: This is a successful COM reference; IUnknown::Release is slot 2.
            unsafe {
                let table = *(self.0 as *mut *const *const c_void);
                let address = *table.add(2);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute_copy(&address);
                release(self.0);
            }
        }
    }
}
