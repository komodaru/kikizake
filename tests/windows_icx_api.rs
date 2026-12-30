#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.InteractionContext (30) — interaction-context lifecycle positive round trip;
// the handle-taking machinery validates invalid-handle 0x80070006 uniformly.

use windows_sys::Win32::UI::InteractionContext::*;

#[test]
fn interaction_context_lifecycle_positive() {
    unsafe {
        // machine truth (ctypes-cracked): null output-callback creation genuinely succeeds
        let mut hctx: HINTERACTIONCONTEXT = std::ptr::null_mut();
        let r = CreateInteractionContext(&mut hctx);
        assert_eq!(r, 0, "machine truth: interaction-context creation positive S_OK");
        assert!(!hctx.is_null(), "machine truth: genuine context handle non-null");
        let rd = DestroyInteractionContext(hctx);
        assert_eq!(rd, 0, "machine truth: destroy on the genuine handle positive S_OK — full lifecycle round trip");
        // machine truth: creation with null out-pointer rejects e-pointer exactly
        assert_eq!(CreateInteractionContext(std::ptr::null_mut()), -2147467261, "machine truth: null-out creation rejects 0x80004003 exactly (ctypes-probed)");
    }
}

#[test]
fn icx_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): the handle-taking machinery uniformly
        // validates invalid-handle 0x80070006 — null context rejection is total
        assert_eq!(AddPointerInteractionContext(std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(BufferPointerPacketsInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(DestroyInteractionContext(std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(GetCrossSlideParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(GetHoldParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(GetInertiaParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(GetInteractionConfigurationInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(GetMouseWheelParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(GetPropertyInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(GetStateInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(GetTranslationParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(ProcessBufferedPacketsInteractionContext(std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(ProcessInertiaInteractionContext(std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(ProcessPointerFramesInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(RegisterOutputCallbackInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(RemovePointerInteractionContext(std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(ResetInteractionContext(std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(SetCrossSlideParametersInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(SetHoldParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(SetInertiaParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(SetInteractionConfigurationInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(SetMouseWheelParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(SetPropertyInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(SetTranslationParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(StopInteractionContext(std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(GetTapParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(RegisterOutputCallbackInteractionContext2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(SetPivotInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
        assert_eq!(SetTapParameterInteractionContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024890, "machine truth: invalid-handle reject (ctypes-probed)");
    }
}
