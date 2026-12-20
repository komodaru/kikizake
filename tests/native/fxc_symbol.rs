//! `CompilerLibrary::symbol`: an export of the loaded library as its function-pointer type.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_fxc_advanced_api.rs, windows_fxc_api.rs, windows_fxc_container_api.rs,
//! windows_fxc_debug_info_api.rs, windows_fxc_disassemble10effect_api.rs, windows_fxc_file_api.rs,
//! windows_fxc_linking_api.rs, windows_fxc_reflection_api.rs,
//! windows_fxc_reflection_cbuffer_api.rs. Each tests/*.rs is its own crate, so this is written
//! against the including test's own items, named through `crate::`.

use std::ffi::CString;

use crate::{CompilerLibrary, GetProcAddress};

impl CompilerLibrary {
    pub fn symbol<T: Copy>(&self, name: &str) -> Option<T> {
        let name = CString::new(name).ok()?;
        // SAFETY: the module is live, and the requested symbol name is a nul-terminated string.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&address));
            // SAFETY: callers choose T to match the named Windows export's function signature.
            Some(unsafe { std::mem::transmute_copy(&address) })
        }
    }
}
