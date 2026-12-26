//! `Module::load`: a DLL by its nul-terminated ANSI name, saying so when the test skips.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_d3d12_heap_api.rs, windows_d3d12_query_api.rs. Each tests/*.rs is its own crate, so this
//! is written against the including test's own items, named through `crate::`.

use crate::{LoadLibraryA, Module};

impl Module {
    pub fn load(name: &'static [u8], description: &str) -> Option<Self> {
        // SAFETY: `name` is a nul-terminated DLL name.
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        if module.is_null() {
            eprintln!("skipped: {description} is unavailable");
            None
        } else {
            Some(Self(module))
        }
    }
}
