//! `create_com_instance`: DxcCreateInstance's interface, its HRESULT and pointer checked.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_dxc_container_api.rs, windows_dxc_pdb_api.rs. Each tests/*.rs is its own crate, so this
//! is written against the including test's own items, named through `crate::`.

use std::ffi::c_void;
use std::ptr;

use crate::{ComPtr, Guid, assert_hresult};

pub unsafe fn create_com_instance(
    create: unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32,
    class_id: &Guid,
    interface_id: &Guid,
) -> ComPtr {
    let mut raw = ptr::null_mut();
    let status = unsafe { create(class_id, interface_id, &mut raw) };
    let interface = ComPtr(raw);
    assert_hresult(status, "DxcCreateInstance");
    assert!(
        !raw.is_null(),
        "DxcCreateInstance returned a null interface"
    );
    interface
}
