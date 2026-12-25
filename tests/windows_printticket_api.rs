#![cfg(windows)]

mod native {
    pub mod printticket;
}

use std::ptr;

use native::printticket::{
    HPTPROVIDER, K_PRINTER_DEFAULT_DEVMODE, PT_JOB_SCOPE, PrintTicketApi, S_PT_CONFLICT_RESOLVED,
    S_PT_NO_CONFLICT, Stream, free_bstr, memory_stream, rewind, stream_bytes, stream_from_bytes,
};
use winapi::shared::winerror::S_OK;
use winapi::shared::wtypes::BSTR;

const PRINT_TICKET_XML: &str = concat!(
    r#"<?xml version="1.0" encoding="utf-8"?>"#,
    r#"<psf:PrintTicket xmlns:psf="http://schemas.microsoft.com/windows/2003/08/printing/printschemaframework" "#,
    r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema" "#,
    r#"xmlns:psk="http://schemas.microsoft.com/windows/2003/08/printing/printschemakeywords" version="1">"#,
    r#"</psf:PrintTicket>"#,
);

struct Provider {
    api: PrintTicketApi,
    handle: HPTPROVIDER,
}

impl Drop for Provider {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                (self.api.close_provider)(self.handle);
            }
        }
    }
}

fn open_provider(api: PrintTicketApi) -> Option<Provider> {
    for printer in [
        "Microsoft Print to PDF",
        "Microsoft XPS Document Writer",
        "Fax",
    ] {
        let printer = native::printticket::wide(printer);
        let mut max_version = 0;
        let hr = unsafe { (api.query_schema_version_support)(printer.as_ptr(), &mut max_version) };
        if hr != S_OK || max_version == 0 {
            continue;
        }

        let mut basic = ptr::null_mut();
        let hr = unsafe { (api.open_provider)(printer.as_ptr(), max_version, &mut basic) };
        if hr != S_OK || basic.is_null() {
            continue;
        }
        let close_hr = unsafe { (api.close_provider)(basic) };
        assert_eq!(close_hr, S_OK);

        let mut handle = ptr::null_mut();
        let mut used_version = 0;
        let hr = unsafe {
            (api.open_provider_ex)(
                printer.as_ptr(),
                max_version,
                max_version,
                &mut handle,
                &mut used_version,
            )
        };
        if hr == S_OK && !handle.is_null() {
            assert_eq!(used_version, max_version);
            return Some(Provider { api, handle });
        }
    }
    None
}

fn provider_or_skip(api: PrintTicketApi) -> Option<Provider> {
    let provider = open_provider(api);
    if provider.is_none() {
        eprintln!("skipping PrintTicket tests: no supported local print provider is available");
    }
    provider
}

fn clear_error(error: BSTR) {
    unsafe { free_bstr(error) };
}

fn assert_xml_output(stream: &Stream, needle: &str) {
    let bytes = unsafe { stream_bytes(stream.0) };
    assert!(!bytes.is_empty(), "PrintTicket output stream is empty");
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        text.contains(needle),
        "PrintTicket output does not contain {needle}: first bytes {:?}",
        &bytes[..bytes.len().min(80)]
    );
}

fn load_or_skip() -> Option<PrintTicketApi> {
    let api = PrintTicketApi::load();
    if api.is_none() {
        eprintln!("skipping PrintTicket tests: prntvpt.dll is unavailable");
    }
    api
}

#[test]
fn printticket_provider_schema_capabilities_and_resources_execute() {
    let Some(api) = load_or_skip() else { return };
    let Some(provider) = provider_or_skip(api) else {
        return;
    };

    unsafe {
        let capabilities = memory_stream().expect("memory stream");
        let mut error = ptr::null_mut();
        let hr = (api.get_print_capabilities)(
            provider.handle,
            ptr::null_mut(),
            capabilities.0,
            &mut error,
        );
        clear_error(error);
        assert_eq!(hr, S_OK);
        assert_xml_output(&capabilities, "PrintCapabilities");

        let device_capabilities = memory_stream().expect("memory stream");
        let mut error = ptr::null_mut();
        let hr = (api.get_print_device_capabilities)(
            provider.handle,
            ptr::null_mut(),
            device_capabilities.0,
            &mut error,
        );
        clear_error(error);
        assert_eq!(hr, S_OK);
        assert_xml_output(&device_capabilities, "PrintDeviceCapabilities");

        let locale = native::printticket::wide("en-US");
        let device_resources = memory_stream().expect("memory stream");
        let mut error = ptr::null_mut();
        let hr = (api.get_print_device_resources)(
            provider.handle,
            locale.as_ptr(),
            ptr::null_mut(),
            device_resources.0,
            &mut error,
        );
        clear_error(error);
        assert_eq!(hr, S_OK);
        assert_xml_output(&device_resources, "<root");
    }
}

#[test]
fn printticket_merge_validate_and_devmode_roundtrip_execute() {
    let Some(api) = load_or_skip() else { return };
    let Some(provider) = provider_or_skip(api) else {
        return;
    };

    unsafe {
        let base =
            stream_from_bytes(PRINT_TICKET_XML.as_bytes()).expect("base print ticket stream");
        let merged = memory_stream().expect("merged print ticket stream");
        let mut error = ptr::null_mut();
        let hr = (api.merge_and_validate_print_ticket)(
            provider.handle,
            base.0,
            ptr::null_mut(),
            PT_JOB_SCOPE,
            merged.0,
            &mut error,
        );
        clear_error(error);
        assert!(
            hr == S_PT_NO_CONFLICT || hr == S_PT_CONFLICT_RESOLVED,
            "PTMergeAndValidatePrintTicket returned {hr:#010x}"
        );
        assert_xml_output(&merged, "PrintTicket");
        assert_eq!(rewind(merged.0), S_OK);

        let mut devmode_size = 0;
        let mut devmode = ptr::null_mut();
        let mut error = ptr::null_mut();
        let hr = (api.convert_print_ticket_to_devmode)(
            provider.handle,
            merged.0,
            K_PRINTER_DEFAULT_DEVMODE,
            PT_JOB_SCOPE,
            &mut devmode_size,
            &mut devmode,
            &mut error,
        );
        clear_error(error);
        assert_eq!(hr, S_OK);
        assert!(devmode_size > 0 && !devmode.is_null());

        let roundtrip = memory_stream().expect("roundtrip print ticket stream");
        let hr = (api.convert_devmode_to_print_ticket)(
            provider.handle,
            devmode_size,
            devmode,
            PT_JOB_SCOPE,
            roundtrip.0,
        );
        assert_eq!(hr, S_OK);
        assert_xml_output(&roundtrip, "PrintTicket");

        assert_eq!((api.release_memory)(devmode), S_OK);
    }
}
