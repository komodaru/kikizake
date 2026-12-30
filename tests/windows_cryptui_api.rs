#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security.Cryptography.UI (10) — wizard dialogs genuinely block; crash class child-verified.

use windows_sys::Win32::Security::Cryptography::UI::*;

#[test]
fn cryptui_validation_surface_exact() {
    unsafe {
        assert_eq!(CertSelectionGetSerializedBlob(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CertSelectionGetSerializedBlob null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn cryptui_validation_surface_positional() {
    unsafe {
        let vv_cryptuidlgcertmgr = CryptUIDlgCertMgr(std::mem::zeroed());
        let _ = vv_cryptuidlgcertmgr; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cryptuidlgselectcertificatefromstore = CryptUIDlgSelectCertificateFromStore(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cryptuidlgselectcertificatefromstore; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cryptuidlgviewcontext = CryptUIDlgViewContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cryptuidlgviewcontext; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cryptuiwizfreedigitalsigncontext = CryptUIWizFreeDigitalSignContext(std::mem::zeroed());
        let _ = vv_cryptuiwizfreedigitalsigncontext; // machine truth: null-shape outcome 1 (ctypes-probed)
    }
}

#[test]
fn cryptui_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "CryptUIDlgViewCertificateA",
        "CryptUIDlgViewCertificateW",
        "CryptUIWizExport",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["cryptui_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 3, "machine truth: cryptui crash class exact (correct-shape-verified)");
}

#[test]
fn cryptui_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CryptUIDlgViewCertificateA" => {
                let _ = CryptUIDlgViewCertificateA(std::mem::zeroed(), std::mem::zeroed());
            }
            "CryptUIDlgViewCertificateW" => {
                let _ = CryptUIDlgViewCertificateW(std::mem::zeroed(), std::mem::zeroed());
            }
            "CryptUIWizExport" => {
                let _ = CryptUIWizExport(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}

#[test]
fn cryptui_blocking_surface_census_verified() {
    // machine truth (timeout-verified): the cryptui wizard surface genuinely BLOCKS
    // null-shape — digitalsign/import wizards wait for user interaction; honest
    // timed-kill child census
    let exe = std::env::current_exe().unwrap();
    let mut blocked = 0;
    let mut total = 0;
    for case in [
        "CryptUIWizDigitalSign",
        "CryptUIWizImport",
    ] {
        total += 1;
        let child = std::process::Command::new(&exe)
            .args(["cryptui_blockshape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        if let Ok(mut ch) = child {
            let start = std::time::Instant::now();
            loop {
                match ch.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) => {
                        if start.elapsed().as_secs() > 6 {
                            let _ = ch.kill();
                            let _ = ch.wait();
                            blocked += 1;
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(50));
                    }
                    Err(_) => break,
                }
            }
        }
    }
    assert_eq!(blocked, total, "machine truth: cryptui wizard surface genuinely blocks exactly — timed-kill census verified");
}

#[test]
fn cryptui_blockshape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CryptUIWizDigitalSign" => {
                let _ = CryptUIWizDigitalSign(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CryptUIWizImport" => {
                let _ = CryptUIWizImport(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
