#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::EventLog::*;

fn handle_is_null(handle: isize) -> bool {
    handle == 0
}

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn nul_terminated(text: &str) -> Vec<u8> {
    text.bytes().chain(std::iter::once(0)).collect()
}

#[test]
fn legacy_event_log_reading_and_information_execute() {
    unsafe {
        let system_w = wide_string("System");
        let log = OpenEventLogW(ptr::null(), system_w.as_ptr());
        assert!(
            !log.is_null(),
            "OpenEventLogW System failed with {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut count = 0u32;
        assert_ne!(GetNumberOfEventLogRecords(log, &mut count), 0);
        assert!(count > 0, "System log has no records");
        let mut oldest = 0u32;
        assert_ne!(GetOldestEventLogRecord(log, &mut oldest), 0);

        let mut buffer = vec![0u8; 65536];
        let mut bytes_read = 0u32;
        let mut bytes_needed = 0u32;
        let read_ok = ReadEventLogW(
            log,
            0x0001 | 0x0004,
            0,
            buffer.as_mut_ptr().cast(),
            buffer.len() as u32,
            &mut bytes_read,
            &mut bytes_needed,
        );
        if read_ok == 0 && bytes_needed > 0 {
            eprintln!("ReadEventLogW needs larger buffer: {bytes_needed}");
        } else {
            assert_ne!(read_ok, 0);
            assert!(bytes_read > 0);
        }

        let mut info_buffer = vec![0u8; 4096];
        let mut info_needed = 0u32;
        let info_ok = GetEventLogInformation(
            log,
            0,
            info_buffer.as_mut_ptr().cast(),
            4096,
            &mut info_needed,
        );
        eprintln!("GetEventLogInformation result {info_ok} needed {info_needed}");

        let change_event =
            windows_sys::Win32::System::Threading::CreateEventW(ptr::null_mut(), 1, 0, ptr::null());
        assert!(!change_event.is_null());
        let notify_ok = NotifyChangeEventLog(log, change_event);
        eprintln!("NotifyChangeEventLog result {notify_ok}");
        assert_ne!(windows_sys::Win32::Foundation::CloseHandle(change_event), 0);

        assert_ne!(CloseEventLog(log), 0);

        let system_a = nul_terminated("System");
        let log_a = OpenEventLogA(ptr::null(), system_a.as_ptr());
        assert!(!log_a.is_null());
        let mut bytes_read_a = 0u32;
        let read_a_ok = ReadEventLogA(
            log_a,
            0x0001 | 0x0004,
            0,
            buffer.as_mut_ptr().cast(),
            buffer.len() as u32,
            &mut bytes_read_a,
            &mut bytes_needed,
        );
        eprintln!("ReadEventLogA result {read_a_ok} bytes {bytes_read_a}");
        assert_ne!(CloseEventLog(log_a), 0);

        let nonexistent = wide_string("C:\\kikizake-nonexistent-backup.evtx");
        let backup_log = OpenBackupEventLogW(ptr::null(), nonexistent.as_ptr());
        assert!(
            backup_log.is_null(),
            "OpenBackupEventLogW of nonexistent file must fail"
        );
        let nonexistent_a = nul_terminated("C:\\kikizake-nonexistent-backup.evtx");
        let backup_log_a = OpenBackupEventLogA(ptr::null(), nonexistent_a.as_ptr());
        assert!(backup_log_a.is_null());

        let clear_result = ClearEventLogW(ptr::null_mut(), ptr::null());
        assert_eq!(clear_result, 0, "ClearEventLogW with null handle must fail");
        let clear_result_a = ClearEventLogA(ptr::null_mut(), ptr::null());
        assert_eq!(clear_result_a, 0);
        let backup_result = BackupEventLogW(ptr::null_mut(), nonexistent.as_ptr());
        assert_eq!(
            backup_result, 0,
            "BackupEventLogW with null handle must fail"
        );
        let backup_result_a = BackupEventLogA(ptr::null_mut(), nonexistent_a.as_ptr());
        assert_eq!(backup_result_a, 0);
    }
}

#[test]
fn legacy_event_source_registration_and_reporting_execute() {
    unsafe {
        let source_name = format!("kikizake-test-{}", std::process::id());
        let source_w = wide_string(&source_name);
        let source_handle = RegisterEventSourceW(ptr::null(), source_w.as_ptr());
        assert!(!source_handle.is_null(), "RegisterEventSourceW failed");

        let message = wide_string("kikizake native API test event");
        let strings = [message.as_ptr()];
        let report_ok = ReportEventW(
            source_handle,
            4,
            0,
            1000,
            ptr::null_mut(),
            1,
            0,
            strings.as_ptr(),
            ptr::null(),
        );
        eprintln!(
            "ReportEventW result {report_ok} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );
        assert_ne!(DeregisterEventSource(source_handle), 0);

        let source_a = nul_terminated(&source_name);
        let source_handle_a = RegisterEventSourceA(ptr::null(), source_a.as_ptr());
        assert!(!source_handle_a.is_null());
        let message_a = nul_terminated("kikizake native API test event ansi");
        let strings_a = [message_a.as_ptr()];
        let report_a_ok = ReportEventA(
            source_handle_a,
            4,
            0,
            1001,
            ptr::null_mut(),
            1,
            0,
            strings_a.as_ptr(),
            ptr::null(),
        );
        eprintln!("ReportEventA result {report_a_ok}");
        assert_ne!(DeregisterEventSource(source_handle_a), 0);
    }
}

#[test]
fn wevtapi_query_render_seek_and_bookmark_execute() {
    unsafe {
        let login = EVT_RPC_LOGIN {
            Server: ptr::null_mut(),
            User: ptr::null_mut(),
            Domain: ptr::null_mut(),
            Password: ptr::null_mut(),
            Flags: 0,
        };
        let session = EvtOpenSession(1, (&raw const login).cast(), 0, 0);
        assert!(session != 0, "EvtOpenSession default failed");

        let system_path = wide_string("System");
        let query_handle = EvtQuery(
            session,
            system_path.as_ptr(),
            ptr::null(),
            EvtQueryChannelPath | EvtQueryForwardDirection,
        );
        assert!(
            query_handle != 0,
            "EvtQuery System failed with {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut events: [isize; 8] = [0; 8];
        let mut returned = 0u32;
        let next_ok = EvtNext(query_handle, 8, events.as_mut_ptr(), 1000, 0, &mut returned);
        assert_ne!(
            next_ok,
            0,
            "EvtNext failed with {}",
            windows_sys::Win32::Foundation::GetLastError()
        );
        assert!(returned > 0, "no events returned from System log");

        let first = events[0];
        let mut render_buf = vec![0u16; 8192];
        let mut buffer_used = 0u32;
        let mut property_count = 0u32;
        let render_ok = EvtRender(
            0,
            first,
            1u32,
            (render_buf.len() * 2) as u32,
            render_buf.as_mut_ptr().cast(),
            &mut buffer_used,
            &mut property_count,
        );
        assert_ne!(
            render_ok,
            0,
            "EvtRender Xml failed with {}",
            windows_sys::Win32::Foundation::GetLastError()
        );
        assert!(buffer_used > 4);
        let xml_len = (buffer_used / 2) as usize;
        let xml: Vec<u16> = render_buf[..xml_len.saturating_sub(1)].to_vec();
        let xml_string = String::from_utf16_lossy(&xml);
        assert!(
            xml_string.contains("<Event"),
            "rendered output is not event xml"
        );

        let mut event_info_buf = vec![0u8; 512];
        let mut event_info_used = 0u32;
        let event_info_ok = EvtGetEventInfo(
            first,
            0,
            512,
            event_info_buf.as_mut_ptr().cast::<EVT_VARIANT>(),
            &mut event_info_used,
        );
        eprintln!("EvtGetEventInfo result {event_info_ok}");

        let bookmark = EvtCreateBookmark(ptr::null());
        assert!(bookmark != 0, "EvtCreateBookmark failed");
        assert_ne!(
            EvtUpdateBookmark(bookmark, first),
            0,
            "EvtUpdateBookmark failed"
        );

        let render_context = EvtCreateRenderContext(0, ptr::null(), 2);
        assert!(render_context != 0, "EvtCreateRenderContext failed");

        let seek_ok = EvtSeek(query_handle, 0, bookmark, 1000, 0);
        eprintln!("EvtSeek with bookmark result {seek_ok}");

        let mut query_info_buf = vec![0u8; 256];
        let mut query_info_used = 0u32;
        let query_info_ok = EvtGetQueryInfo(
            query_handle,
            0,
            256,
            query_info_buf.as_mut_ptr().cast::<EVT_VARIANT>(),
            &mut query_info_used,
        );
        eprintln!("EvtGetQueryInfo result {query_info_ok}");

        let log_handle = EvtOpenLog(session, system_path.as_ptr(), 0);
        eprintln!("EvtOpenLog result null={}", log_handle == 0);
        if log_handle != 0 {
            let mut log_info_buf = vec![0u8; 256];
            let mut log_info_used = 0u32;
            let log_info_ok = EvtGetLogInfo(
                log_handle,
                0,
                256,
                log_info_buf.as_mut_ptr().cast::<EVT_VARIANT>(),
                &mut log_info_used,
            );
            eprintln!("EvtGetLogInfo result {log_info_ok}");
            EvtClose(log_handle);
        }

        for event in events.iter().take(returned as usize) {
            if *event != 0 {
                EvtClose(*event);
            }
        }
        EvtClose(render_context);
        EvtClose(bookmark);
        EvtClose(query_handle);
        EvtClose(session);
    }
}

#[test]
fn wevtapi_export_subscribe_and_cancel_execute() {
    unsafe {
        let system_path = wide_string("System");
        let temp_dir = std::env::temp_dir();
        let export_path = temp_dir.join(format!("kikizake-export-{}.evtx", std::process::id()));
        let export_w = wide_string(&export_path.to_string_lossy());
        let star = wide_string("*");
        let export_ok = EvtExportLog(0, system_path.as_ptr(), star.as_ptr(), export_w.as_ptr(), 0);
        eprintln!(
            "EvtExportLog result {export_ok} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );
        if export_ok != 0 {
            assert!(export_path.exists(), "exported log file missing");
            let archive_ok = EvtArchiveExportedLog(0, export_w.as_ptr(), 0x0409, 0);
            eprintln!("EvtArchiveExportedLog result {archive_ok}");
            let backup_handle = OpenBackupEventLogW(ptr::null(), export_w.as_ptr());
            assert!(
                !backup_handle.is_null(),
                "OpenBackupEventLogW of exported file failed"
            );
            assert_ne!(CloseEventLog(backup_handle), 0);
            let backup_handle_a = OpenBackupEventLogA(
                ptr::null(),
                nul_terminated(&export_path.to_string_lossy()).as_ptr(),
            );
            if !backup_handle_a.is_null() {
                assert_ne!(CloseEventLog(backup_handle_a), 0);
            }
            let _ = std::fs::remove_file(&export_path);
        }

        let signal_event =
            windows_sys::Win32::System::Threading::CreateEventW(ptr::null_mut(), 1, 0, ptr::null());
        assert!(!signal_event.is_null());
        let subscribe = EvtSubscribe(
            0,
            signal_event,
            system_path.as_ptr(),
            star.as_ptr(),
            0,
            ptr::null(),
            None,
            1u32,
        );
        if subscribe != 0 {
            let cancel_ok = EvtCancel(subscribe);
            eprintln!("EvtCancel result {cancel_ok}");
            EvtClose(subscribe);
        } else {
            eprintln!(
                "EvtSubscribe failed with {}",
                windows_sys::Win32::Foundation::GetLastError()
            );
        }
        assert_ne!(windows_sys::Win32::Foundation::CloseHandle(signal_event), 0);

        let clear_result = EvtClearLog(0, system_path.as_ptr(), ptr::null(), 0);
        eprintln!(
            "EvtClearLog result {clear_result} error {} (failure path expected without elevation)",
            windows_sys::Win32::Foundation::GetLastError()
        );
    }
}

#[test]
fn wevtapi_channel_publisher_and_metadata_enumeration_execute() {
    unsafe {
        let channel_enum = EvtOpenChannelEnum(0, 0);
        assert!(channel_enum != 0, "EvtOpenChannelEnum failed");
        let mut path_buf = vec![0u16; 512];
        let mut path_used = 0u32;
        let mut found_system = false;
        loop {
            let next_ok =
                EvtNextChannelPath(channel_enum, 512, path_buf.as_mut_ptr(), &mut path_used);
            if next_ok == 0 {
                break;
            }
            let len = (path_used as usize).saturating_sub(1).min(511);
            let name = String::from_utf16_lossy(&path_buf[..len]);
            if name == "System" {
                found_system = true;
                break;
            }
        }
        assert!(found_system, "System channel not found in enumeration");
        EvtClose(channel_enum);

        let system_path = wide_string("System");
        let channel_config = EvtOpenChannelConfig(0, system_path.as_ptr(), 0);
        assert!(channel_config != 0, "EvtOpenChannelConfig System failed");
        let mut config_buf = vec![0u8; 1024];
        let mut config_used = 0u32;
        let config_ok = EvtGetChannelConfigProperty(
            channel_config,
            0,
            0,
            1024,
            config_buf.as_mut_ptr().cast::<EVT_VARIANT>(),
            &mut config_used,
        );
        eprintln!("EvtGetChannelConfigProperty id0 result {config_ok}");

        let set_config_ok = EvtSetChannelConfigProperty(channel_config, 0, 0, ptr::null());
        eprintln!(
            "EvtSetChannelConfigProperty result {set_config_ok} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );
        let save_config_ok = EvtSaveChannelConfig(channel_config, 0);
        eprintln!(
            "EvtSaveChannelConfig result {save_config_ok} error {} (failure path expected)",
            windows_sys::Win32::Foundation::GetLastError()
        );
        EvtClose(channel_config);

        let publisher_enum = EvtOpenPublisherEnum(0, 0);
        assert!(publisher_enum != 0, "EvtOpenPublisherEnum failed");
        let mut pub_buf = vec![0u16; 512];
        let mut pub_used = 0u32;
        let mut first_publisher: Option<Vec<u16>> = None;
        for _ in 0..50 {
            let next_ok =
                EvtNextPublisherId(publisher_enum, 512, pub_buf.as_mut_ptr(), &mut pub_used);
            if next_ok == 0 {
                break;
            }
            let len = (pub_used as usize).saturating_sub(1).min(511);
            if first_publisher.is_none() {
                first_publisher = Some(pub_buf[..len].to_vec());
            }
        }
        EvtClose(publisher_enum);
        let first_publisher = first_publisher.expect("no publishers enumerated");
        let first_publisher_w: Vec<u16> = first_publisher
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect();

        let metadata = EvtOpenPublisherMetadata(0, first_publisher_w.as_ptr(), ptr::null(), 0, 0);
        assert!(
            metadata != 0,
            "EvtOpenPublisherMetadata failed for first publisher"
        );
        let mut meta_buf = vec![0u8; 1024];
        let mut meta_used = 0u32;
        let meta_ok = EvtGetPublisherMetadataProperty(
            metadata,
            0,
            0,
            1024,
            meta_buf.as_mut_ptr().cast::<EVT_VARIANT>(),
            &mut meta_used,
        );
        eprintln!("EvtGetPublisherMetadataProperty id0 result {meta_ok}");

        let mut format_buf = vec![0u16; 1024];
        let mut format_used = 0u32;
        let format_ok = EvtFormatMessage(
            metadata,
            0,
            0,
            0,
            ptr::null(),
            0,
            1024,
            format_buf.as_mut_ptr(),
            &mut format_used,
        );
        eprintln!("EvtFormatMessage result {format_ok} used {format_used}");
        EvtClose(metadata);
    }
}

#[test]
fn wevtapi_event_metadata_object_array_and_extended_status_execute() {
    unsafe {
        let publisher = wide_string("Microsoft-Windows-Kernel-General");
        let metadata = EvtOpenPublisherMetadata(0, publisher.as_ptr(), ptr::null(), 0, 0);
        if metadata == 0 {
            let fallback = wide_string("Application Error");
            let metadata2 = EvtOpenPublisherMetadata(0, fallback.as_ptr(), ptr::null(), 0, 0);
            assert!(
                metadata2 != 0,
                "EvtOpenPublisherMetadata failed for both publishers"
            );
        }
        let metadata = if metadata == 0 {
            let fallback = wide_string("Application Error");
            EvtOpenPublisherMetadata(0, fallback.as_ptr(), ptr::null(), 0, 0)
        } else {
            metadata
        };
        assert!(metadata != 0);

        let event_meta_enum = EvtOpenEventMetadataEnum(metadata, 0);
        if event_meta_enum != 0 {
            let event_meta = EvtNextEventMetadata(event_meta_enum, 0);
            if event_meta != 0 {
                let mut emeta_buf = vec![0u8; 1024];
                let mut emeta_used = 0u32;
                let emeta_ok = EvtGetEventMetadataProperty(
                    event_meta,
                    0,
                    0,
                    1024,
                    emeta_buf.as_mut_ptr().cast::<EVT_VARIANT>(),
                    &mut emeta_used,
                );
                eprintln!("EvtGetEventMetadataProperty id0 result {emeta_ok}");
                EvtClose(event_meta);
            } else {
                eprintln!("EvtNextEventMetadata null - publisher has no event metadata");
            }
            EvtClose(event_meta_enum);
        } else {
            eprintln!("EvtOpenEventMetadataEnum null for publisher");
        }

        let mut array_size = 0u32;
        let array_size_ok = EvtGetObjectArraySize(0, &mut array_size);
        eprintln!(
            "EvtGetObjectArraySize null array result {array_size_ok} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );
        let mut obj_value = vec![0u8; 64];
        let mut obj_used = 0u32;
        let obj_prop_ok = EvtGetObjectArrayProperty(
            0,
            0,
            0,
            0,
            64,
            obj_value.as_mut_ptr().cast::<EVT_VARIANT>(),
            &mut obj_used,
        );
        eprintln!(
            "EvtGetObjectArrayProperty null array result {obj_prop_ok} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut status_buf = vec![0u16; 512];
        let mut status_used = 0u32;
        let status_ok = EvtGetExtendedStatus(512, status_buf.as_mut_ptr(), &mut status_used);
        eprintln!("EvtGetExtendedStatus result {status_ok} used {status_used}");

        EvtClose(metadata);
    }
}
