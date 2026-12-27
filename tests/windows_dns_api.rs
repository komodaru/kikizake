#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::NetworkManagement::Dns::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn nul_terminated(text: &str) -> Vec<u8> {
    text.bytes().chain(std::iter::once(0)).collect()
}

fn build_a_record(name: &[u8], address: u32) -> DNS_RECORDA {
    let mut record = DNS_RECORDA {
        pNext: ptr::null_mut(),
        pName: name.as_ptr() as windows_sys::core::PSTR,
        wType: DNS_TYPE_A,
        wDataLength: 4,
        Flags: DNS_RECORDA_0::default(),
        dwTtl: 300,
        dwReserved: 0,
        Data: DNS_RECORDA_1::default(),
    };
    record.Data.A.IpAddress = address;
    record
}

fn build_wire_response() -> Vec<u8> {
    let mut message = Vec::new();
    message.extend_from_slice(&0x1234u16.to_be_bytes());
    message.extend_from_slice(&0x8180u16.to_be_bytes());
    message.extend_from_slice(&1u16.to_le_bytes());
    message.extend_from_slice(&1u16.to_le_bytes());
    message.extend_from_slice(&0u16.to_le_bytes());
    message.extend_from_slice(&0u16.to_le_bytes());
    for label in ["www", "example", "com"] {
        message.push(label.len() as u8);
        message.extend_from_slice(label.as_bytes());
    }
    message.push(0);
    message.extend_from_slice(&1u16.to_be_bytes());
    message.extend_from_slice(&1u16.to_be_bytes());
    message.extend_from_slice(&0xc00cu16.to_be_bytes());
    message.extend_from_slice(&1u16.to_be_bytes());
    message.extend_from_slice(&1u16.to_be_bytes());
    message.extend_from_slice(&300u32.to_be_bytes());
    message.extend_from_slice(&4u16.to_be_bytes());
    message.extend_from_slice(&[93, 184, 216, 34]);
    message
}

#[test]
fn name_validation_comparison_and_write_question_execute() {
    unsafe {
        let host_w = wide_string("localhost");
        let host_a = nul_terminated("localhost");
        assert_eq!(DnsValidateName_W(host_w.as_ptr(), 0), 0);
        assert_eq!(DnsValidateName_A(host_a.as_ptr(), 0), 0);
        assert_eq!(DnsValidateName_UTF8(host_a.as_ptr(), 0), 0);
        let bad_w = wide_string("bad..name..");
        let bad_a = nul_terminated("bad..name..");
        assert_ne!(DnsValidateName_W(bad_w.as_ptr(), 0), 0);
        assert_ne!(DnsValidateName_A(bad_a.as_ptr(), 0), 0);
        assert_ne!(DnsValidateName_UTF8(bad_a.as_ptr(), 0), 0);
        let fqdn_w = wide_string("host.example.com");
        assert_eq!(DnsValidateName_W(fqdn_w.as_ptr(), 2), 0);
        assert_ne!(DnsValidateName_W(fqdn_w.as_ptr(), 1), 0);

        let left_w = wide_string("www.example.com");
        let same_w = wide_string("WWW.EXAMPLE.COM");
        let right_w = wide_string("other.example.com");
        assert_ne!(DnsNameCompare_W(left_w.as_ptr(), same_w.as_ptr()), 0);
        assert_eq!(DnsNameCompare_W(left_w.as_ptr(), right_w.as_ptr()), 0);
        let left_a = nul_terminated("www.example.com");
        let same_a = nul_terminated("WWW.EXAMPLE.COM");
        let right_a = nul_terminated("other.example.com");
        assert_ne!(DnsNameCompare_A(left_a.as_ptr(), same_a.as_ptr()), 0);
        assert_eq!(DnsNameCompare_A(left_a.as_ptr(), right_a.as_ptr()), 0);

        let mut buffer = vec![0u8; 2048];
        let mut size = buffer.len() as u32;
        assert_ne!(
            DnsWriteQuestionToBuffer_W(
                buffer.as_mut_ptr().cast(),
                &mut size,
                left_w.as_ptr(),
                DNS_TYPE_A,
                0x1234,
                1,
            ),
            0
        );
        assert!(size > 12);
        assert!(size < 2048);

        let mut buffer_utf8 = vec![0u8; 2048];
        let mut size_utf8 = buffer_utf8.len() as u32;
        assert_ne!(
            DnsWriteQuestionToBuffer_UTF8(
                buffer_utf8.as_mut_ptr().cast(),
                &mut size_utf8,
                left_a.as_ptr(),
                DNS_TYPE_A,
                0x1234,
                1,
            ),
            0
        );
        assert_eq!(size, size_utf8);
        assert_eq!(&buffer[..size as usize], &buffer_utf8[..size_utf8 as usize]);
    }
}

#[test]
fn wire_message_extraction_and_record_set_operations_execute() {
    unsafe {
        let wire = build_wire_response();
        let mut records: *mut DNS_RECORDA = ptr::null_mut();
        let status =
            DnsExtractRecordsFromMessage_W(wire.as_ptr().cast(), wire.len() as u16, &mut records);
        assert_eq!(status, 0);
        assert!(!records.is_null());
        let first = &*records;
        assert_eq!(first.wType, DNS_TYPE_A);
        assert_ne!(first.Data.A.IpAddress, 0);
        DnsFree(records.cast(), DnsFreeRecordList);

        let mut records_utf8: *mut DNS_RECORDA = ptr::null_mut();
        let status = DnsExtractRecordsFromMessage_UTF8(
            wire.as_ptr().cast(),
            wire.len() as u16,
            &mut records_utf8,
        );
        assert_eq!(status, 0);
        assert!(!records_utf8.is_null());
        let first_utf8 = &*records_utf8;
        assert_eq!(first_utf8.wType, DNS_TYPE_A);
        let mut name_len = 0usize;
        while *first_utf8.pName.add(name_len) != 0 {
            name_len += 1;
        }
        let name = std::slice::from_raw_parts(first_utf8.pName, name_len);
        assert_eq!(name, b"www.example.com");

        let copied_unicode = DnsRecordCopyEx(records_utf8, DnsCharSetUtf8, DnsCharSetUnicode);
        assert!(!copied_unicode.is_null());
        DnsFree(copied_unicode.cast(), DnsFreeRecordList);

        let copied = DnsRecordCopyEx(records_utf8, DnsCharSetUtf8, DnsCharSetUtf8);
        assert!(!copied.is_null());
        assert_ne!(DnsRecordCompare(records_utf8, copied), 0);
        DnsFree(copied.cast(), DnsFreeRecordList);

        let copy_set = DnsRecordSetCopyEx(records_utf8, DnsCharSetUtf8, DnsCharSetUtf8);
        assert!(!copy_set.is_null());
        let mut diff1: *mut DNS_RECORDA = ptr::null_mut();
        let mut diff2: *mut DNS_RECORDA = ptr::null_mut();
        let identical = DnsRecordSetCompare(records_utf8, copy_set, &mut diff1, &mut diff2);
        assert_ne!(identical, 0);
        assert!(diff1.is_null());
        assert!(diff2.is_null());

        let detached = DnsRecordSetDetach(copy_set);
        if !detached.is_null() {
            DnsFree(detached.cast(), DnsFreeRecordList);
        }
        DnsFree(copy_set.cast(), DnsFreeRecordList);
        DnsFree(records_utf8.cast(), DnsFreeRecordList);
    }
}

#[test]
fn live_queries_config_and_context_handles_execute() {
    unsafe {
        let host_w = wide_string("localhost");
        let host_a = nul_terminated("localhost");

        let mut records: *mut DNS_RECORDA = ptr::null_mut();
        let status = DnsQuery_W(
            host_w.as_ptr(),
            DNS_TYPE_A,
            DNS_QUERY_STANDARD,
            ptr::null_mut(),
            &mut records,
            ptr::null_mut(),
        );
        assert_eq!(status, 0, "localhost A query failed with {status}");
        assert!(!records.is_null());
        DnsFree(records.cast(), DnsFreeRecordList);

        let mut records_a: *mut DNS_RECORDA = ptr::null_mut();
        let status = DnsQuery_A(
            host_a.as_ptr(),
            DNS_TYPE_A,
            DNS_QUERY_STANDARD,
            ptr::null_mut(),
            &mut records_a,
            ptr::null_mut(),
        );
        assert_eq!(status, 0);
        DnsFree(records_a.cast(), DnsFreeRecordList);

        let mut records_u: *mut DNS_RECORDA = ptr::null_mut();
        let status = DnsQuery_UTF8(
            host_a.as_ptr(),
            DNS_TYPE_A,
            DNS_QUERY_STANDARD,
            ptr::null_mut(),
            &mut records_u,
            ptr::null_mut(),
        );
        assert_eq!(status, 0);
        DnsFree(records_u.cast(), DnsFreeRecordList);

        let mut request = DNS_QUERY_REQUEST {
            Version: DNS_QUERY_REQUEST_VERSION1,
            QueryName: host_w.as_ptr(),
            QueryType: DNS_TYPE_A,
            QueryOptions: DNS_QUERY_STANDARD as u64,
            pDnsServerList: ptr::null_mut(),
            InterfaceIndex: 0,
            pQueryCompletionCallback: None,
            pQueryContext: ptr::null_mut(),
        };
        let mut result = DNS_QUERY_RESULT {
            Version: DNS_QUERY_REQUEST_VERSION1,
            QueryStatus: 0,
            QueryOptions: 0,
            pQueryRecords: ptr::null_mut(),
            Reserved: ptr::null_mut(),
        };
        let query_status = DnsQueryEx(&raw mut request, &raw mut result, ptr::null_mut());
        assert_eq!(
            query_status, 0,
            "DnsQueryEx localhost failed with {query_status}"
        );
        assert_eq!(result.QueryStatus, 0);
        assert!(!result.pQueryRecords.is_null());
        DnsFree(result.pQueryRecords.cast(), DnsFreeRecordList);

        static RAW_RESULT_PTR: std::sync::atomic::AtomicUsize =
            std::sync::atomic::AtomicUsize::new(0);
        unsafe extern "system" fn raw_completion(
            _context: *const core::ffi::c_void,
            results: *const DNS_QUERY_RAW_RESULT,
        ) {
            RAW_RESULT_PTR.store(results as usize, std::sync::atomic::Ordering::SeqCst);
        }
        RAW_RESULT_PTR.store(0, std::sync::atomic::Ordering::SeqCst);
        let mut raw_request: DNS_QUERY_RAW_REQUEST = std::mem::zeroed();
        raw_request.version = 1;
        raw_request.resultsVersion = 1;
        raw_request.dnsQueryName = host_w.as_ptr() as windows_sys::core::PWSTR;
        raw_request.dnsQueryType = DNS_TYPE_A;
        raw_request.queryOptions = DNS_QUERY_STANDARD as u64;
        raw_request.queryCompletionCallback = Some(raw_completion);
        let raw_status = DnsQueryRaw(&raw mut raw_request, ptr::null_mut());
        eprintln!("DnsQueryRaw localhost status {raw_status}");
        if raw_status == 0 || raw_status == 997 {
            let mut spins = 0u32;
            while RAW_RESULT_PTR.load(std::sync::atomic::Ordering::SeqCst) == 0 && spins < 200 {
                std::thread::sleep(std::time::Duration::from_millis(10));
                spins += 1;
            }
            let result_ptr = RAW_RESULT_PTR.load(std::sync::atomic::Ordering::SeqCst);
            if result_ptr != 0 {
                let results = result_ptr as *const DNS_QUERY_RAW_RESULT;
                eprintln!(
                    "DnsQueryRaw completion query status {}",
                    (*results).queryStatus
                );
                DnsQueryRawResultFree(results);
            }
        }

        let mut cancel = DNS_QUERY_CANCEL { Reserved: [0; 32] };
        let cancel_status = DnsCancelQuery(&raw mut cancel);
        assert_ne!(cancel_status, 0);
        let raw_cancel_status = DnsCancelQueryRaw(ptr::null_mut());
        assert_ne!(raw_cancel_status, 0);

        let mut server_list_buf = vec![0u8; 2048];
        let mut server_list_len = server_list_buf.len() as u32;
        let config_status = DnsQueryConfig(
            DnsConfigDnsServerList,
            0,
            ptr::null(),
            ptr::null(),
            server_list_buf.as_mut_ptr().cast(),
            &mut server_list_len,
        );
        assert_eq!(
            config_status, 0,
            "DnsQueryConfig DnsServerList failed with {config_status}"
        );
        assert!(server_list_len >= 4);

        let mut small_buf = vec![0u8; 4];
        let mut small_len = small_buf.len() as u32;
        let small_status = DnsQueryConfig(
            DnsConfigDnsServerList,
            0,
            ptr::null(),
            ptr::null(),
            small_buf.as_mut_ptr().cast(),
            &mut small_len,
        );
        assert_ne!(small_status, 0);

        let mut context: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let acquire_status = DnsAcquireContextHandle_W(0, ptr::null(), &mut context);
        assert_eq!(acquire_status, 0);
        if !context.is_null() {
            DnsReleaseContextHandle(context);
        }
        let mut context_a: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let acquire_status_a = DnsAcquireContextHandle_A(0, ptr::null(), &mut context_a);
        assert_eq!(acquire_status_a, 0);
        if !context_a.is_null() {
            DnsReleaseContextHandle(context_a);
        }

        let bogus_name = nul_terminated("kikizake-nonexistent-test-node.invalid");
        let bogus_record = build_a_record(&bogus_name, 0x7f000001);
        let modify_status = DnsModifyRecordsInSet_A(
            &bogus_record,
            ptr::null(),
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        assert_ne!(modify_status, 0);
        let modify_status_w = DnsModifyRecordsInSet_W(
            ptr::null(),
            &bogus_record,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        assert_ne!(modify_status_w, 0);
        let modify_status_u = DnsModifyRecordsInSet_UTF8(
            &bogus_record,
            ptr::null(),
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        assert_ne!(modify_status_u, 0);
        let replace_status = DnsReplaceRecordSetA(
            &bogus_record,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        assert_ne!(replace_status, 0);
        let replace_status_w = DnsReplaceRecordSetW(
            &bogus_record,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        assert_ne!(replace_status_w, 0);
        let replace_status_u = DnsReplaceRecordSetUTF8(
            &bogus_record,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        assert_ne!(replace_status_u, 0);
    }
}

static BROWSE_CALLBACK_HITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static REGISTER_CALLBACK_HITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static RESOLVE_CALLBACK_HITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static MULTICAST_CALLBACK_HITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

unsafe extern "system" fn browse_callback(
    _status: u32,
    _context: *const core::ffi::c_void,
    _record: *const DNS_RECORDW,
) {
    BROWSE_CALLBACK_HITS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

unsafe extern "system" fn register_callback(
    _status: u32,
    _context: *const core::ffi::c_void,
    _instance: *const DNS_SERVICE_INSTANCE,
) {
    REGISTER_CALLBACK_HITS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

unsafe extern "system" fn resolve_callback(
    _status: u32,
    _context: *const core::ffi::c_void,
    _instance: *const DNS_SERVICE_INSTANCE,
) {
    RESOLVE_CALLBACK_HITS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

unsafe extern "system" fn multicast_callback(
    _context: *const core::ffi::c_void,
    _handle: *mut MDNS_QUERY_HANDLE,
    _record: *mut DNS_QUERY_RESULT,
) {
    MULTICAST_CALLBACK_HITS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}

#[test]
fn service_instances_browse_resolve_and_multicast_execute() {
    unsafe {
        let service_name = wide_string("kikizake-test._kikizake._tcp.local");
        let host_name = wide_string("kikizake-test-host.local");
        let ip4: u32 = 0x7f000001u32;
        let key = wide_string("key");
        let value = wide_string("value");
        let keys = [key.as_ptr()];
        let values = [value.as_ptr()];
        let instance = DnsServiceConstructInstance(
            service_name.as_ptr(),
            host_name.as_ptr(),
            &ip4,
            ptr::null(),
            8080,
            10,
            20,
            1,
            keys.as_ptr(),
            values.as_ptr(),
        );
        assert!(
            !instance.is_null(),
            "DnsServiceConstructInstance returned null"
        );
        assert!(!(*instance).pszInstanceName.is_null());
        assert_eq!((*instance).wPort, 8080);
        assert_eq!((*instance).wPriority, 10);
        assert_eq!((*instance).wWeight, 20);
        let copy = DnsServiceCopyInstance(instance);
        assert!(!copy.is_null());
        assert!((*copy).pszInstanceName != (*instance).pszInstanceName);
        DnsServiceFreeInstance(copy);

        let browse_query = wide_string("_services._dns-sd._udp.local");
        let mut browse_request = DNS_SERVICE_BROWSE_REQUEST {
            Version: 1,
            InterfaceIndex: 0,
            QueryName: browse_query.as_ptr(),
            Anonymous: DNS_SERVICE_BROWSE_REQUEST_0::default(),
            pQueryContext: ptr::null_mut(),
        };
        browse_request.Anonymous.pBrowseCallback = Some(browse_callback);
        let mut browse_cancel = DNS_SERVICE_CANCEL {
            reserved: ptr::null_mut(),
        };
        let browse_status = DnsServiceBrowse(&raw mut browse_request, &mut browse_cancel);
        eprintln!("DnsServiceBrowse status {browse_status}");
        if browse_status == 0 || browse_status == 997 {
            let cancel_status = DnsServiceBrowseCancel(&browse_cancel);
            eprintln!("DnsServiceBrowseCancel status {cancel_status}");
        }
        std::thread::sleep(std::time::Duration::from_millis(100));

        let mut register_request = DNS_SERVICE_REGISTER_REQUEST {
            Version: 1,
            InterfaceIndex: 0,
            pServiceInstance: instance,
            pRegisterCompletionCallback: Some(register_callback),
            pQueryContext: ptr::null_mut(),
            hCredentials: ptr::null_mut(),
            unicastEnabled: 0,
        };
        let mut register_cancel = DNS_SERVICE_CANCEL {
            reserved: ptr::null_mut(),
        };
        let register_status = DnsServiceRegister(&raw mut register_request, &mut register_cancel);
        eprintln!("DnsServiceRegister status {register_status}");
        std::thread::sleep(std::time::Duration::from_millis(300));
        if register_status == 0 {
            let mut deregister_cancel = DNS_SERVICE_CANCEL {
                reserved: ptr::null_mut(),
            };
            let deregister_status =
                DnsServiceDeRegister(&raw mut register_request, &mut deregister_cancel);
            eprintln!("DnsServiceDeRegister status {deregister_status}");
        } else if register_status == 997 {
            let cancel_status = DnsServiceRegisterCancel(&register_cancel);
            eprintln!("DnsServiceRegisterCancel status {cancel_status}");
        } else {
            let mut never_started_cancel = DNS_SERVICE_CANCEL {
                reserved: ptr::null_mut(),
            };
            let cancel_status = DnsServiceRegisterCancel(&never_started_cancel);
            eprintln!(
                "DnsServiceRegisterCancel on never-started registration status {cancel_status}"
            );
        }

        let resolve_query = wide_string("kikizake-test._kikizake._tcp.local");
        let mut resolve_request = DNS_SERVICE_RESOLVE_REQUEST {
            Version: 1,
            InterfaceIndex: 0,
            QueryName: resolve_query.as_ptr() as windows_sys::core::PWSTR,
            pResolveCompletionCallback: Some(resolve_callback),
            pQueryContext: ptr::null_mut(),
        };
        let mut resolve_cancel = DNS_SERVICE_CANCEL {
            reserved: ptr::null_mut(),
        };
        let resolve_status = DnsServiceResolve(&raw mut resolve_request, &mut resolve_cancel);
        eprintln!("DnsServiceResolve status {resolve_status}");
        std::thread::sleep(std::time::Duration::from_millis(200));
        if resolve_status == 0 || resolve_status == 997 {
            let cancel_status = DnsServiceResolveCancel(&resolve_cancel);
            eprintln!("DnsServiceResolveCancel status {cancel_status}");
        }

        let multicast_query = wide_string("kikizake-test-host.local");
        let mut mdns_request: MDNS_QUERY_REQUEST = std::mem::zeroed();
        mdns_request.Version = 1;
        mdns_request.Query = multicast_query.as_ptr();
        mdns_request.QueryType = DNS_TYPE_A;
        mdns_request.pQueryCallback = Some(multicast_callback);
        let mut mdns_handle_storage = vec![0u64; 256];
        let mdns_handle = mdns_handle_storage.as_mut_ptr().cast::<MDNS_QUERY_HANDLE>();
        let mdns_status = DnsStartMulticastQuery(&mdns_request, mdns_handle);
        eprintln!("DnsStartMulticastQuery status {mdns_status}");
        if mdns_status == 0 {
            std::thread::sleep(std::time::Duration::from_millis(200));
            let stop_status = DnsStopMulticastQuery(mdns_handle);
            eprintln!("DnsStopMulticastQuery status {stop_status}");
            assert_eq!(stop_status, 0);
        }

        std::thread::sleep(std::time::Duration::from_millis(500));
        eprintln!("before free instance");
        DnsServiceFreeInstance(instance);
        eprintln!("after free instance");

        let dnsapi_name = wide_string("dnsapi.dll");
        let dnsapi = windows_sys::Win32::System::LibraryLoader::LoadLibraryW(dnsapi_name.as_ptr());
        assert!(!dnsapi.is_null());
        let flat_name = std::ffi::CString::new("DnsIsFlatRecord").unwrap();
        let flat = windows_sys::Win32::System::LibraryLoader::GetProcAddress(
            dnsapi,
            flat_name.as_ptr().cast(),
        );
        assert!(flat.is_some(), "DnsIsFlatRecord missing from dnsapi");
        let is_flat: unsafe extern "system" fn(
            *const DNS_RECORDA,
            *const core::ffi::c_void,
            *mut u32,
            *const core::ffi::c_void,
        ) -> i32 = std::mem::transmute(flat.unwrap());
        let probe_name = nul_terminated("www.example.com");
        let probe_record = build_a_record(&probe_name, 0x7f000001);
        let mut flat_out = u32::MAX;
        #[cfg(target_pointer_width = "64")]
        let flat_result = is_flat(&probe_record, ptr::null(), &mut flat_out, ptr::null());
        #[cfg(target_pointer_width = "32")]
        let flat_result = is_flat(
            &probe_record,
            ptr::null(),
            ptr::null_mut(),
            (&raw mut flat_out).cast(),
        );
        assert_eq!(flat_result, 0);
        assert!(flat_out <= 1);
        eprintln!("DnsIsFlatRecord A record result {flat_result}");
    }
}

#[test]
fn proxy_connection_and_application_settings_execute() {
    unsafe {
        let url = wide_string("www.example.com");
        let mut proxy_info: DNS_PROXY_INFORMATION = std::mem::zeroed();
        proxy_info.version = 1;
        let mut default_proxy_info: DNS_PROXY_INFORMATION = std::mem::zeroed();
        default_proxy_info.version = 1;
        let proxy_status = DnsGetProxyInformation(
            url.as_ptr(),
            &mut proxy_info,
            &mut default_proxy_info,
            None,
            ptr::null(),
        );
        eprintln!("DnsGetProxyInformation status {proxy_status}");
        if !proxy_info.proxyName.is_null() {
            DnsFreeProxyName(proxy_info.proxyName);
        }
        if !default_proxy_info.proxyName.is_null() {
            DnsFreeProxyName(default_proxy_info.proxyName);
        }

        let mut name_list: DNS_CONNECTION_NAME_LIST = std::mem::zeroed();
        let name_list_status = DnsConnectionGetNameList(&mut name_list);
        assert_eq!(
            name_list_status, 0,
            "DnsConnectionGetNameList failed with {name_list_status}"
        );
        DnsConnectionFreeNameList(&mut name_list);

        let bogus_connection = wide_string("kikizake-nonexistent-connection");
        let mut conn_proxy: DNS_CONNECTION_PROXY_INFO = std::mem::zeroed();
        let get_proxy_status = DnsConnectionGetProxyInfo(
            bogus_connection.as_ptr(),
            DNS_CONNECTION_PROXY_TYPE_HTTP,
            &mut conn_proxy,
        );
        eprintln!("DnsConnectionGetProxyInfo status {get_proxy_status}");
        if get_proxy_status == 0 {
            DnsConnectionFreeProxyInfo(&mut conn_proxy);
        }

        let host_url = wide_string("https://www.example.com/");
        let mut proxy_ex: DNS_CONNECTION_PROXY_INFO_EX = std::mem::zeroed();
        let host_url_status = DnsConnectionGetProxyInfoForHostUrl(
            host_url.as_ptr(),
            ptr::null(),
            0,
            0,
            &mut proxy_ex,
        );
        eprintln!("DnsConnectionGetProxyInfoForHostUrl status {host_url_status}");
        if host_url_status == 0 {
            DnsConnectionFreeProxyInfoEx(&mut proxy_ex);
        }
        let mut proxy_ex2: DNS_CONNECTION_PROXY_INFO_EX = std::mem::zeroed();
        let host_url_ex_status = DnsConnectionGetProxyInfoForHostUrlEx(
            host_url.as_ptr(),
            ptr::null(),
            0,
            0,
            bogus_connection.as_ptr(),
            &mut proxy_ex2,
        );
        eprintln!("DnsConnectionGetProxyInfoForHostUrlEx status {host_url_ex_status}");
        if host_url_ex_status == 0 {
            DnsConnectionFreeProxyInfoEx(&mut proxy_ex2);
        }

        let mut proxy_list: DNS_CONNECTION_PROXY_LIST = std::mem::zeroed();
        let list_status = DnsConnectionGetProxyList(bogus_connection.as_ptr(), &mut proxy_list);
        eprintln!("DnsConnectionGetProxyList status {list_status}");
        if list_status == 0 {
            DnsConnectionFreeProxyList(&mut proxy_list);
        }

        let set_proxy_status = DnsConnectionSetProxyInfo(
            bogus_connection.as_ptr(),
            DNS_CONNECTION_PROXY_TYPE_HTTP,
            ptr::null(),
        );
        assert_ne!(set_proxy_status, 0);
        let delete_proxy_status =
            DnsConnectionDeleteProxyInfo(bogus_connection.as_ptr(), DNS_CONNECTION_PROXY_TYPE_HTTP);
        eprintln!("DnsConnectionDeleteProxyInfo status {delete_proxy_status}");

        let empty_policy_list = DNS_CONNECTION_POLICY_ENTRY_LIST {
            pPolicyEntries: ptr::null_mut(),
            nEntries: 0,
        };
        let set_policy_status =
            DnsConnectionSetPolicyEntries(DNS_CONNECTION_POLICY_TAG::default(), &empty_policy_list);
        eprintln!("DnsConnectionSetPolicyEntries status {set_policy_status}");
        let delete_policy_status =
            DnsConnectionDeletePolicyEntries(DNS_CONNECTION_POLICY_TAG::default());
        eprintln!("DnsConnectionDeletePolicyEntries status {delete_policy_status}");

        let empty_ifindex_list = DNS_CONNECTION_IFINDEX_LIST {
            pConnectionIfIndexEntries: ptr::null_mut(),
            nEntries: 0,
        };
        let ifindex_status = DnsConnectionUpdateIfIndexTable(&empty_ifindex_list);
        eprintln!("DnsConnectionUpdateIfIndexTable status {ifindex_status}");

        let mut server_count = 0u32;
        let mut servers: *mut DNS_CUSTOM_SERVER = ptr::null_mut();
        let mut settings: DNS_APPLICATION_SETTINGS = std::mem::zeroed();
        settings.Version = 1;
        let app_get_status =
            DnsGetApplicationSettings(&mut server_count, &mut servers, &mut settings);
        assert_eq!(
            app_get_status, 0,
            "DnsGetApplicationSettings failed with {app_get_status}"
        );
        eprintln!(
            "application settings: {server_count} custom servers flags {}",
            settings.Flags
        );
        if !servers.is_null() {
            DnsFreeCustomServers(&mut server_count, &mut servers);
        }

        let mut bad_settings: DNS_APPLICATION_SETTINGS = std::mem::zeroed();
        bad_settings.Version = 999;
        let app_set_status = DnsSetApplicationSettings(0, ptr::null(), &bad_settings);
        assert_ne!(app_set_status, 0);
    }
}
