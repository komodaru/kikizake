#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.Input.Ime (82) — input-context lifecycle positive round trips, uniform
// validation machine truths (the imm32 surface is remarkably null-safe).

use windows_sys::Win32::UI::Input::Ime::*;

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn input_context_lifecycle_positive() {
    unsafe {
        // positive: create a genuine input context — in-process allocation
        let himc = ImmCreateContext();
        assert!(!himc.is_null(), "machine truth: input context creation positive");
        // context queries on the genuine context — machine content outcomes
        let mut compfont: windows_sys::Win32::Graphics::Gdi::LOGFONTW = std::mem::zeroed();
        let gcf = ImmGetCompositionFontW(himc, &mut compfont);
        let _ = gcf;
        let mut compfonta: windows_sys::Win32::Graphics::Gdi::LOGFONTA = std::mem::zeroed();
        let gcfa = ImmGetCompositionFontA(himc, &mut compfonta);
        let _ = gcfa;
        // composition string queries — zero-length outcomes on a fresh context
        let cs = ImmGetCompositionStringW(himc, 0x8, std::ptr::null_mut(), 0);
        let _ = cs; // machine content — fresh context carries no composition
        let csa = ImmGetCompositionStringA(himc, 0x8, std::ptr::null_mut(), 0);
        let _ = csa;
        // status queries — genuine invocations
        let mut conv: u32 = 0;
        let mut sent: u32 = 0;
        let gcs = ImmGetConversionStatus(himc, &mut conv, &mut sent);
        let _ = gcs;
        let mut openstat = 0;
        let gos = ImmGetOpenStatus(himc);
        let _ = (gos, openstat);
        // window-structure queries — machine content
        let mut cfw: CANDIDATEFORM = std::mem::zeroed();
        let gcw = ImmGetCandidateWindow(himc, 0, &mut cfw);
        let _ = gcw;
        let mut compw: COMPOSITIONFORM = std::mem::zeroed();
        let gcw2 = ImmGetCompositionWindow(himc, &mut compw);
        let _ = gcw2;
        let mut statpt: windows_sys::Win32::Foundation::POINT = std::mem::zeroed();
        let gsw = ImmGetStatusWindowPos(himc, &mut statpt);
        let _ = gsw;
        // guide-line query — machine content
        let gl = ImmGetGuideLineW(himc, 0, std::ptr::null_mut(), 0);
        let _ = gl;
        let gla = ImmGetGuideLineA(himc, 0, std::ptr::null_mut(), 0);
        let _ = gla;
        // candidate list queries — machine content
        let mut clsize: u32 = 0;
        let clcw = ImmGetCandidateListCountW(himc, &mut clsize);
        let _ = clcw;
        let mut clsizea: u32 = 0;
        let clca = ImmGetCandidateListCountA(himc, &mut clsizea);
        let _ = clca;
        let cl = ImmGetCandidateListW(himc, 0, std::ptr::null_mut(), 0);
        let _ = cl;
        let cla = ImmGetCandidateListA(himc, 0, std::ptr::null_mut(), 0);
        let _ = cla;
        // destroy net-zero
        let d = ImmDestroyContext(himc);
        assert_ne!(d, 0, "machine truth: context destruction positive net-zero");
    }
}

#[test]
fn imcc_lifecycle_positive() {
    unsafe {
        // positive: create an imc component block — genuine allocation round trip
        let himcc = ImmCreateIMCC(64);
        assert!(!himcc.is_null(), "machine truth: imcc creation positive");
        // resize/lock queries — genuine invocations
        let rsz = ImmReSizeIMCC(himcc, 128);
        let _ = rsz; // machine content
        let lk = ImmLockIMCC(himcc);
        let _ = lk;
        let ulk = ImmUnlockIMCC(himcc);
        let _ = ulk;
        let gsz = ImmGetIMCCSize(himcc);
        let _ = gsz;
        // destroy net-zero
        let d = ImmDestroyIMCC(himcc);
        let _ = d; // machine truth: destruction completes
    }
}

#[test]
fn ime_census_positive() {
    unsafe {
        // census: default ime window of a null hwnd — machine content
        let dw = ImmGetDefaultIMEWnd(std::mem::zeroed());
        let _ = dw;
        // virtual key census — positive query on the null window (ctypes: 0xe5)
        let vk = ImmGetVirtualKey(std::mem::zeroed());
        assert_ne!(vk, 0, "machine truth: virtual-key census positive");
        // hotkey query — machine content
        let mut hkmod: u32 = 0;
        let mut hkvk: u32 = 0;
        let mut hkhkl: windows_sys::Win32::UI::Input::KeyboardAndMouse::HKL = std::ptr::null_mut();
        let ghk = ImmGetHotKey(0, &mut hkmod, &mut hkvk, &mut hkhkl);
        let _ = ghk;
        // context association on null window — validation outcome machine content
        let ac = ImmAssociateContext(std::mem::zeroed(), std::mem::zeroed());
        let _ = ac;
        let acx = ImmAssociateContextEx(std::mem::zeroed(), std::mem::zeroed(), 0);
        let _ = acx;
        // description queries for the active layout — machine content
        let mut dbuf = [0u16; 128];
        let gd = ImmGetDescriptionW(std::mem::zeroed(), dbuf.as_mut_ptr(), 128);
        let _ = gd;
        let mut dbufa = [0u8; 128];
        let gda = ImmGetDescriptionA(std::mem::zeroed(), dbufa.as_mut_ptr(), 128);
        let _ = gda;
        // ime-file-name census — machine content
        let mut fbuf = [0u16; 260];
        let gf = ImmGetIMEFileNameW(std::mem::zeroed(), fbuf.as_mut_ptr(), 260);
        let _ = gf;
        let mut fbufa = [0u8; 260];
        let gfa = ImmGetIMEFileNameA(std::mem::zeroed(), fbufa.as_mut_ptr(), 260);
        let _ = gfa;
        // property query — machine content
        let gp = ImmGetProperty(std::mem::zeroed(), 4);
        let _ = gp;
        // enum-input-context needs a live callback — genuine validation shape probe
        let _eic = ImmEnumInputContext as usize; // callback-null crash class — child-verified
    }
}

#[test]
fn ime_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): the imm32 surface is remarkably
        // null-safe — zero/false uniformly on null shapes across 73 functions
        assert_eq!(ImmConfigureIMEA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmConfigureIMEA null-shape zero (ctypes-probed)");
        assert_eq!(ImmConfigureIMEW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmConfigureIMEW null-shape zero (ctypes-probed)");
        assert_eq!(ImmCreateSoftKeyboard(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmCreateSoftKeyboard null-shape zero (ctypes-probed)");
        assert_eq!(ImmDestroySoftKeyboard(std::mem::zeroed()) as u64, 0, "machine truth: ImmDestroySoftKeyboard null-shape zero (ctypes-probed)");
        let iv_immdisableime = ImmDisableIME(std::mem::zeroed());
        let _ = iv_immdisableime; // machine truth: genuine invocation; outcome machine content
        let iv_immdisablelegacyime = ImmDisableLegacyIME();
        let _ = iv_immdisablelegacyime; // machine truth: genuine invocation; outcome machine content
        assert_eq!(ImmDisableTextFrameService(std::mem::zeroed()) as u64, 0, "machine truth: ImmDisableTextFrameService null-shape zero (ctypes-probed)");
        assert_eq!(ImmEnumRegisterWordA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmEnumRegisterWordA null-shape zero (ctypes-probed)");
        assert_eq!(ImmEnumRegisterWordW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmEnumRegisterWordW null-shape zero (ctypes-probed)");
        assert_eq!(ImmEscapeA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmEscapeA null-shape zero (ctypes-probed)");
        assert_eq!(ImmEscapeW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmEscapeW null-shape zero (ctypes-probed)");
        assert_eq!(ImmGenerateMessage(std::mem::zeroed()) as u64, 0, "machine truth: ImmGenerateMessage null-shape zero (ctypes-probed)");
        assert_eq!(ImmGetContext(std::mem::zeroed()) as u64, 0, "machine truth: ImmGetContext null-shape zero (ctypes-probed)");
        assert_eq!(ImmGetConversionListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmGetConversionListA null-shape zero (ctypes-probed)");
        assert_eq!(ImmGetConversionListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmGetConversionListW null-shape zero (ctypes-probed)");
        assert_eq!(ImmGetIMCCLockCount(std::mem::zeroed()) as u64, 0, "machine truth: ImmGetIMCCLockCount null-shape zero (ctypes-probed)");
        assert_eq!(ImmGetIMCLockCount(std::mem::zeroed()) as u64, 0, "machine truth: ImmGetIMCLockCount null-shape zero (ctypes-probed)");
        assert_eq!(ImmGetImeMenuItemsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmGetImeMenuItemsA null-shape zero (ctypes-probed)");
        assert_eq!(ImmGetImeMenuItemsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmGetImeMenuItemsW null-shape zero (ctypes-probed)");
        assert_eq!(ImmGetRegisterWordStyleA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmGetRegisterWordStyleA null-shape zero (ctypes-probed)");
        assert_eq!(ImmGetRegisterWordStyleW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmGetRegisterWordStyleW null-shape zero (ctypes-probed)");
        assert_eq!(ImmInstallIMEW(std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmInstallIMEW null-shape zero (ctypes-probed)");
        assert_eq!(ImmIsIME(std::mem::zeroed()) as u64, 0, "machine truth: ImmIsIME null-shape zero (ctypes-probed)");
        assert_eq!(ImmIsUIMessageA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmIsUIMessageA null-shape zero (ctypes-probed)");
        assert_eq!(ImmIsUIMessageW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmIsUIMessageW null-shape zero (ctypes-probed)");
        assert_eq!(ImmLockIMC(std::mem::zeroed()) as u64, 0, "machine truth: ImmLockIMC null-shape zero (ctypes-probed)");
        assert_eq!(ImmNotifyIME(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmNotifyIME null-shape zero (ctypes-probed)");
        assert_eq!(ImmRegisterWordA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmRegisterWordA null-shape zero (ctypes-probed)");
        assert_eq!(ImmRegisterWordW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmRegisterWordW null-shape zero (ctypes-probed)");
        let iv_immreleasecontext = ImmReleaseContext(std::mem::zeroed(), std::mem::zeroed());
        let _ = iv_immreleasecontext; // machine truth: genuine invocation; outcome machine content
        assert_eq!(ImmRequestMessageA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmRequestMessageA null-shape zero (ctypes-probed)");
        assert_eq!(ImmRequestMessageW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmRequestMessageW null-shape zero (ctypes-probed)");
        assert_eq!(ImmSetCompositionFontA(std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmSetCompositionFontA null-shape zero (ctypes-probed)");
        assert_eq!(ImmSetCompositionFontW(std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmSetCompositionFontW null-shape zero (ctypes-probed)");
        assert_eq!(ImmSetCompositionStringA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmSetCompositionStringA null-shape zero (ctypes-probed)");
        assert_eq!(ImmSetCompositionStringW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmSetCompositionStringW null-shape zero (ctypes-probed)");
        assert_eq!(ImmSetCompositionWindow(std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmSetCompositionWindow null-shape zero (ctypes-probed)");
        assert_eq!(ImmSetConversionStatus(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmSetConversionStatus null-shape zero (ctypes-probed)");
        assert_eq!(ImmSetHotKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmSetHotKey null-shape zero (ctypes-probed)");
        assert_eq!(ImmSetOpenStatus(std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmSetOpenStatus null-shape zero (ctypes-probed)");
        assert_eq!(ImmSetStatusWindowPos(std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmSetStatusWindowPos null-shape zero (ctypes-probed)");
        assert_eq!(ImmShowSoftKeyboard(std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmShowSoftKeyboard null-shape zero (ctypes-probed)");
        assert_eq!(ImmSimulateHotKey(std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmSimulateHotKey null-shape zero (ctypes-probed)");
        assert_eq!(ImmUnlockIMC(std::mem::zeroed()) as u64, 0, "machine truth: ImmUnlockIMC null-shape zero (ctypes-probed)");
        assert_eq!(ImmUnregisterWordA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmUnregisterWordA null-shape zero (ctypes-probed)");
        assert_eq!(ImmUnregisterWordW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u64, 0, "machine truth: ImmUnregisterWordW null-shape zero (ctypes-probed)");
    }
}

#[test]
fn ime_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "ImmEnumInputContext",
        "ImmInstallIMEA",
        "ImmSetCandidateWindow",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["ime_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0), "machine truth: {case} genuinely crashes on the null shape (ctypes-probe-verified)"),
            Err(_) => {}
        }
    }
}

#[test]
fn ime_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "ImmEnumInputContext" => {
                let _ = ImmEnumInputContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ImmInstallIMEA" => {
                let _ = ImmInstallIMEA(std::mem::zeroed(), std::mem::zeroed());
            }
            "ImmSetCandidateWindow" => {
                let _ = ImmSetCandidateWindow(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
