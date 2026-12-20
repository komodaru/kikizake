//! Smoke tests for the legacy IDxcLibrary APIs declared in dxcapi.h.
//!
//! DXC is loaded dynamically so the test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.

#![cfg(windows)]

use std::{
    ffi::{OsStr, c_char, c_void},
    mem::transmute_copy,
    os::windows::ffi::OsStrExt,
    ptr,
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// CLSID_DxcLibrary and IID_IDxcLibrary from dxcapi.h.
// CLSID_DxcUtils is an alias of CLSID_DxcLibrary.
const CLSID_DXC_LIBRARY: Guid = Guid {
    data1: 0x6245_d6af,
    data2: 0x66e0,
    data3: 0x48fd,
    data4: [0x80, 0xb4, 0x4d, 0x27, 0x17, 0x96, 0x74, 0x8c],
};
const IID_IDXC_LIBRARY: Guid = Guid {
    data1: 0xe520_4dc7,
    data2: 0xd18c,
    data3: 0x4c3c,
    data4: [0xbd, 0xfb, 0x85, 0x16, 0x73, 0x98, 0x0f, 0xe7],
};

const DXC_CP_UTF8: u32 = 65001;
const DXC_CP_UTF16: u32 = 1200;

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // COM interfaces are released before the module is unloaded.
            unsafe {
                FreeLibrary(self.0);
            }
        }
    }
}

struct ComPtr(*mut c_void);

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let release: unsafe extern "system" fn(*mut c_void) -> u32 = method(self.0, 2);
                release(self.0);
            }
        }
    }
}

/// Keeps the stream's IStream identity explicit and releases it through
/// IUnknown::Release. The stream is declared after its source blob so it drops
/// first; DXC's stream also owns its COM reference to that blob.
struct Stream(ComPtr);

unsafe fn method<T: Copy>(this: *mut c_void, index: usize) -> T {
    let vtable = unsafe { *(this as *mut *mut *mut c_void) };
    unsafe { transmute_copy(&*vtable.add(index)) }
}

fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(Some(0)).collect()
}

fn assert_hresult(status: i32, operation: &str) {
    assert!(status >= 0, "{operation} failed: {status:#x}");
}

unsafe fn create_library(module: *mut c_void) -> ComPtr {
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    assert!(
        !export.is_null(),
        "dxcompiler.dll did not export DxcCreateInstance"
    );
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };
    let mut raw = ptr::null_mut();
    let status = unsafe { create_instance(&CLSID_DXC_LIBRARY, &IID_IDXC_LIBRARY, &mut raw) };
    let library = ComPtr(raw);
    assert_hresult(status, "DxcCreateInstance(IDxcLibrary)");
    assert!(
        !library.0.is_null(),
        "DxcCreateInstance returned a null IDxcLibrary"
    );
    library
}

unsafe fn create_blob_with_encoding_on_heap_copy(
    library: *mut c_void,
    bytes: &[u8],
    code_page: u32,
) -> ComPtr {
    // IDxcLibrary::CreateBlobWithEncodingOnHeapCopy is vtable slot 7:
    // IUnknown (0-2), SetMalloc (3), CreateBlobFromBlob (4),
    // CreateBlobFromFile (5), CreateBlobWithEncodingFromPinned (6).
    type CreateBlob =
        unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut *mut c_void) -> i32;
    let create: CreateBlob = unsafe { method(library, 7) };
    let mut raw = ptr::null_mut();
    let status = unsafe {
        create(
            library,
            bytes.as_ptr().cast(),
            bytes.len() as u32,
            code_page,
            &mut raw,
        )
    };
    let blob = ComPtr(raw);
    assert_hresult(status, "IDxcLibrary::CreateBlobWithEncodingOnHeapCopy");
    assert!(
        !blob.0.is_null(),
        "CreateBlobWithEncodingOnHeapCopy returned a null blob"
    );
    blob
}

unsafe fn assert_blob_contents(blob: *mut c_void, expected: &[u8]) {
    // IDxcBlob::GetBufferPointer/GetBufferSize are vtable slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_pointer: GetBufferPointer = unsafe { method(blob, 3) };
    let get_size: GetBufferSize = unsafe { method(blob, 4) };
    let pointer = unsafe { get_pointer(blob) };
    let size = unsafe { get_size(blob) };
    assert_eq!(size, expected.len(), "blob buffer size differs");
    assert!(!pointer.is_null(), "blob has a null buffer pointer");
    let actual = unsafe { std::slice::from_raw_parts(pointer.cast::<u8>(), size) };
    assert_eq!(actual, expected, "blob buffer bytes differ");
}

unsafe fn assert_encoding(blob: *mut c_void, expected_code_page: u32) {
    // IDxcBlobEncoding::GetEncoding follows IDxcBlob's two methods (slot 5).
    type GetEncoding = unsafe extern "system" fn(*mut c_void, *mut i32, *mut u32) -> i32;
    let get_encoding: GetEncoding = unsafe { method(blob, 5) };
    let mut known = 0;
    let mut code_page = 0;
    let status = unsafe { get_encoding(blob, &mut known, &mut code_page) };
    assert_hresult(status, "IDxcBlobEncoding::GetEncoding");
    assert_ne!(known, 0, "blob encoding was not reported as known");
    assert_eq!(code_page, expected_code_page);
}

fn utf16_bytes(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain(Some(0))
        .flat_map(u16::to_le_bytes)
        .collect()
}

#[test]
fn dxc_library_legacy_blob_include_and_stream_apis() {
    let dll_name = wide(OsStr::new("dxcompiler.dll"));
    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC library test: dxcompiler.dll is unavailable");
        return;
    }
    let _module = Library(module);
    let library = unsafe { create_library(module) };

    let text = "DXC library ✓";
    let mut utf8_fixture = text.as_bytes().to_vec();
    utf8_fixture.push(0);
    let utf8_blob =
        unsafe { create_blob_with_encoding_on_heap_copy(library.0, &utf8_fixture, DXC_CP_UTF8) };
    unsafe {
        assert_encoding(utf8_blob.0, DXC_CP_UTF8);
        assert_blob_contents(utf8_blob.0, &utf8_fixture);
    }

    // IDxcLibrary::CreateBlobFromBlob is vtable slot 4.
    type CreateBlobFromBlob =
        unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32, *mut *mut c_void) -> i32;
    let create_sub_blob: CreateBlobFromBlob = unsafe { method(library.0, 4) };
    let subtext = b"library";
    let offset = match utf8_fixture
        .windows(subtext.len())
        .position(|window| window == subtext)
    {
        Some(offset) => offset,
        None => panic!("UTF-8 fixture contains the sub-blob text"),
    };
    let mut sub_blob_raw = ptr::null_mut();
    let status = unsafe {
        create_sub_blob(
            library.0,
            utf8_blob.0,
            offset as u32,
            subtext.len() as u32,
            &mut sub_blob_raw,
        )
    };
    let sub_blob = ComPtr(sub_blob_raw);
    assert_hresult(status, "IDxcLibrary::CreateBlobFromBlob");
    assert!(
        !sub_blob.0.is_null(),
        "CreateBlobFromBlob returned a null blob"
    );
    unsafe { assert_blob_contents(sub_blob.0, subtext) };

    // IDxcLibrary::GetBlobAsWide is vtable slot 12. The returned encoding blob
    // uses UTF-16 and contains the terminating NUL from the input text.
    type GetBlobAsWide =
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32;
    let get_blob_as_wide: GetBlobAsWide = unsafe { method(library.0, 12) };
    let mut wide_blob_raw = ptr::null_mut();
    let status = unsafe { get_blob_as_wide(library.0, utf8_blob.0, &mut wide_blob_raw) };
    let wide_blob = ComPtr(wide_blob_raw);
    assert_hresult(status, "IDxcLibrary::GetBlobAsWide");
    assert!(!wide_blob.0.is_null(), "GetBlobAsWide returned a null blob");
    let expected_wide = utf16_bytes(text);
    unsafe {
        assert_encoding(wide_blob.0, DXC_CP_UTF16);
        assert_blob_contents(wide_blob.0, &expected_wide);
    }

    // Also exercise heap-copy creation with an explicitly UTF-16 fixture.
    let utf16_fixture = utf16_bytes(text);
    let utf16_blob =
        unsafe { create_blob_with_encoding_on_heap_copy(library.0, &utf16_fixture, DXC_CP_UTF16) };
    unsafe {
        assert_encoding(utf16_blob.0, DXC_CP_UTF16);
        assert_blob_contents(utf16_blob.0, &utf16_fixture);
    }

    // IDxcLibrary::CreateIncludeHandler is vtable slot 9; validate the
    // returned COM reference and release it with the other interfaces.
    type CreateIncludeHandler = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let create_include_handler: CreateIncludeHandler = unsafe { method(library.0, 9) };
    let mut handler_raw = ptr::null_mut();
    let status = unsafe { create_include_handler(library.0, &mut handler_raw) };
    let _include_handler = ComPtr(handler_raw);
    assert_hresult(status, "IDxcLibrary::CreateIncludeHandler");
    assert!(
        !_include_handler.0.is_null(),
        "CreateIncludeHandler returned a null handler"
    );

    // IDxcLibrary::CreateStreamFromBlobReadOnly is vtable slot 10. The IStream
    // Read method follows IUnknown at slot 3.
    type CreateStream =
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32;
    let create_stream: CreateStream = unsafe { method(library.0, 10) };
    let mut stream_raw = ptr::null_mut();
    let status = unsafe { create_stream(library.0, utf8_blob.0, &mut stream_raw) };
    let stream = Stream(ComPtr(stream_raw));
    assert_hresult(status, "IDxcLibrary::CreateStreamFromBlobReadOnly");
    assert!(
        !stream.0.0.is_null(),
        "CreateStreamFromBlobReadOnly returned null"
    );

    type Read = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut u32) -> i32;
    let read: Read = unsafe { method(stream.0.0, 3) };
    // Read the text payload rather than depending on whether the stream
    // exposes the blob's trailing string terminator.
    let mut stream_bytes = vec![0; text.len()];
    let mut bytes_read = 0;
    let status = unsafe {
        read(
            stream.0.0,
            stream_bytes.as_mut_ptr().cast(),
            stream_bytes.len() as u32,
            &mut bytes_read,
        )
    };
    assert_hresult(status, "IStream::Read");
    assert_eq!(bytes_read as usize, text.len());
    assert_eq!(stream_bytes, text.as_bytes());
}
