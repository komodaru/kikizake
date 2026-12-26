//! `BlobGuard::bytes`: the buffer of the test's ID3DBlob.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_fxc_advanced_api.rs, windows_fxc_container_api.rs, windows_fxc_debug_info_api.rs,
//! windows_fxc_reflection_api.rs, windows_fxc_reflection_cbuffer_api.rs. Each tests/*.rs is its own
//! crate, so this is written against the including test's own items, named through `crate::`.

use crate::BlobGuard;

impl BlobGuard {
    pub fn bytes(&self) -> &[u8] {
        assert!(!self.0.is_null(), "FXC returned a null blob");
        // SAFETY: this guard owns a live ID3DBlob; its buffer remains valid for this borrow.
        unsafe {
            let vtable = &*(*self.0).vtable;
            let len = (vtable.get_buffer_size)(self.0);
            if len == 0 {
                return &[];
            }
            let data = (vtable.get_buffer_pointer)(self.0).cast::<u8>();
            assert!(!data.is_null(), "blob has a null buffer with nonzero size");
            std::slice::from_raw_parts(data, len)
        }
    }
}
