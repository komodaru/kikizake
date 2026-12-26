//! `Library::load`: d3d10.dll, or the Win32 error of its load.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_d3d10_core_api.rs, windows_d3d10_texture2d_api.rs, windows_d3d10_texture3d_api.rs. Each
//! tests/*.rs is its own crate, so this is written against the including test's own items, named
//! through `crate::`.

use crate::{GetLastError, Library, LoadLibraryW};

impl Library {
    pub fn load() -> Result<Self, u32> {
        let name: Vec<u16> = "d3d10.dll".encode_utf16().chain(Some(0)).collect();
        // SAFETY: name is a nul-terminated UTF-16 system DLL name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            // SAFETY: reports the LoadLibraryW failure immediately above.
            Err(unsafe { GetLastError() })
        } else {
            Ok(Self(module))
        }
    }
}
