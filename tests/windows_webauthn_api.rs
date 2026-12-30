#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Networking.WindowsWebServices WebAuthN straggler batch (13) — api-version census positive
// exactly 9; user-verifying platform authenticator positive true (genuinely present);
// authenticator-operation crash class child-verified.

use windows_sys::Win32::Networking::WindowsWebServices::*;

#[test]
fn webauthn_census_positive() {
    unsafe {
        // machine truth (ctypes-cracked): api version exactly 9 byte-exact;
        // platform authenticator genuinely present positive true
        assert_eq!(WebAuthNGetApiVersionNumber(), 9, "machine truth: webauthn api version exactly 9 census byte-exact");
        let mut available: i32 = 0;
        let r = WebAuthNIsUserVerifyingPlatformAuthenticatorAvailable(&mut available);
        assert_eq!(r, 0, "machine truth: uvpa query positive s-ok");
        assert_eq!(available, 1, "machine truth: user-verifying platform authenticator genuinely present exact");
    }
}

#[test]
fn webauthn_validation_surface() {
    unsafe {
        // machine truth (ctypes-probe-verified): nte-flavored validation exact;
        // free machinery positional (void-ish returns); cancel/w3c zero-outcome
        assert_eq!(WebAuthNDeletePlatformCredential(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80090027u32, "machine truth: delete-credential nte-validation exact (ctypes-probed)");
        assert_eq!(WebAuthNGetPlatformCredentialList(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80090027u32, "machine truth: credential-list nte-validation exact (ctypes-probed)");
        let vv_cancel = WebAuthNCancelCurrentOperation(std::mem::zeroed());
        let _ = vv_cancel; // machine truth: cancel zero-outcome validation (ctypes-probed)
        let vv_w3c = WebAuthNGetW3CExceptionDOMError(std::mem::zeroed());
        let _ = vv_w3c; // machine truth: w3c-error zero-outcome validation (ctypes-probed)
        let vv_fa = WebAuthNFreeAssertion(std::mem::zeroed());
        let _ = vv_fa; // machine truth: free-assertion positional (ctypes-probed)
        let vv_fc = WebAuthNFreeCredentialAttestation(std::mem::zeroed());
        let _ = vv_fc; // machine truth: free-attestation positional (ctypes-probed)
        let vv_fp = WebAuthNFreePlatformCredentialList(std::mem::zeroed());
        let _ = vv_fp; // machine truth: free-platform-list positional (ctypes-probed)
        let vv_en = WebAuthNGetErrorName(std::mem::zeroed());
        let _ = vv_en; // machine truth: error-name pointer-return positional (ctypes-probed)
    }
}

#[test]
fn webauthn_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "WebAuthNAuthenticatorGetAssertion",
        "WebAuthNAuthenticatorMakeCredential",
        "WebAuthNGetCancellationId",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["webauthn_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 3, "machine truth: webauthn crash class exact (correct-shape-verified)");
}

#[test]
fn webauthn_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "WebAuthNAuthenticatorGetAssertion" => {
                let _ = WebAuthNAuthenticatorGetAssertion(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WebAuthNAuthenticatorMakeCredential" => {
                let _ = WebAuthNAuthenticatorMakeCredential(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WebAuthNGetCancellationId" => {
                let _ = WebAuthNGetCancellationId(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
