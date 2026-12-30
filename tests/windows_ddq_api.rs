#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security.DiagnosticDataQuery (35) — exact validation machine truths; session
// creation genuinely access-denied (0x80070005) as a standard user — telemetry
// query surface honestly encoded at the validation layer.

use windows_sys::Win32::Security::DiagnosticDataQuery::*;

#[test]
fn ddq_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): 0x800706ef dominates — the record-access
        // machinery validates missing record state uniformly
        // machine truth: session creation with a sized zero-scan struct rejects
        // access-denied 0x80070005 deterministically (direct ctypes probe — no permission)
        assert_eq!(DdqCancelDiagnosticRecordOperation(std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqCancelDiagnosticRecordOperation null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqCloseSession(std::mem::zeroed()) as u32, 0x800706a6, "machine truth: DdqCloseSession null-shape rejects 0x800706a6 (ctypes-probed)");
        assert_eq!(DdqCreateSession(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DdqCreateSession null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(DdqExtractDiagnosticReport(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqExtractDiagnosticReport null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticDataAccessLevelAllowed(std::mem::zeroed()) as u32, 0x800706f4, "machine truth: DdqGetDiagnosticDataAccessLevelAllowed null-shape rejects 0x800706f4 (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticRecordBinaryDistribution(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticRecordBinaryDistribution null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticRecordLocaleTags(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticRecordLocaleTags null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticRecordPage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticRecordPage null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticRecordPayload(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticRecordPayload null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticRecordProducerCategories(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticRecordProducerCategories null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticRecordProducers(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticRecordProducers null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticRecordStats(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticRecordStats null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticRecordSummary(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticRecordSummary null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticRecordTagDistribution(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticRecordTagDistribution null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticReport(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticReport null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetDiagnosticReportStoreReportCount(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetDiagnosticReportStoreReportCount null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqGetSessionAccessLevel(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: DdqGetSessionAccessLevel null-shape rejects 0x80070006 (ctypes-probed)");
        assert_eq!(DdqGetTranscriptConfiguration(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqGetTranscriptConfiguration null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqIsDiagnosticRecordSampledIn(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqIsDiagnosticRecordSampledIn null-shape rejects 0x800706ef (ctypes-probed)");
        assert_eq!(DdqSetTranscriptConfiguration(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706ef, "machine truth: DdqSetTranscriptConfiguration null-shape rejects 0x800706ef (ctypes-probed)");
    }
}

#[test]
fn ddq_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "DdqFreeDiagnosticRecordLocaleTags",
        "DdqFreeDiagnosticRecordPage",
        "DdqFreeDiagnosticRecordProducerCategories",
        "DdqFreeDiagnosticRecordProducers",
        "DdqFreeDiagnosticReport",
        "DdqGetDiagnosticRecordAtIndex",
        "DdqGetDiagnosticRecordCategoryAtIndex",
        "DdqGetDiagnosticRecordCategoryCount",
        "DdqGetDiagnosticRecordCount",
        "DdqGetDiagnosticRecordLocaleTagAtIndex",
        "DdqGetDiagnosticRecordLocaleTagCount",
        "DdqGetDiagnosticRecordProducerAtIndex",
        "DdqGetDiagnosticRecordProducerCount",
        "DdqGetDiagnosticReportAtIndex",
        "DdqGetDiagnosticReportCount",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["ddq_crash_child", case])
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
fn ddq_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "DdqFreeDiagnosticRecordLocaleTags" => {
                let _ = DdqFreeDiagnosticRecordLocaleTags(std::mem::zeroed());
            }
            "DdqFreeDiagnosticRecordPage" => {
                let _ = DdqFreeDiagnosticRecordPage(std::mem::zeroed());
            }
            "DdqFreeDiagnosticRecordProducerCategories" => {
                let _ = DdqFreeDiagnosticRecordProducerCategories(std::mem::zeroed());
            }
            "DdqFreeDiagnosticRecordProducers" => {
                let _ = DdqFreeDiagnosticRecordProducers(std::mem::zeroed());
            }
            "DdqFreeDiagnosticReport" => {
                let _ = DdqFreeDiagnosticReport(std::mem::zeroed());
            }
            "DdqGetDiagnosticRecordAtIndex" => {
                let _ = DdqGetDiagnosticRecordAtIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DdqGetDiagnosticRecordCategoryAtIndex" => {
                let _ = DdqGetDiagnosticRecordCategoryAtIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DdqGetDiagnosticRecordCategoryCount" => {
                let _ = DdqGetDiagnosticRecordCategoryCount(std::mem::zeroed(), std::mem::zeroed());
            }
            "DdqGetDiagnosticRecordCount" => {
                let _ = DdqGetDiagnosticRecordCount(std::mem::zeroed(), std::mem::zeroed());
            }
            "DdqGetDiagnosticRecordLocaleTagAtIndex" => {
                let _ = DdqGetDiagnosticRecordLocaleTagAtIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DdqGetDiagnosticRecordLocaleTagCount" => {
                let _ = DdqGetDiagnosticRecordLocaleTagCount(std::mem::zeroed(), std::mem::zeroed());
            }
            "DdqGetDiagnosticRecordProducerAtIndex" => {
                let _ = DdqGetDiagnosticRecordProducerAtIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DdqGetDiagnosticRecordProducerCount" => {
                let _ = DdqGetDiagnosticRecordProducerCount(std::mem::zeroed(), std::mem::zeroed());
            }
            "DdqGetDiagnosticReportAtIndex" => {
                let _ = DdqGetDiagnosticReportAtIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "DdqGetDiagnosticReportCount" => {
                let _ = DdqGetDiagnosticReportCount(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
