//! `Module::load`: a DLL by its nul-terminated UTF-16 name, saying so when the test skips.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_dxgi_device_api.rs, windows_winrt_d3d11_interop_api.rs. Each tests/*.rs is its own
//! crate, so this is written against the including test's own items, named through `crate::`.

use crate::{LoadLibraryW, Module};

impl Module {
    pub fn load(name: &'static [u16], description: &str) -> Option<Self> {
        // SAFETY: `name` is a nul-terminated UTF-16 DLL name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            eprintln!("skipped: {description} could not be loaded");
            None
        } else {
            Some(Self(module))
        }
    }
}
