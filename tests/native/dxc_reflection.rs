//! `create_com_instance`: a DxcCreateInstance-style factory's interface, its HRESULT and the
//! instance checked under the caller's operation name.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_dxc_container_reflection_api.rs, windows_dxc_reflection_api.rs,
//! windows_dxc_reflection_cbuffer_api.rs. Each tests/*.rs is its own crate, so this is written
//! against the including test's own items, named through `crate::`.

use std::ffi::c_void;
use std::ptr;

use crate::{ComPtr, Guid, assert_hresult};

pub unsafe fn create_com_instance(
    create: unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32,
    class_id: &Guid,
    interface_id: &Guid,
    operation: &str,
) -> ComPtr {
    let mut raw = ptr::null_mut();
    let status = unsafe { create(class_id, interface_id, &mut raw) };
    let instance = ComPtr(raw);
    assert_hresult(status, operation);
    assert!(
        !instance.0.is_null(),
        "{operation} returned a null interface"
    );
    instance
}
