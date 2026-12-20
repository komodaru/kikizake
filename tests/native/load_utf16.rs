//! `Module::load`: a DLL by its name (made a nul-terminated UTF-16 string here).
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_d3d11_shader_create_api.rs, windows_fxc_disassemble10effect_api.rs. Each tests/*.rs is
//! its own crate, so this is written against the including test's own items, named through
//! `crate::`.

use crate::{LoadLibraryW, Module};

impl Module {
    pub fn load(name: &str) -> Option<Self> {
        let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        // SAFETY: `name` is a nul-terminated UTF-16 DLL name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }
}
