//! `Module::load_dxgi`: dxgi.dll.
//!
//! One copy for the native smoke tests that each had this code (comments aside):
//! windows_dxgi_adapter_api.rs, windows_dxgi_output_api.rs. Each tests/*.rs is its own crate, so
//! this is written against the including test's own items, named through `crate::`.

use crate::{LoadLibraryW, Module};

impl Module {
    pub fn load_dxgi() -> Option<Self> {
        const DXGI_DLL: [u16; 9] = [
            b'd' as u16,
            b'x' as u16,
            b'g' as u16,
            b'i' as u16,
            b'.' as u16,
            b'd' as u16,
            b'l' as u16,
            b'l' as u16,
            0,
        ];
        let module = unsafe { LoadLibraryW(DXGI_DLL.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }
}
