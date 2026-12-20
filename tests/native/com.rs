//! `Drop` for the test's `ComPtr`: IUnknown::Release (vtable slot 2), read with `transmute`.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_d3d11_command_list_api.rs, windows_d3d11_core_api.rs,
//! windows_d3d11_depth_stencil_api.rs, windows_d3d11_device_info_api.rs,
//! windows_d3d11_mip_generation_api.rs, windows_d3d11_query_api.rs, windows_d3d11_resolve_api.rs,
//! windows_d3d11_sampler_state_api.rs, windows_d3d11_shader_state_api.rs,
//! windows_d3d11_state_api.rs, windows_d3d11_texture1d_api.rs, windows_d3d11_texture3d_api.rs,
//! windows_d3d11_transfer_api.rs, windows_d3d11_uav_clear_api.rs, windows_d3d11_views_api.rs,
//! windows_d3d11on12.rs, windows_d3d12_command_list_api.rs, windows_d3d12_copy_api.rs,
//! windows_d3d12_descriptor_api.rs, windows_d3d12_heap_api.rs, windows_d3d12_query_api.rs,
//! windows_d3d12_resource_api.rs, windows_d3d12_uav_clear_api.rs, windows_dxgi_adapter_api.rs,
//! windows_dxgi_output_api.rs, windows_winrt_d3d11_interop_api.rs. Each tests/*.rs is its own
//! crate, so this is written against the including test's own items, named through `crate::`.

use std::ffi::c_void;
use std::mem::transmute;

use crate::ComPtr;

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this is an owned COM interface; IUnknown::Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}
