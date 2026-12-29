// shared plumbing for the windows web services tests - the raw-c api is
// struct-heavy, these helpers keep the genuine executions readable.
#![cfg(windows)]
#![allow(dead_code)]

use windows_sys::Win32::Networking::WindowsWebServices::*;

// build a heap-backed utf8 xml string value - callers keep the bytes alive
pub unsafe fn xml_str(text: &str) -> WS_XML_STRING {
    WS_XML_STRING {
        length: text.len() as u32,
        bytes: text.as_ptr() as *mut u8,
        dictionary: std::ptr::null_mut(),
        id: 0,
    }
}

// utf8 text encoding tagged structure for writers
pub unsafe fn writer_text_encoding() -> WS_XML_WRITER_TEXT_ENCODING {
    WS_XML_WRITER_TEXT_ENCODING {
        encoding: WS_XML_WRITER_ENCODING {
            encodingType: WS_XML_WRITER_ENCODING_TYPE_TEXT,
        },
        charSet: WS_CHARSET_UTF8,
    }
}

// utf8 text encoding tagged structure for readers
pub unsafe fn reader_text_encoding() -> WS_XML_READER_TEXT_ENCODING {
    WS_XML_READER_TEXT_ENCODING {
        encoding: WS_XML_READER_ENCODING {
            encodingType: WS_XML_READER_ENCODING_TYPE_TEXT,
        },
        charSet: WS_CHARSET_UTF8,
    }
}

// buffer input tagged structure over caller memory
pub unsafe fn buffer_input(data: &[u8]) -> WS_XML_READER_BUFFER_INPUT {
    WS_XML_READER_BUFFER_INPUT {
        input: WS_XML_READER_INPUT {
            inputType: WS_XML_READER_INPUT_TYPE_BUFFER,
        },
        encodedData: data.as_ptr() as *mut core::ffi::c_void,
        encodedDataSize: data.len() as u32,
    }
}

// create a genuine heap sized for test workloads
pub unsafe fn create_heap() -> *mut WS_HEAP {
    let mut heap = std::ptr::null_mut();
    let hr = WsCreateHeap(1 << 20, 1 << 16, std::ptr::null(), 0, &mut heap, std::ptr::null_mut());
    assert_eq!(hr, 0, "WsCreateHeap failed {hr:#x}");
    heap as *mut WS_HEAP
}

// create the error object every api accepts
pub unsafe fn create_error() -> *mut WS_ERROR {
    let mut error = std::ptr::null_mut();
    let hr = WsCreateError(std::ptr::null(), 0, &mut error);
    assert_eq!(hr, 0, "WsCreateError failed {hr:#x}");
    error as *mut WS_ERROR
}

// read the machine-generated error string count - diagnostics observability
pub unsafe fn error_depth(error: *const WS_ERROR) -> u32 {
    let mut count = 0u32;
    let hr = WsGetErrorProperty(error, WS_ERROR_PROPERTY_STRING_COUNT, &mut count as *mut _ as *mut _, 4);
    if hr == 0 { count } else { 0 }
}
