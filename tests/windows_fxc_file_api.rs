//! Focused native contract checks for FXC file/blob helpers.

#![cfg(windows)]

use std::ffi::{CString, c_char, c_void};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

type HResult = i32;
type WChar = u16;
type Bool = i32;
const TRUE: Bool = 1;

static TEMP_FILE_ID: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct Id3dBlob {
    vtable: *const Id3dBlobVTable,
}

#[repr(C)]
struct Id3dBlobVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut Id3dBlob) -> u32,
    get_buffer_pointer: unsafe extern "system" fn(*mut Id3dBlob) -> *mut c_void,
    get_buffer_size: unsafe extern "system" fn(*mut Id3dBlob) -> usize,
}

struct BlobGuard(*mut Id3dBlob);

impl BlobGuard {
    fn from_raw(blob: *mut Id3dBlob) -> Self {
        Self(blob)
    }

    fn buffer_ptr(&self) -> *mut u8 {
        assert!(!self.0.is_null(), "FXC returned a null ID3DBlob");
        // SAFETY: a non-null ID3DBlob has the documented vtable and this guard owns it.
        unsafe { ((*(*self.0).vtable).get_buffer_pointer)(self.0).cast::<u8>() }
    }

    fn bytes(&self) -> &[u8] {
        assert!(!self.0.is_null(), "FXC returned a null ID3DBlob");
        // SAFETY: the documented vtable remains valid while this guard owns the blob.
        unsafe {
            let vtable = &*(*self.0).vtable;
            let len = (vtable.get_buffer_size)(self.0);
            if len == 0 {
                return &[];
            }
            let data = self.buffer_ptr();
            assert!(
                !data.is_null(),
                "ID3DBlob has a null buffer with nonzero size"
            );
            std::slice::from_raw_parts(data, len)
        }
    }
}

impl Drop for BlobGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this guard owns the returned COM interface and releases it exactly once.
            unsafe {
                ((*(*self.0).vtable).release)(self.0);
            }
        }
    }
}

type D3dCreateBlob = unsafe extern "system" fn(usize, *mut *mut Id3dBlob) -> HResult;
type D3dReadFileToBlob = unsafe extern "system" fn(*const WChar, *mut *mut Id3dBlob) -> HResult;
type D3dWriteBlobToFile = unsafe extern "system" fn(*mut Id3dBlob, *const WChar, Bool) -> HResult;

struct TempFixture(PathBuf);

impl TempFixture {
    fn create() -> io::Result<Self> {
        for _ in 0..64 {
            let id = TEMP_FILE_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("kikizake-fxc-file-{}-{id}.bin", std::process::id()));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    if let Err(error) = file.write_all(b"reserved temporary fixture") {
                        drop(file);
                        let _ = fs::remove_file(&path);
                        return Err(error);
                    }
                    return Ok(Self(path));
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not allocate a unique FXC fixture path",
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

struct CompilerLibrary(*mut c_void);

impl CompilerLibrary {
    fn load() -> Option<Self> {
        let dll: Vec<u16> = "d3dcompiler_47.dll".encode_utf16().chain(Some(0)).collect();
        // SAFETY: the UTF-16 name is nul-terminated and LoadLibraryW accepts it.
        let module = unsafe { LoadLibraryW(dll.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn symbol<T: Copy>(&self, name: &str) -> Option<T> {
        let name = CString::new(name).ok()?;
        // SAFETY: the module is live, and the requested symbol name is nul-terminated.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&address));
            // SAFETY: callers choose T to match the named Windows export's function signature.
            Some(unsafe { std::mem::transmute_copy(&address) })
        }
    }
}

impl Drop for CompilerLibrary {
    fn drop(&mut self) {
        // SAFETY: this handle came from LoadLibraryW and is released once.
        unsafe {
            FreeLibrary(self.0);
        }
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[test]
fn fxc_read_and_write_blob_file_helpers() {
    let Some(library) = CompilerLibrary::load() else {
        eprintln!("skipping FXC file API check: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(create_blob) = library.symbol::<D3dCreateBlob>("D3DCreateBlob") else {
        eprintln!("skipping FXC file API check: D3DCreateBlob export is unavailable");
        return;
    };
    let Some(read_file_to_blob) = library.symbol::<D3dReadFileToBlob>("D3DReadFileToBlob") else {
        eprintln!("skipping FXC file API check: D3DReadFileToBlob export is unavailable");
        return;
    };
    let Some(write_blob_to_file) = library.symbol::<D3dWriteBlobToFile>("D3DWriteBlobToFile")
    else {
        eprintln!("skipping FXC file API check: D3DWriteBlobToFile export is unavailable");
        return;
    };

    let fixture_bytes = [0x00, 0x17, 0x80, 0xff, 0x42];
    let mut raw_blob = ptr::null_mut();
    // SAFETY: the size is the fixture length and the output pointer is valid.
    let create_hr = unsafe { create_blob(fixture_bytes.len(), &mut raw_blob) };
    let blob = BlobGuard::from_raw(raw_blob);
    assert_eq!(create_hr, 0, "D3DCreateBlob should create the fixture blob");
    assert!(!blob.0.is_null(), "D3DCreateBlob returned a null blob");
    // SAFETY: the owned blob was allocated with the requested length.
    unsafe {
        ptr::copy_nonoverlapping(
            fixture_bytes.as_ptr(),
            blob.buffer_ptr(),
            fixture_bytes.len(),
        );
    }

    let temp_file = match TempFixture::create() {
        Ok(file) => file,
        Err(error) => panic!("create unique temp fixture file: {error}"),
    };
    let wide_path = temp_file.wide_path();

    // TRUE is the Windows BOOL value that permits replacing the reserved file.
    // SAFETY: blob and nul-terminated UTF-16 path are valid for the duration of the call.
    let write_hr = unsafe { write_blob_to_file(blob.0, wide_path.as_ptr(), TRUE) };
    assert_eq!(write_hr, 0, "D3DWriteBlobToFile should succeed");
    let written = match fs::read(&temp_file.0) {
        Ok(bytes) => bytes,
        Err(error) => panic!("read D3DWriteBlobToFile output: {error}"),
    };
    assert_eq!(
        written, fixture_bytes,
        "D3DWriteBlobToFile must preserve every fixture byte"
    );

    let mut raw_read_blob = ptr::null_mut();
    // SAFETY: the path is nul-terminated UTF-16 and the output pointer is valid.
    let read_hr = unsafe { read_file_to_blob(wide_path.as_ptr(), &mut raw_read_blob) };
    let read_blob = BlobGuard::from_raw(raw_read_blob);
    assert_eq!(read_hr, 0, "D3DReadFileToBlob should succeed");
    assert_eq!(
        read_blob.bytes(),
        fixture_bytes,
        "D3DReadFileToBlob must preserve every fixture byte"
    );
}
