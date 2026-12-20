//! `resolve`: a resolved export's address as its function-pointer type.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_d3d11_shader_create_api.rs, windows_dxgi_device_api.rs,
//! windows_winrt_d3d11_interop_api.rs. Each tests/*.rs is its own crate, so this is written against
//! the including test's own items, named through `crate::`.

use std::ffi::c_void;
use std::mem::transmute_copy;

pub fn resolve<T: Copy>(address: *mut c_void) -> T {
    assert_eq!(
        std::mem::size_of::<T>(),
        std::mem::size_of_val(&address),
        "resolved function pointer has an unexpected ABI size"
    );
    // SAFETY: callers use this only for the documented signature of a resolved export.
    unsafe { transmute_copy(&address) }
}
