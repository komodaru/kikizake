//! `Library::create_device`: d3d10.dll's D3D10CreateDevice export, or the Win32 error of its lookup.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_d3d10_texture2d_api.rs, windows_d3d10_texture3d_api.rs. Each tests/*.rs is its own
//! crate, so this is written against the including test's own items, named through `crate::`.

use std::mem::{size_of, size_of_val, transmute_copy};

use crate::{D3D10CreateDevice, GetLastError, GetProcAddress, Library};

impl Library {
    pub fn create_device(&self) -> Result<D3D10CreateDevice, u32> {
        // SAFETY: module is live; the export name is NUL-terminated ASCII.
        let address = unsafe { GetProcAddress(self.0, c"D3D10CreateDevice".as_ptr()) };
        if address.is_null() {
            // SAFETY: reports the GetProcAddress failure immediately above.
            Err(unsafe { GetLastError() })
        } else {
            assert_eq!(size_of::<D3D10CreateDevice>(), size_of_val(&address));
            // SAFETY: this export has the documented D3D10CreateDevice signature.
            Ok(unsafe { transmute_copy(&address) })
        }
    }
}
