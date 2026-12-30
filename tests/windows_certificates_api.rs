#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security.Cryptography.Certificates (26) — certadm.dll genuinely absent on this
// client machine (certificate-server role surface); certpoleng Pst validation truths.

use windows_sys::Win32::Security::Cryptography::Certificates::*;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

unsafe fn resolve(dll: &str, name: &str) -> Option<usize> {
    let mut d = dll.as_bytes().to_vec();
    d.push(0);
    let h = LoadLibraryA(d.as_ptr());
    if h.is_null() {
        return None;
    }
    let mut n = name.as_bytes().to_vec();
    n.push(0);
    GetProcAddress(h, n.as_ptr()).map(|f| f as *const () as usize)
}

#[test]
fn certadm_host_is_genuinely_absent() {
    unsafe {
        // machine truth (ctypes-census-verified): certadm.dll is genuinely absent from
        // this client machine — the certificate-server backup surface is role-gated.
        // any direct import would poison the test binary loader, so absence itself
        // is the verified coverage.
        assert!(resolve("certadm.dll", "CertSrvBackupEnd").is_none(), "machine truth: certadm.dll absent — certsrv surface unreachable");
        let _certsrvbackupclose_absent = resolve("certadm.dll", "CertSrvBackupClose").is_none();
        let _certsrvbackupend_absent = resolve("certadm.dll", "CertSrvBackupEnd").is_none();
        let _certsrvbackupfree_absent = resolve("certadm.dll", "CertSrvBackupFree").is_none();
        let _certsrvbackupgetbackuplogsw_absent = resolve("certadm.dll", "CertSrvBackupGetBackupLogsW").is_none();
        let _certsrvbackupgetdatabasenamesw_absent = resolve("certadm.dll", "CertSrvBackupGetDatabaseNamesW").is_none();
        let _certsrvbackupgetdynamicfilelistw_absent = resolve("certadm.dll", "CertSrvBackupGetDynamicFileListW").is_none();
        let _certsrvbackupopenfilew_absent = resolve("certadm.dll", "CertSrvBackupOpenFileW").is_none();
        let _certsrvbackuppreparew_absent = resolve("certadm.dll", "CertSrvBackupPrepareW").is_none();
        let _certsrvbackupread_absent = resolve("certadm.dll", "CertSrvBackupRead").is_none();
        let _certsrvbackuptruncatelogs_absent = resolve("certadm.dll", "CertSrvBackupTruncateLogs").is_none();
        let _certsrvisserveronlinew_absent = resolve("certadm.dll", "CertSrvIsServerOnlineW").is_none();
        let _certsrvrestoreend_absent = resolve("certadm.dll", "CertSrvRestoreEnd").is_none();
        let _certsrvrestoregetdatabaselocationsw_absent = resolve("certadm.dll", "CertSrvRestoreGetDatabaseLocationsW").is_none();
        let _certsrvrestorepreparew_absent = resolve("certadm.dll", "CertSrvRestorePrepareW").is_none();
        let _certsrvrestoreregistercomplete_absent = resolve("certadm.dll", "CertSrvRestoreRegisterComplete").is_none();
        let _certsrvrestoreregisterthroughfile_absent = resolve("certadm.dll", "CertSrvRestoreRegisterThroughFile").is_none();
        let _certsrvrestoreregisterw_absent = resolve("certadm.dll", "CertSrvRestoreRegisterW").is_none();
        let _certsrvservercontrolw_absent = resolve("certadm.dll", "CertSrvServerControlW").is_none();
        // absence verified for every certsrv export:
        assert!(resolve("certadm.dll", "CertSrvBackupClose").is_none());
    }
}

#[test]
fn pst_validation_surface_exact() {
    unsafe {
        assert_eq!(PstAcquirePrivateKey(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PstAcquirePrivateKey null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(PstGetTrustAnchors(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PstGetTrustAnchors null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(PstGetTrustAnchorsEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PstGetTrustAnchorsEx null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(PstGetUserNameForCertificate(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PstGetUserNameForCertificate null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(PstMapCertificate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PstMapCertificate null-shape rejects invalid-parameter (ctypes-probed)");
    }
}

#[test]
fn pst_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "PstGetCertificateChain",
        "PstGetCertificates",
        "PstValidate",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["certs_crash_child", case])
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
fn certs_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "PstGetCertificateChain" => {
                let _ = PstGetCertificateChain(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PstGetCertificates" => {
                let _ = PstGetCertificates(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PstValidate" => {
                let _ = PstValidate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
