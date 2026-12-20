//! `CompilerLibrary::load`: d3dcompiler_47.dll. (Five of the copies named the local `dll`; the
//! code is otherwise the same.)
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_fxc_advanced_api.rs, windows_fxc_api.rs, windows_fxc_container_api.rs,
//! windows_fxc_debug_info_api.rs, windows_fxc_file_api.rs, windows_fxc_linking_api.rs,
//! windows_fxc_reflection_api.rs, windows_fxc_reflection_cbuffer_api.rs. Each tests/*.rs is its own
//! crate, so this is written against the including test's own items, named through `crate::`.

use crate::{CompilerLibrary, LoadLibraryW};

impl CompilerLibrary {
    pub fn load() -> Option<Self> {
        let name: Vec<u16> = "d3dcompiler_47.dll".encode_utf16().chain(Some(0)).collect();
        // SAFETY: name is nul-terminated UTF-16 as required by LoadLibraryW.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }
}
