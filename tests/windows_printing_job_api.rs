#![cfg(windows)]

mod native {
    pub mod printing;
}

use native::printing::{lossy_wide_ptr, open_nul_printer, wide};
use std::ffi::CString;
use std::ptr;
use windows_sys::Win32::Graphics::Printing::*;

unsafe fn job_info_buffer(
    h: PRINTER_HANDLE,
    job_id: u32,
    level: u32,
    wide_api: bool,
) -> Option<Vec<u8>> {
    unsafe {
        let mut needed = 0u32;
        if wide_api {
            let _ = GetJobW(h, job_id, level, ptr::null_mut(), 0, &mut needed);
        } else {
            let _ = GetJobA(h, job_id, level, ptr::null_mut(), 0, &mut needed);
        }
        if needed == 0 {
            return None;
        }
        let mut buffer = vec![0u8; needed as usize];
        let ok = if wide_api {
            GetJobW(h, job_id, level, buffer.as_mut_ptr(), needed, &mut needed)
        } else {
            GetJobA(h, job_id, level, buffer.as_mut_ptr(), needed, &mut needed)
        };
        (ok != 0).then_some(buffer)
    }
}

unsafe fn enum_jobs_buffer(h: PRINTER_HANDLE, level: u32, wide_api: bool) -> Vec<u8> {
    unsafe {
        let mut needed = 0u32;
        let mut returned = 0u32;
        if wide_api {
            let _ = EnumJobsW(
                h,
                0,
                16,
                level,
                ptr::null_mut(),
                0,
                &mut needed,
                &mut returned,
            );
        } else {
            let _ = EnumJobsA(
                h,
                0,
                16,
                level,
                ptr::null_mut(),
                0,
                &mut needed,
                &mut returned,
            );
        }
        if needed == 0 {
            return Vec::new();
        }
        let mut buffer = vec![0u8; needed as usize];
        let ok = if wide_api {
            EnumJobsW(
                h,
                0,
                16,
                level,
                buffer.as_mut_ptr(),
                needed,
                &mut needed,
                &mut returned,
            )
        } else {
            EnumJobsA(
                h,
                0,
                16,
                level,
                buffer.as_mut_ptr(),
                needed,
                &mut needed,
                &mut returned,
            )
        };
        if ok == 0 { Vec::new() } else { buffer }
    }
}

#[test]
fn printing_raw_job_lifecycle_writes_only_to_nul_port() {
    let Some(printer) = open_nul_printer() else {
        eprintln!("NUL: printer cannot be opened; skipping");
        return;
    };
    let h = printer.handle();
    unsafe {
        let mut doc_name = wide("kikizake printing job probe");
        let mut datatype = wide("RAW");
        let doc = DOC_INFO_1W {
            pDocName: doc_name.as_mut_ptr(),
            pOutputFile: ptr::null_mut(),
            pDatatype: datatype.as_mut_ptr(),
        };
        let job_id = StartDocPrinterW(h, 1, &doc);
        assert_ne!(job_id, 0, "StartDocPrinterW failed");

        let _ = SetJobW(h, job_id, 0, ptr::null(), JOB_CONTROL_PAUSE);
        let info = job_info_buffer(h, job_id, 1, true);
        assert!(info.is_some(), "GetJobW level 1 failed");
        if let Some(info) = info {
            let job = &*(info.as_ptr() as *const JOB_INFO_1W);
            assert_eq!(job.JobId, job_id);
        }
        assert!(!enum_jobs_buffer(h, 1, true).is_empty(), "EnumJobsW failed");
        let _ = enum_jobs_buffer(h, 1, false);

        assert_ne!(StartPagePrinter(h), 0, "StartPagePrinter failed");
        let payload = b"kikizake nul-port payload\r\n";
        let mut written = 0u32;
        assert_ne!(
            WritePrinter(
                h,
                payload.as_ptr() as *const core::ffi::c_void,
                payload.len() as u32,
                &mut written,
            ),
            0,
            "WritePrinter failed"
        );
        assert_eq!(written, payload.len() as u32);
        let mut flushed = 0u32;
        let _ = FlushPrinter(
            h,
            payload.as_ptr() as *const core::ffi::c_void,
            payload.len() as u32,
            &mut flushed,
            0,
        );
        assert_ne!(EndPagePrinter(h), 0, "EndPagePrinter failed");
        let _ = SetJobW(h, job_id, 0, ptr::null(), JOB_CONTROL_RESUME);
        assert_ne!(EndDocPrinter(h), 0, "EndDocPrinter failed");
    }
}

#[test]
fn printing_raw_job_ansi_variant_and_abort() {
    let Some(printer) = open_nul_printer() else {
        eprintln!("NUL: printer cannot be opened; skipping");
        return;
    };
    let h = printer.handle();
    unsafe {
        let mut doc_name = CString::new("kikizake printing ansi probe")
            .unwrap_or_else(|_| CString::new("probe").unwrap())
            .into_bytes_with_nul();
        let mut datatype = CString::new("RAW")
            .unwrap_or_else(|_| CString::new("raw").unwrap())
            .into_bytes_with_nul();
        let doc = DOC_INFO_1A {
            pDocName: doc_name.as_mut_ptr(),
            pOutputFile: ptr::null_mut(),
            pDatatype: datatype.as_mut_ptr(),
        };
        let job_id = StartDocPrinterA(h, 1, &doc);
        assert_ne!(job_id, 0, "StartDocPrinterA failed");
        let info = job_info_buffer(h, job_id, 1, false);
        assert!(info.is_some(), "GetJobA level 1 failed");
        assert!(
            !enum_jobs_buffer(h, 1, false).is_empty(),
            "EnumJobsA failed"
        );
        assert_ne!(AbortPrinter(h), 0, "AbortPrinter failed");
    }
}
#[test]
fn printing_job_named_properties_are_exercised_on_transient_job() {
    let Some(printer) = open_nul_printer() else {
        eprintln!("NUL: printer cannot be opened; skipping");
        return;
    };
    let h = printer.handle();
    unsafe {
        let mut doc_name = wide("kikizake printing property probe");
        let mut datatype = wide("RAW");
        let doc = DOC_INFO_1W {
            pDocName: doc_name.as_mut_ptr(),
            pOutputFile: ptr::null_mut(),
            pDatatype: datatype.as_mut_ptr(),
        };
        let job_id = StartDocPrinterW(h, 1, &doc);
        assert_ne!(job_id, 0, "StartDocPrinterW failed");
        let _ = SetJobW(h, job_id, 0, ptr::null(), JOB_CONTROL_PAUSE);

        let mut property_name = wide("kikizake.test");
        let mut named = PrintNamedProperty {
            propertyName: property_name.as_mut_ptr(),
            propertyValue: PrintPropertyValue::default(),
        };
        named.propertyValue.ePropertyType = kPropertyTypeInt32;
        named.propertyValue.value.propertyInt32 = 7;
        let set_status = SetJobNamedProperty(h, job_id, &named);
        if set_status == 0 {
            let mut value = PrintPropertyValue::default();
            let get_status =
                GetJobNamedPropertyValue(h, job_id, property_name.as_ptr(), &mut value);
            if get_status == 0 {
                FreePrintPropertyValue(&mut value);
            }
            let _ = DeleteJobNamedProperty(h, job_id, property_name.as_ptr());
        }
        let mut count = 0u32;
        let mut properties = ptr::null_mut();
        let enum_status = EnumJobNamedProperties(h, job_id, &mut count, &mut properties);
        if enum_status == 0 && !properties.is_null() {
            FreePrintNamedPropertyArray(count, &mut properties);
        }

        let _ = SetJobW(h, job_id, 0, ptr::null(), JOB_CONTROL_RESUME);
        assert_ne!(AbortPrinter(h), 0, "AbortPrinter cleanup failed");
    }
}

#[test]
fn printing_add_job_and_schedule_job_write_only_to_nul_port() {
    let Some(printer) = open_nul_printer() else {
        eprintln!("NUL: printer cannot be opened; skipping");
        return;
    };
    let h = printer.handle();
    unsafe {
        let mut needed = 0u32;
        let _ = AddJobW(h, 1, ptr::null_mut(), 0, &mut needed);
        assert_ne!(needed, 0, "AddJobW did not report a buffer size");
        let mut buffer = vec![0u8; needed as usize];
        if AddJobW(h, 1, buffer.as_mut_ptr(), needed, &mut needed) == 0 {
            eprintln!("AddJobW is not supported for this printer; skipping ScheduleJob probe");
            return;
        }
        let info = &*(buffer.as_ptr() as *const ADDJOB_INFO_1W);
        let job_id = info.JobId;
        assert_ne!(job_id, 0);
        let path = lossy_wide_ptr(info.Path as windows_sys::core::PCWSTR);
        assert!(!path.is_empty());
        if let Err(error) = std::fs::write(&path, b"kikizake addjob nul payload\r\n") {
            let _ = SetJobW(h, job_id, 0, ptr::null(), JOB_CONTROL_DELETE);
            panic!("failed to write AddJob spool file {path}: {error}");
        }
        let scheduled = ScheduleJob(h, job_id);
        if scheduled == 0 {
            let _ = SetJobW(h, job_id, 0, ptr::null(), JOB_CONTROL_DELETE);
        }
        assert_ne!(scheduled, 0, "ScheduleJob failed");
    }
}
