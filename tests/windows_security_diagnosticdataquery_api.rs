#![cfg(windows)]

use std::ptr;

use windows_sys::core::GUID;
use windows_sys::Win32::Security::DiagnosticDataQuery::*;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn create_session() -> HDIAGNOSTIC_DATA_QUERY_SESSION {
    unsafe {
        let mut session = ptr::null_mut();
        if DdqCreateSession(CurrentUserData, &raw mut session) == 0 {
            session
        } else {
            ptr::null_mut()
        }
    }
}

// Changing transcript retention is persistent machine configuration. Keep the
// mutating setter reference-only and exercise the corresponding getter below.
#[test]
fn diagnostic_data_transcript_setter_binding_is_available() {
    let _ = DdqSetTranscriptConfiguration;
}

#[test]
fn diagnostic_data_session_access_sampling_and_invalid_object_paths_execute() {
    unsafe {
        let mut allowed_level = 0;
        let allowed_result = DdqGetDiagnosticDataAccessLevelAllowed(&raw mut allowed_level);
        eprintln!("access-level-allowed result {allowed_result:#x} level {allowed_level}");

        let session = create_session();
        if session.is_null() {
            eprintln!("skip: diagnostic data session creation is unavailable or denied");
            return;
        }

        let mut session_level = 0;
        assert_eq!(DdqGetSessionAccessLevel(session, &raw mut session_level), 0);
        assert_eq!(session_level, CurrentUserData);

        let mut configuration = DIAGNOSTIC_DATA_EVENT_TRANSCRIPT_CONFIGURATION::default();
        let config_result = DdqGetTranscriptConfiguration(session, &raw mut configuration);
        eprintln!(
            "transcript-config result {config_result:#x} hours {}",
            configuration.hoursOfHistoryToKeep
        );

        let empty = wide("");
        let zero_guid = GUID::default();
        let event_id = 0u32;
        let event_version = 0u32;
        let keywords = 0u64;
        let mut sampled = 0;
        let sampled_result = DdqIsDiagnosticRecordSampledIn(
            session,
            &raw const zero_guid,
            &raw const zero_guid,
            empty.as_ptr(),
            &raw const event_id,
            empty.as_ptr(),
            &raw const event_version,
            &raw const keywords,
            &raw mut sampled,
        );
        eprintln!("sampled-in result {sampled_result:#x} sampled {sampled}");

        let cancel_result = DdqCancelDiagnosticRecordOperation(session);
        eprintln!("cancel result {cancel_result:#x}");

        let mut payload = ptr::null();
        assert_ne!(
            DdqGetDiagnosticRecordPayload(session, -1, &raw mut payload),
            0,
            "negative row IDs must not yield diagnostic payloads"
        );

        let mut report_count = 0;
        assert_ne!(
            DdqGetDiagnosticReportStoreReportCount(session, u32::MAX, &raw mut report_count),
            0,
            "invalid report store types must fail"
        );
        assert_ne!(
            DdqExtractDiagnosticReport(session, u32::MAX, empty.as_ptr(), empty.as_ptr()),
            0,
            "invalid report extraction input must fail"
        );

        assert_eq!(DdqCloseSession(session), 0);
    }
}

#[test]
fn diagnostic_data_metadata_pages_producers_tags_and_report_lifetimes_execute() {
    unsafe {
        let session = create_session();
        if session.is_null() {
            eprintln!("skip: diagnostic data session creation is unavailable or denied");
            return;
        }
        let criteria = DIAGNOSTIC_DATA_SEARCH_CRITERIA::default();

        let mut record_count = 0;
        let mut min_row = 0;
        let mut max_row = 0;
        let stats_result = DdqGetDiagnosticRecordStats(
            session,
            &raw const criteria,
            &raw mut record_count,
            &raw mut min_row,
            &raw mut max_row,
        );
        eprintln!("record-stats result {stats_result:#x} count {record_count}");

        let mut page = ptr::null_mut();
        let page_result =
            DdqGetDiagnosticRecordPage(session, &raw const criteria, 0, 0, 0, &raw mut page);
        if page_result == 0 && !page.is_null() {
            let mut count = u32::MAX;
            assert_eq!(DdqGetDiagnosticRecordCount(page, &raw mut count), 0);
            assert_eq!(count, 0, "a zero-length page must not contain records");
            let mut record = DIAGNOSTIC_DATA_RECORD::default();
            assert_ne!(DdqGetDiagnosticRecordAtIndex(page, 0, &raw mut record), 0);
            assert_eq!(DdqFreeDiagnosticRecordPage(page), 0);
        }

        let mut producers = ptr::null_mut();
        let producers_result = DdqGetDiagnosticRecordProducers(session, &raw mut producers);
        if producers_result == 0 && !producers.is_null() {
            let mut count = 0;
            assert_eq!(
                DdqGetDiagnosticRecordProducerCount(producers, &raw mut count),
                0
            );
            let mut description = DIAGNOSTIC_DATA_EVENT_PRODUCER_DESCRIPTION::default();
            let index_result =
                DdqGetDiagnosticRecordProducerAtIndex(producers, 0, &raw mut description);
            assert_eq!(index_result == 0, count != 0);
            assert_eq!(DdqFreeDiagnosticRecordProducers(producers), 0);
        }

        let locale = wide("en-US");
        let mut tags = ptr::null_mut();
        let tags_result = DdqGetDiagnosticRecordLocaleTags(session, locale.as_ptr(), &raw mut tags);
        if tags_result == 0 && !tags.is_null() {
            let mut count = 0;
            assert_eq!(
                DdqGetDiagnosticRecordLocaleTagCount(tags, &raw mut count),
                0
            );
            let mut description = DIAGNOSTIC_DATA_EVENT_TAG_DESCRIPTION::default();
            let index_result =
                DdqGetDiagnosticRecordLocaleTagAtIndex(tags, 0, &raw mut description);
            assert_eq!(index_result == 0, count != 0);
            assert_eq!(DdqFreeDiagnosticRecordLocaleTags(tags), 0);
        }

        let empty = wide("");
        let mut categories = ptr::null_mut();
        let categories_result =
            DdqGetDiagnosticRecordProducerCategories(session, empty.as_ptr(), &raw mut categories);
        if categories_result == 0 && !categories.is_null() {
            let mut count = 0;
            assert_eq!(
                DdqGetDiagnosticRecordCategoryCount(categories, &raw mut count),
                0
            );
            let mut description = DIAGNOSTIC_DATA_EVENT_CATEGORY_DESCRIPTION::default();
            let index_result =
                DdqGetDiagnosticRecordCategoryAtIndex(categories, 0, &raw mut description);
            assert_eq!(index_result == 0, count != 0);
            assert_eq!(DdqFreeDiagnosticRecordProducerCategories(categories), 0);
        }

        let mut summary = DIAGNOSTIC_DATA_GENERAL_STATS::default();
        let summary_result =
            DdqGetDiagnosticRecordSummary(session, ptr::null(), 0, &raw mut summary);
        eprintln!(
            "record-summary result {summary_result:#x} events {}",
            summary.totalEventCountLast24Hours
        );

        let mut tag_stats = ptr::null_mut();
        let mut tag_stat_count = 0;
        let tag_distribution_result = DdqGetDiagnosticRecordTagDistribution(
            session,
            ptr::null(),
            u32::MAX,
            &raw mut tag_stats,
            &raw mut tag_stat_count,
        );
        assert_ne!(
            tag_distribution_result, 0,
            "inconsistent producer count must fail"
        );
        let mut binary_stats = ptr::null_mut();
        let mut binary_stat_count = 0;
        let binary_distribution_result = DdqGetDiagnosticRecordBinaryDistribution(
            session,
            ptr::null(),
            u32::MAX,
            8,
            &raw mut binary_stats,
            &raw mut binary_stat_count,
        );
        assert_ne!(
            binary_distribution_result, 0,
            "inconsistent producer count must fail"
        );

        let mut report = ptr::null_mut();
        let report_result = DdqGetDiagnosticReport(session, u32::MAX, &raw mut report);
        if report_result == 0 && !report.is_null() {
            let mut count = 0;
            assert_eq!(DdqGetDiagnosticReportCount(report, &raw mut count), 0);
            let mut data = DIAGNOSTIC_REPORT_DATA::default();
            let index_result = DdqGetDiagnosticReportAtIndex(report, 0, &raw mut data);
            assert_eq!(index_result == 0, count != 0);
            assert_eq!(DdqFreeDiagnosticReport(report), 0);
        }

        assert_eq!(DdqCloseSession(session), 0);
    }
}
