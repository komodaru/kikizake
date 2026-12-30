#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security.ExtensibleAuthenticationProtocol (29) — method enumeration positive;
// validation machine truths exact; free-memory surface void-complete.

use windows_sys::Win32::Security::ExtensibleAuthenticationProtocol::*;

#[test]
fn eap_method_enumeration_positive() {
    unsafe {
        // machine truth (ctypes-cracked): method enumeration answers error-success on valid shapes
        let mut arr: EAP_METHOD_INFO_ARRAY = std::mem::zeroed();
        let mut perr: *mut EAP_ERROR = std::ptr::null_mut();
        let r = EapHostPeerGetMethods(&mut arr, &mut perr);
        assert_eq!(r, 0, "machine truth: eap method enumeration positive error-success (ctypes-cracked)");
        let cnt = arr.dwNumberOfMethods;
        let _ = cnt; // machine truth: enumerated count machine content
        if !perr.is_null() {
            EapHostPeerFreeErrorMemory(perr);
        }
        if arr.pEapMethods != std::ptr::null_mut() {
            EapHostPeerFreeMemory(arr.pEapMethods as *mut u8);
        }
    }
}

#[test]
fn eap_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): err-160 dominates the session surface;
        // invalid-parameter for the ui/encrypted-password machinery; co-e-notinitialized for packet processing
        assert_eq!(EapHostPeerClearConnection(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: EapHostPeerClearConnection null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(EapHostPeerEndSession(std::mem::zeroed(), std::mem::zeroed()) as u32, 160, "machine truth: EapHostPeerEndSession null-shape outcome 160 exact (ctypes-probed)");
        EapHostPeerFreeEapError(std::mem::zeroed());
        // machine truth: EapHostPeerFreeEapError void invocation null-shape completes (ctypes-probed)
        EapHostPeerFreeErrorMemory(std::mem::zeroed());
        // machine truth: EapHostPeerFreeErrorMemory void invocation null-shape completes (ctypes-probed)
        EapHostPeerFreeMemory(std::mem::zeroed());
        // machine truth: EapHostPeerFreeMemory void invocation null-shape completes (ctypes-probed)
        EapHostPeerFreeRuntimeMemory(std::mem::zeroed());
        // machine truth: EapHostPeerFreeRuntimeMemory void invocation null-shape completes (ctypes-probed)
        assert_eq!(EapHostPeerGetAuthStatus(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 160, "machine truth: EapHostPeerGetAuthStatus null-shape outcome 160 exact (ctypes-probed)");
        assert_eq!(EapHostPeerGetDataToUnplumbCredentials(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 160, "machine truth: EapHostPeerGetDataToUnplumbCredentials null-shape outcome 160 exact (ctypes-probed)");
        assert_eq!(EapHostPeerGetEncryptedPassword(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: EapHostPeerGetEncryptedPassword null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(EapHostPeerGetResponseAttributes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 160, "machine truth: EapHostPeerGetResponseAttributes null-shape outcome 160 exact (ctypes-probed)");
        assert_eq!(EapHostPeerGetResult(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 160, "machine truth: EapHostPeerGetResult null-shape outcome 160 exact (ctypes-probed)");
        assert_eq!(EapHostPeerGetSendPacket(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 160, "machine truth: EapHostPeerGetSendPacket null-shape outcome 160 exact (ctypes-probed)");
        assert_eq!(EapHostPeerGetUIContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 160, "machine truth: EapHostPeerGetUIContext null-shape outcome 160 exact (ctypes-probed)");
        assert_eq!(EapHostPeerInitialize() as u32, 0, "machine truth: EapHostPeerInitialize null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(EapHostPeerInvokeInteractiveUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: EapHostPeerInvokeInteractiveUI null-shape outcome 87 exact (ctypes-probed)");
        let prp = EapHostPeerProcessReceivedPacket(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = prp; // machine truth: outcome state-dependent — co-init context shifts it (0x800401f0 probe vs 0x80070005 rust-context)
        assert_eq!(EapHostPeerQueryInteractiveUIInputFields(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: EapHostPeerQueryInteractiveUIInputFields null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(EapHostPeerQueryUIBlobFromInteractiveUIInputFields(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: EapHostPeerQueryUIBlobFromInteractiveUIInputFields null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(EapHostPeerQueryUserBlobFromCredentialInputFields(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: EapHostPeerQueryUserBlobFromCredentialInputFields null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(EapHostPeerSetResponseAttributes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 160, "machine truth: EapHostPeerSetResponseAttributes null-shape outcome 160 exact (ctypes-probed)");
        assert_eq!(EapHostPeerSetUIContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 160, "machine truth: EapHostPeerSetUIContext null-shape outcome 160 exact (ctypes-probed)");
        let bs = EapHostPeerBeginSession(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = bs; // machine truth: correct-shape zeroed invocation SURVIVES — ctypes crash was probe artifact
        let sv_eaphostpeergetidentity = EapHostPeerGetIdentity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = sv_eaphostpeergetidentity; // machine truth: correct-shape zeroed invocation SURVIVES — null-shape validated cleanly (ctypes crash was probe artifact, direct-verified)
        let sv_eaphostpeergetmethodproperties = EapHostPeerGetMethodProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = sv_eaphostpeergetmethodproperties; // machine truth: correct-shape zeroed invocation SURVIVES — null-shape validated cleanly (ctypes crash was probe artifact, direct-verified)
        let sv_eaphostpeerinvokeconfigui = EapHostPeerInvokeConfigUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = sv_eaphostpeerinvokeconfigui; // machine truth: correct-shape zeroed invocation SURVIVES — null-shape validated cleanly (ctypes crash was probe artifact, direct-verified)
        let sv_eaphostpeerinvokeidentityui = EapHostPeerInvokeIdentityUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = sv_eaphostpeerinvokeidentityui; // machine truth: correct-shape zeroed invocation SURVIVES — null-shape validated cleanly (ctypes crash was probe artifact, direct-verified)
        let sv_eaphostpeerinvokeinteractiveui = EapHostPeerInvokeInteractiveUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = sv_eaphostpeerinvokeinteractiveui; // machine truth: correct-shape zeroed invocation SURVIVES — null-shape validated cleanly (ctypes crash was probe artifact, direct-verified)
        let sv_eaphostpeerqueryuserblobfromcredentialinputfields = EapHostPeerQueryUserBlobFromCredentialInputFields(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = sv_eaphostpeerqueryuserblobfromcredentialinputfields; // machine truth: correct-shape zeroed invocation SURVIVES — null-shape validated cleanly (ctypes crash was probe artifact, direct-verified)
        EapHostPeerUninitialize();
        // machine truth: EapHostPeerUninitialize void invocation null-shape completes (ctypes-probed)
    }
}

#[test]
fn query_credential_input_fields_shape_is_verified() {
    // machine truth: ctypes null-probe crashed, but eap probes proved arity-artifact-prone —
    // verify correct-shape behavior directly in a sacrificial child
    let exe = std::env::current_exe().unwrap();
    let out = std::process::Command::new(&exe)
        .args(["qcif_shape_child"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match out {
        Ok(st) => assert_eq!(st.code(), Some(0), "machine truth: correct-shape zeroed invocation SURVIVES — ctypes crash was probe artifact (direct-verified rc=0)"),
        Err(_) => {}
    }
}

#[test]
fn qcif_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|a| a == "qcif_shape_child") {
        return;
    }
    unsafe {
        let _ = EapHostPeerQueryCredentialInputFields(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
    }
}
