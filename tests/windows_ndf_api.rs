#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// NetworkManagement.NetworkDiagnosticsFramework (16) — connectivity-incident lifecycle
// positive round trip; ndf-specific hresult validation machine truths exact.

use windows_sys::Win32::NetworkManagement::NetworkDiagnosticsFramework::*;

#[test]
fn ndf_incident_lifecycle_positive() {
    unsafe {
        // machine truth (ctypes-cracked): connectivity-incident creation genuinely positive
        let mut hinc: *mut core::ffi::c_void = std::ptr::null_mut();
        let r = NdfCreateConnectivityIncident(&mut hinc);
        assert_eq!(r, 0, "machine truth: connectivity-incident creation positive S_OK");
        assert!(!hinc.is_null(), "machine truth: genuine incident handle non-null");
        let rc = NdfCloseIncident(hinc);
        assert_eq!(rc, 0, "machine truth: close on the genuine incident positive — full lifecycle round trip");
    }
}

#[test]
fn ndf_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): ndf-specific hresult 0x8008f905 dominates
        // the creation surface (helper-class-not-found); invalid-handle for the operation surface
        assert_eq!(NdfCancelIncident(std::mem::zeroed()) as u32, 0x80070006, "machine truth: NdfCancelIncident null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(NdfCreateDNSIncident(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8008f905, "machine truth: NdfCreateDNSIncident null-shape outcome 0x8008f905 exact (ctypes-probed)");
        assert_eq!(NdfCreateGroupingIncident(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8008f905, "machine truth: NdfCreateGroupingIncident null-shape outcome 0x8008f905 exact (ctypes-probed)");
        assert_eq!(NdfCreateIncident(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8008f901, "machine truth: NdfCreateIncident null-shape outcome 0x8008f901 exact (ctypes-probed)");
        assert_eq!(NdfCreateNetConnectionIncident(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8008f905, "machine truth: NdfCreateNetConnectionIncident null-shape outcome 0x8008f905 exact (ctypes-probed)");
        assert_eq!(NdfCreatePnrpIncident(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8008f905, "machine truth: NdfCreatePnrpIncident null-shape outcome 0x8008f905 exact (ctypes-probed)");
        assert_eq!(NdfCreateSharingIncident(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8008f905, "machine truth: NdfCreateSharingIncident null-shape outcome 0x8008f905 exact (ctypes-probed)");
        assert_eq!(NdfCreateWebIncident(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8008f905, "machine truth: NdfCreateWebIncident null-shape outcome 0x8008f905 exact (ctypes-probed)");
        assert_eq!(NdfCreateWebIncidentEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8008f905, "machine truth: NdfCreateWebIncidentEx null-shape outcome 0x8008f905 exact (ctypes-probed)");
        assert_eq!(NdfCreateWinSockIncident(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8008f905, "machine truth: NdfCreateWinSockIncident null-shape outcome 0x8008f905 exact (ctypes-probed)");
        assert_eq!(NdfDiagnoseIncident(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: NdfDiagnoseIncident null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(NdfExecuteDiagnosis(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: NdfExecuteDiagnosis null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(NdfGetTraceFile(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: NdfGetTraceFile null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(NdfRepairIncident(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: NdfRepairIncident null-shape outcome 0x80070006 exact (ctypes-probed)");
    }
}
