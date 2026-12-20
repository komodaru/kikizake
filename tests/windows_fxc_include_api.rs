//! Exercises D3DCompile's ID3DInclude::Open/Close callbacks.

#![cfg(windows)]

use std::{
    ffi::{CStr, c_char, c_void},
    mem::transmute_copy,
    os::windows::ffi::OsStrExt,
    ptr,
    sync::atomic::{AtomicUsize, Ordering},
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[repr(C)]
struct IncludeVtable {
    open: unsafe extern "system" fn(
        *mut IncludeHandler,
        u32,
        *const c_char,
        *const c_void,
        *mut *const c_void,
        *mut u32,
    ) -> i32,
    close: unsafe extern "system" fn(*mut IncludeHandler, *const c_void) -> i32,
}

#[repr(C)]
struct IncludeHandler {
    vtable: *const IncludeVtable,
}

static INCLUDED_SOURCE: &[u8] = b"static const float4 INCLUDED_COLOR = float4(0, 1, 0, 1);\n";
static CLOSE_CALLS: AtomicUsize = AtomicUsize::new(0);

unsafe extern "system" fn include_open(
    _this: *mut IncludeHandler,
    _include_type: u32,
    file_name: *const c_char,
    _parent_data: *const c_void,
    output_data: *mut *const c_void,
    output_bytes: *mut u32,
) -> i32 {
    if file_name.is_null() || output_data.is_null() || output_bytes.is_null() {
        return 0x8000_4003u32 as i32; // E_POINTER
    }
    let requested = unsafe { CStr::from_ptr(file_name) }.to_bytes();
    if requested != b"included.h" {
        return 0x8000_4005u32 as i32; // E_FAIL
    }
    unsafe {
        *output_data = INCLUDED_SOURCE.as_ptr().cast();
        *output_bytes = INCLUDED_SOURCE.len() as u32;
    }
    0
}

unsafe extern "system" fn include_close(_this: *mut IncludeHandler, data: *const c_void) -> i32 {
    if data != INCLUDED_SOURCE.as_ptr().cast() {
        return 0x8000_4005u32 as i32; // E_FAIL
    }
    CLOSE_CALLS.fetch_add(1, Ordering::SeqCst);
    0
}

static INCLUDE_VTABLE: IncludeVtable = IncludeVtable {
    open: include_open,
    close: include_close,
};

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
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
                let vtable = *(self.0 as *mut *mut *mut c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute_copy(&*vtable.add(2));
                release(self.0);
            }
        }
    }
}

fn wide(value: &str) -> Vec<u16> {
    std::ffi::OsStr::new(value)
        .encode_wide()
        .chain(Some(0))
        .collect()
}

#[test]
fn fxc_compile_invokes_id3dinclude_open_and_close() {
    CLOSE_CALLS.store(0, Ordering::SeqCst);
    let module = unsafe { LoadLibraryW(wide("d3dcompiler_47.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping FXC include test: d3dcompiler_47.dll is unavailable");
        return;
    }
    let _library = Library(module);
    let export = unsafe { GetProcAddress(module, b"D3DCompile\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping FXC include test: D3DCompile export is unavailable");
        return;
    }

    type D3DCompile = unsafe extern "system" fn(
        *const c_void,
        usize,
        *const c_char,
        *const c_void,
        *mut IncludeHandler,
        *const c_char,
        *const c_char,
        u32,
        u32,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let compile: D3DCompile = unsafe { transmute_copy(&export) };
    let source = b"#include \"included.h\"\nfloat4 main() : SV_Target { return INCLUDED_COLOR; }\n";
    let entry = b"main\0";
    let target = b"ps_4_0\0";
    let mut include_handler = IncludeHandler {
        vtable: &INCLUDE_VTABLE,
    };
    let mut code_raw = ptr::null_mut();
    let mut errors_raw = ptr::null_mut();
    let status = unsafe {
        compile(
            source.as_ptr().cast(),
            source.len(),
            ptr::null(),
            ptr::null(),
            &mut include_handler,
            entry.as_ptr().cast(),
            target.as_ptr().cast(),
            0,
            0,
            &mut code_raw,
            &mut errors_raw,
        )
    };
    let _code = ComPtr(code_raw);
    let _errors = ComPtr(errors_raw);
    assert!(
        status >= 0,
        "D3DCompile with the custom include handler failed: {status:#x}"
    );
    assert!(!code_raw.is_null(), "D3DCompile returned no bytecode");
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let vtable = unsafe { *(code_raw as *mut *mut *mut c_void) };
    let get_buffer_pointer: GetBufferPointer = unsafe { transmute_copy(&*vtable.add(3)) };
    let get_buffer_size: GetBufferSize = unsafe { transmute_copy(&*vtable.add(4)) };
    assert!(
        !unsafe { get_buffer_pointer(code_raw) }.is_null(),
        "compiled bytecode has a null data pointer"
    );
    assert!(
        unsafe { get_buffer_size(code_raw) } > 0,
        "compiled bytecode is empty"
    );
    assert_eq!(
        CLOSE_CALLS.load(Ordering::SeqCst),
        1,
        "D3DCompile did not call ID3DInclude::Close exactly once"
    );
}
