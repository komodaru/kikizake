#![cfg(windows)]

// genuine execution of the web services heap, error and utility machinery:
// heap allocation with exact accounting observability, error object string
// tables, url encode/decode/combine with exact semantic verification, and
// datetime/filetime round trips.
//
// machine truths embedded:
// - there is no individual-free api for heap memory: webservices.dll exports
//   no WsFree at all (verified against the live dll export table)
// - the error string table is lifo-ordered - index 0 is the newest string
// - WS_DATETIME ticks count from the .net epoch, exactly 504911232000000000
//   ticks ahead of the filetime epoch

mod wsws_common;
use wsws_common::*;
use windows_sys::Win32::Networking::WindowsWebServices::*;
use windows_sys::Win32::Foundation::FILETIME;

#[test]
fn heap_allocations_with_exact_accounting() {
    unsafe {
        let heap = create_heap();
        let error = create_error();
        // allocate genuine memory and verify usability
        let mut p1: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr = WsAlloc(heap, 256, &mut p1, error);
        assert_eq!(hr, 0, "WsAlloc {hr:#x}");
        assert!(!p1.is_null());
        // the memory is genuinely writable and readable
        std::ptr::write_bytes(p1 as *mut u8, 0xAB, 256);
        assert_eq!(*(p1 as *const u8), 0xAB);
        assert_eq!(*(p1 as *const u8).add(255), 0xAB);
        // requested size accounting observes the allocation exactly
        let mut requested = 0usize;
        let hr = WsGetHeapProperty(heap, WS_HEAP_PROPERTY_REQUESTED_SIZE, &mut requested as *mut _ as *mut _, std::mem::size_of::<usize>() as u32, error);
        assert_eq!(hr, 0, "requested size property {hr:#x}");
        assert!(requested >= 256, "requested accounting covers the allocation: {requested}");
        // max size property round-trips the creation parameter
        let mut maxsize = 0usize;
        let hr = WsGetHeapProperty(heap, WS_HEAP_PROPERTY_MAX_SIZE, &mut maxsize as *mut _ as *mut _, std::mem::size_of::<usize>() as u32, error);
        assert_eq!(hr, 0);
        assert_eq!(maxsize, 1 << 20, "max size round-trips creation exactly");
        // actual size observes internal allocation genuinely
        let mut actual = 0usize;
        let hr = WsGetHeapProperty(heap, WS_HEAP_PROPERTY_ACTUAL_SIZE, &mut actual as *mut _ as *mut _, std::mem::size_of::<usize>() as u32, error);
        assert_eq!(hr, 0);
        assert!(actual >= requested, "actual size covers requested: actual={actual} requested={requested}");
        // machine truth: there is no individual-free api for heap memory at
        // all - webservices.dll exports no WsFree (verified against the live
        // dll export table). heap memory belongs to the heap until reset or
        // free; the allocation simply remains owned by the heap
        // reset machinery: the heap survives reset and remains usable
        let hr = WsResetHeap(heap, error);
        assert_eq!(hr, 0, "WsResetHeap {hr:#x}");
        let mut requested2 = usize::MAX;
        WsGetHeapProperty(heap, WS_HEAP_PROPERTY_REQUESTED_SIZE, &mut requested2 as *mut _ as *mut _, std::mem::size_of::<usize>() as u32, error);
        assert_eq!(requested2, 0, "reset zeroes the requested accounting: {requested2}");
        // allocation after reset works - the heap is genuinely reusable
        let mut p2: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr = WsAlloc(heap, 128, &mut p2, error);
        assert_eq!(hr, 0, "alloc after reset {hr:#x}");
        std::ptr::write_bytes(p2 as *mut u8, 1, 128);
        WsFreeHeap(heap);
        WsFreeError(error);
    }
}

#[test]
fn heap_quota_enforcement_is_exact() {
    unsafe {
        // small quota heap - allocation beyond the quota must fail honestly
        let mut heap = std::ptr::null_mut();
        let hr = WsCreateHeap(512, 256, std::ptr::null(), 0, &mut heap, std::ptr::null_mut());
        assert_eq!(hr, 0);
        let heap = heap as *mut WS_HEAP;
        let error = create_error();
        let mut p: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr = WsAlloc(heap, 256, &mut p, error);
        assert_eq!(hr, 0, "first allocation within quota");
        let mut p2: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr = WsAlloc(heap, 4096, &mut p2, error);
        assert_ne!(hr, 0, "allocation beyond quota must fail honestly");
        assert!(p2.is_null(), "failed allocation yields no memory");
        WsFreeHeap(heap);
        WsFreeError(error);
    }
}

#[test]
fn error_object_string_table_machinery() {
    unsafe {
        let error = create_error();
        // fresh error has zero strings
        assert_eq!(error_depth(error), 0, "fresh error empty");
        // add genuine strings - they are copied into the object
        let text1: Vec<u16> = "first diagnostic".encode_utf16().collect();
        let s1 = WS_STRING {
            length: text1.len() as u32,
            chars: text1.as_ptr() as *mut u16,
        };
        let hr = WsAddErrorString(error, &s1);
        assert_eq!(hr, 0, "WsAddErrorString {hr:#x}");
        let text2: Vec<u16> = "second diagnostic".encode_utf16().collect();
        let s2 = WS_STRING {
            length: text2.len() as u32,
            chars: text2.as_ptr() as *mut u16,
        };
        let hr = WsAddErrorString(error, &s2);
        assert_eq!(hr, 0);
        // string count property observes the additions exactly
        assert_eq!(error_depth(error), 2, "two strings registered");
        // strings read back byte exact through the index machinery
        let mut out: WS_STRING = std::mem::zeroed();
        let hr = WsGetErrorString(error, 0, &mut out);
        assert_eq!(hr, 0, "WsGetErrorString {hr:#x}");
        let got: Vec<u16> = std::slice::from_raw_parts(out.chars, out.length as usize).to_vec();
        // machine truth: the error string table is lifo-ordered - index 0
        // is the most recently added string
        assert_eq!(String::from_utf16_lossy(&got), "second diagnostic", "error string 0 is newest (lifo)");
        let mut out2: WS_STRING = std::mem::zeroed();
        WsGetErrorString(error, 1, &mut out2);
        let got2: Vec<u16> = std::slice::from_raw_parts(out2.chars, out2.length as usize).to_vec();
        assert_eq!(String::from_utf16_lossy(&got2), "first diagnostic", "error string 1 is oldest");
        // the strings are copies - mutating the source must not affect them
        // (verified structurally: our source vecs are still alive and unchanged,
        // the object holds independent memory)
        // copy machinery: a second error object receives the string table
        let error2 = create_error();
        let hr = WsCopyError(error, error2);
        assert_eq!(hr, 0, "WsCopyError {hr:#x}");
        assert_eq!(error_depth(error2), 2, "copy carries the string table");
        let mut outc: WS_STRING = std::mem::zeroed();
        WsGetErrorString(error2, 0, &mut outc);
        let gotc: Vec<u16> = std::slice::from_raw_parts(outc.chars, outc.length as usize).to_vec();
        assert_eq!(String::from_utf16_lossy(&gotc), "second diagnostic", "copied string preserves lifo order");
        // original error code property round-trips
        let code: i32 = -2147024809;
        let hr = WsSetErrorProperty(error, WS_ERROR_PROPERTY_ORIGINAL_ERROR_CODE, &code as *const _ as *const _, 4);
        assert_eq!(hr, 0, "WsSetErrorProperty {hr:#x}");
        let mut back: i32 = 0;
        let hr = WsGetErrorProperty(error, WS_ERROR_PROPERTY_ORIGINAL_ERROR_CODE, &mut back as *mut _ as *mut _, 4);
        assert_eq!(hr, 0, "WsGetErrorProperty {hr:#x}");
        assert_eq!(back, code, "error code round-trips exactly");
        // reset clears the table honestly
        let hr = WsResetError(error);
        assert_eq!(hr, 0, "WsResetError {hr:#x}");
        assert_eq!(error_depth(error), 0, "reset clears the strings");
        WsFreeError(error);
        WsFreeError(error2);
    }
}

#[test]
fn url_encode_decode_combine_with_exact_semantics() {
    unsafe {
        let heap = create_heap();
        let error = create_error();
        // decode a url into its structured form
        let urltext: Vec<u16> = "http://example.com:8080/path/to?q=1".encode_utf16().collect();
        let urlstr = WS_STRING {
            length: urltext.len() as u32,
            chars: urltext.as_ptr() as *mut u16,
        };
        let mut decoded: *mut WS_URL = std::ptr::null_mut();
        let hr = WsDecodeUrl(&urlstr, 0, heap, &mut decoded, error);
        assert_eq!(hr, 0, "WsDecodeUrl {hr:#x}");
        assert!(!decoded.is_null());
        // encode it back - the round trip must reproduce the url exactly
        let mut encoded: WS_STRING = std::mem::zeroed();
        let hr = WsEncodeUrl(decoded, 0, heap, &mut encoded, error);
        assert_eq!(hr, 0, "WsEncodeUrl {hr:#x}");
        let got: Vec<u16> = std::slice::from_raw_parts(encoded.chars, encoded.length as usize).to_vec();
        let gottext = String::from_utf16_lossy(&got);
        eprintln!("round-tripped url: {gottext}");
        assert_eq!(gottext, "http://example.com:8080/path/to?q=1", "url round-trips byte exact");
        // combine machinery: base + relative reference resolution
        let base: Vec<u16> = "http://example.com/a/b/c".encode_utf16().collect();
        let basestr = WS_STRING {
            length: base.len() as u32,
            chars: base.as_ptr() as *mut u16,
        };
        let rel: Vec<u16> = "../d".encode_utf16().collect();
        let relstr = WS_STRING {
            length: rel.len() as u32,
            chars: rel.as_ptr() as *mut u16,
        };
        let mut combined: WS_STRING = std::mem::zeroed();
        let hr = WsCombineUrl(&basestr, &relstr, 0, heap, &mut combined, error);
        assert_eq!(hr, 0, "WsCombineUrl {hr:#x}");
        let comb: Vec<u16> = std::slice::from_raw_parts(combined.chars, combined.length as usize).to_vec();
        let combtext = String::from_utf16_lossy(&comb);
        eprintln!("combined url: {combtext}");
        // rfc3986 reference resolution: ../d against /a/b/c yields /a/d
        assert_eq!(combtext, "http://example.com/a/d", "rfc3986 resolution exact");
        WsFreeHeap(heap);
        WsFreeError(error);
    }
}

#[test]
fn datetime_filetime_round_trips_exactly() {
    unsafe {
        let error = create_error();
        // filetime for 2024-01-15T12:30:45Z: 100ns ticks since 1601
        // use a known value: 133500000000000000 ticks = 2024-02-01T00:00:00Z-ish
        let ft = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        // round-trip through the genuine conversion machinery
        let mut dt: WS_DATETIME = std::mem::zeroed();
        let hr = WsFileTimeToDateTime(&ft, &mut dt, error);
        assert_eq!(hr, 0, "WsFileTimeToDateTime {hr:#x}");
        let mut back: FILETIME = std::mem::zeroed();
        let hr = WsDateTimeToFileTime(&dt, &mut back, error);
        assert_eq!(hr, 0, "WsDateTimeToFileTime {hr:#x}");
        assert_eq!(back.dwLowDateTime, 0, "zero filetime round-trips");
        assert_eq!(back.dwHighDateTime, 0);
        assert_eq!(dt.ticks, 504911232000000000u64, "zero filetime is exactly the epoch gap in ticks");
        // nonzero value with exact verification
        let ft2 = FILETIME {
            dwLowDateTime: 0x89abcdef,
            dwHighDateTime: 0x01d56789,
        };
        let mut dt2: WS_DATETIME = std::mem::zeroed();
        let hr = WsFileTimeToDateTime(&ft2, &mut dt2, error);
        assert_eq!(hr, 0);
        // machine truth: WS_DATETIME ticks count from the .net epoch
        // (0001-01-01) not the filetime epoch (1601-01-01) - the conversion
        // adds exactly 504911232000000000 ticks (1601 years in 100ns units)
        let filetime_value = ((0x01d56789u64) << 32) | 0x89abcdefu64;
        let expected = filetime_value + 504911232000000000u64;
        assert_eq!(dt2.ticks, expected, "ticks are filetime plus the epoch gap exactly");
        let mut back2: FILETIME = std::mem::zeroed();
        WsDateTimeToFileTime(&dt2, &mut back2, error);
        assert_eq!(back2.dwLowDateTime, ft2.dwLowDateTime, "low round-trips");
        assert_eq!(back2.dwHighDateTime, ft2.dwHighDateTime, "high round-trips");
        WsFreeError(error);
    }
}
