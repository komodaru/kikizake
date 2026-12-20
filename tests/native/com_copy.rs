//! `Drop` for the test's `ComPtr`: IUnknown::Release (vtable slot 2), read with `transmute_copy`.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_d3d11_shader_create_api.rs, windows_dxgi_device_api.rs. Each tests/*.rs is its own
//! crate, so this is written against the including test's own items, named through `crate::`.

use std::ffi::c_void;
use std::mem::transmute_copy;

use crate::ComPtr;

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the stored pointer is an owned COM interface reference.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute_copy(&*vtable.add(2));
                release(self.0);
            }
        }
    }
}
