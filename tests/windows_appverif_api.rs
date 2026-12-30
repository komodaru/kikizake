#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.ApplicationVerifier straggler (1).

use windows_sys::Win32::System::ApplicationVerifier::*;

#[test]
fn appverif_validation_surface_exact() {
    unsafe {
        assert_eq!(VerifierEnumerateResource(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: VerifierEnumerateResource null-shape outcome 0x57 exact (ctypes-probed)");
    }
}

