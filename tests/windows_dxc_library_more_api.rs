//! Focused coverage for additional legacy IDxcLibrary blob APIs.
//!
//! DXC is loaded dynamically so the test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.

#![cfg(windows)]

use std::{
    ffi::{OsStr, c_char, c_void},
    fs::{self, OpenOptions},
    io::Write,
    marker::PhantomData,
    mem::transmute_copy,
    os::windows::ffi::OsStrExt,
    path::PathBuf,
    ptr,
    sync::atomic::{AtomicUsize, Ordering},
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoGetMalloc(context: u32, allocator: *mut *mut c_void) -> i32;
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

static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

struct DxcModule(*mut c_void);

impl Drop for DxcModule {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // COM references are declared after this module and therefore
            // release before the DLL is unloaded.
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

/// Retains the borrow of the caller-owned bytes for the COM blob's lifetime.
struct PinnedBlob<'a> {
    com: ComPtr,
    _input: PhantomData<&'a [u8]>,
}

struct TempFixture(PathBuf);

impl TempFixture {
    fn create(contents: &[u8]) -> std::io::Result<Self> {
        for _ in 0..128 {
            let serial = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "kikizake-dxc-library-more-{}-{serial}.bin",
                std::process::id()
            ));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    let fixture = Self(path);
                    if let Err(error) = file.write_all(contents) {
                        drop(file);
                        drop(fixture);
                        return Err(error);
                    }
                    drop(file);
                    return Ok(fixture);
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "could not allocate a unique DXC fixture filename",
        ))
    }

    fn wide_path(&self) -> Vec<u16> {
        self.0.as_os_str().encode_wide().chain(Some(0)).collect()
    }
}

impl Drop for TempFixture {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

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

unsafe fn create_library(module: *mut c_void) -> Option<ComPtr> {
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        return None;
    }
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };
    let mut raw = ptr::null_mut();
    let status = unsafe { create_instance(&CLSID_DXC_LIBRARY, &IID_IDXC_LIBRARY, &mut raw) };
    let library = ComPtr(raw);
    assert_hresult(status, "DxcCreateInstance(IDxcLibrary)");
    assert!(
        !library.0.is_null(),
        "DxcCreateInstance returned a null IDxcLibrary"
    );
    Some(library)
}

unsafe fn create_blob_from_file(
    library: *mut c_void,
    path: *const u16,
    code_page: &mut u32,
) -> ComPtr {
    // IDxcLibrary::CreateBlobFromFile is vtable slot 5:
    // IUnknown (0-2), SetMalloc (3), CreateBlobFromBlob (4).
    type CreateBlobFromFile =
        unsafe extern "system" fn(*mut c_void, *const u16, *mut u32, *mut *mut c_void) -> i32;
    let create: CreateBlobFromFile = unsafe { method(library, 5) };
    let mut raw = ptr::null_mut();
    let status = unsafe { create(library, path, code_page, &mut raw) };
    let blob = ComPtr(raw);
    assert_hresult(status, "IDxcLibrary::CreateBlobFromFile");
    assert!(!blob.0.is_null(), "CreateBlobFromFile returned a null blob");
    blob
}

unsafe fn create_blob_with_encoding_from_pinned<'a>(
    library: *mut c_void,
    input: &'a [u8],
    code_page: u32,
) -> PinnedBlob<'a> {
    // IDxcLibrary::CreateBlobWithEncodingFromPinned is vtable slot 6.
    type CreateBlobWithEncodingFromPinned =
        unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut *mut c_void) -> i32;
    let create: CreateBlobWithEncodingFromPinned = unsafe { method(library, 6) };
    let mut raw = ptr::null_mut();
    let status = unsafe {
        create(
            library,
            input.as_ptr().cast(),
            input.len() as u32,
            code_page,
            &mut raw,
        )
    };
    let com = ComPtr(raw);
    assert_hresult(status, "IDxcLibrary::CreateBlobWithEncodingFromPinned");
    assert!(
        !com.0.is_null(),
        "CreateBlobWithEncodingFromPinned returned a null blob"
    );
    PinnedBlob {
        com,
        _input: PhantomData,
    }
}

unsafe fn get_blob_as_utf8(library: *mut c_void, input: *mut c_void) -> ComPtr {
    // IDxcLibrary::GetBlobAsUtf8 is vtable slot 11, after
    // CreateStreamFromBlobReadOnly at slot 10.
    type GetBlobAsUtf8 =
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32;
    let convert: GetBlobAsUtf8 = unsafe { method(library, 11) };
    let mut raw = ptr::null_mut();
    let status = unsafe { convert(library, input, &mut raw) };
    let blob = ComPtr(raw);
    assert_hresult(status, "IDxcLibrary::GetBlobAsUtf8");
    assert!(!blob.0.is_null(), "GetBlobAsUtf8 returned a null blob");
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
    // IDxcBlobEncoding::GetEncoding follows IDxcBlob's methods at slot 5.
    type GetEncoding = unsafe extern "system" fn(*mut c_void, *mut i32, *mut u32) -> i32;
    let get_encoding: GetEncoding = unsafe { method(blob, 5) };
    let mut known = 0;
    let mut code_page = 0;
    let status = unsafe { get_encoding(blob, &mut known, &mut code_page) };
    assert_hresult(status, "IDxcBlobEncoding::GetEncoding");
    assert_ne!(known, 0, "blob encoding was not reported as known");
    assert_eq!(code_page, expected_code_page);
}

unsafe fn create_blob_with_encoding_on_malloc(
    library: *mut c_void,
    allocator: *mut c_void,
    input: &[u8],
    code_page: u32,
) -> ComPtr {
    // IMalloc::Alloc is slot 3 and Free is slot 5.
    type Alloc = unsafe extern "system" fn(*mut c_void, usize) -> *mut c_void;
    type Free = unsafe extern "system" fn(*mut c_void, *mut c_void) -> *mut c_void;
    let alloc: Alloc = unsafe { method(allocator, 3) };
    let free: Free = unsafe { method(allocator, 5) };
    let memory = unsafe { alloc(allocator, input.len()) };
    assert!(!memory.is_null(), "IMalloc::Alloc returned null");
    unsafe {
        ptr::copy_nonoverlapping(input.as_ptr(), memory.cast::<u8>(), input.len());
    }

    // IDxcLibrary::CreateBlobWithEncodingOnMalloc is slot 8. On success, DXC
    // takes ownership of the caller-allocated memory and releases it through
    // the supplied IMalloc when the blob is destroyed.
    type CreateBlobWithEncodingOnMalloc = unsafe extern "system" fn(
        *mut c_void,
        *const c_void,
        *mut c_void,
        u32,
        u32,
        *mut *mut c_void,
    ) -> i32;
    let create: CreateBlobWithEncodingOnMalloc = unsafe { method(library, 8) };
    let mut raw = ptr::null_mut();
    let status = unsafe {
        create(
            library,
            memory,
            allocator,
            input.len() as u32,
            code_page,
            &mut raw,
        )
    };
    if status < 0 {
        unsafe {
            free(allocator, memory);
        }
    }
    let blob = ComPtr(raw);
    assert_hresult(status, "IDxcLibrary::CreateBlobWithEncodingOnMalloc");
    assert!(
        !blob.0.is_null(),
        "CreateBlobWithEncodingOnMalloc returned a null blob"
    );
    blob
}

#[test]
fn dxc_library_file_pinned_and_utf8_blob_apis() {
    let module = unsafe { LoadLibraryW(wide(OsStr::new("dxcompiler.dll")).as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC library test: dxcompiler.dll is unavailable");
        return;
    }
    let _module = DxcModule(module);
    let library = match unsafe { create_library(module) } {
        Some(library) => library,
        None => {
            eprintln!("skipping DXC library test: DxcCreateInstance is unavailable");
            return;
        }
    };

    // Exercise both allocator configuration and ownership transfer using the
    // system task allocator. The input memory is allocated through IMalloc.
    let mut allocator_raw = ptr::null_mut();
    let status = unsafe { CoGetMalloc(1, &mut allocator_raw) }; // MEMCTX_TASK
    let allocator = ComPtr(allocator_raw);
    assert_hresult(status, "CoGetMalloc(MEMCTX_TASK)");
    assert!(
        !allocator_raw.is_null(),
        "CoGetMalloc returned a null allocator"
    );
    type SetMalloc = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
    let set_malloc: SetMalloc = unsafe { method(library.0, 3) };
    let set_malloc_status = unsafe { set_malloc(library.0, allocator.0) };
    if set_malloc_status == 0x8000_4001u32 as i32 {
        eprintln!("IDxcLibrary::SetMalloc is not implemented by this DXC runtime");
    } else {
        assert_hresult(set_malloc_status, "IDxcLibrary::SetMalloc");
    }
    let on_malloc_bytes = b"allocator-owned UTF-8 blob";
    let on_malloc_blob = unsafe {
        create_blob_with_encoding_on_malloc(library.0, allocator.0, on_malloc_bytes, DXC_CP_UTF8)
    };
    unsafe {
        assert_encoding(on_malloc_blob.0, DXC_CP_UTF8);
        assert_blob_contents(on_malloc_blob.0, on_malloc_bytes);
    }

    let mut fixture_bytes = "DXC legacy library ✓\n".as_bytes().to_vec();
    fixture_bytes.push(0);
    let fixture = match TempFixture::create(&fixture_bytes) {
        Ok(fixture) => fixture,
        Err(error) => panic!("create temporary DXC fixture: {error}"),
    };
    let fixture_path = fixture.wide_path();
    let mut file_code_page = DXC_CP_UTF8;
    let file_blob =
        unsafe { create_blob_from_file(library.0, fixture_path.as_ptr(), &mut file_code_page) };
    assert_eq!(file_code_page, DXC_CP_UTF8);
    unsafe {
        assert_encoding(file_blob.0, DXC_CP_UTF8);
        assert_blob_contents(file_blob.0, &fixture_bytes);
    }

    // This input remains immutably borrowed for the entire pinned blob
    // lifetime. Check both its bytes and that DXC exposes the caller's storage.
    let pinned_bytes = "caller-owned pinned bytes ✓".as_bytes().to_vec();
    let pinned_blob =
        unsafe { create_blob_with_encoding_from_pinned(library.0, &pinned_bytes, DXC_CP_UTF8) };
    unsafe {
        assert_encoding(pinned_blob.com.0, DXC_CP_UTF8);
        assert_blob_contents(pinned_blob.com.0, &pinned_bytes);

        type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
        let get_pointer: GetBufferPointer = method(pinned_blob.com.0, 3);
        assert_eq!(
            get_pointer(pinned_blob.com.0).cast::<u8>(),
            pinned_bytes.as_ptr(),
            "pinned blob does not reference caller-owned storage"
        );
    }

    // Exercise the legacy IDxcLibrary conversion (not IDxcUtils' similarly
    // named method) with a UTF-8 encoded file blob.
    let utf8_blob = unsafe { get_blob_as_utf8(library.0, file_blob.0) };
    unsafe {
        assert_encoding(utf8_blob.0, DXC_CP_UTF8);
        assert_blob_contents(utf8_blob.0, &fixture_bytes);
    }
}
