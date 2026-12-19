//! Focused native contract checks for D3DGetDebugInfo in d3dcompiler_47.dll.

#![cfg(windows)]

use std::ffi::{CString, c_char, c_void};
use std::ptr;

type HResult = i32;

#[repr(C)]
struct Blob {
    vtable: *const BlobVTable,
}

#[repr(C)]
struct BlobVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut Blob) -> u32,
    get_buffer_pointer: unsafe extern "system" fn(*mut Blob) -> *mut c_void,
    get_buffer_size: unsafe extern "system" fn(*mut Blob) -> usize,
}

struct BlobGuard(*mut Blob);

impl BlobGuard {
    fn bytes(&self) -> &[u8] {
        assert!(!self.0.is_null(), "FXC returned a null blob");
        // SAFETY: this guard owns a live ID3DBlob, whose buffer remains valid for this borrow.
        unsafe {
            let vtable = &*(*self.0).vtable;
            let len = (vtable.get_buffer_size)(self.0);
            if len == 0 {
                return &[];
            }
            let data = (vtable.get_buffer_pointer)(self.0).cast::<u8>();
            assert!(!data.is_null(), "blob has a null buffer with nonzero size");
            std::slice::from_raw_parts(data, len)
        }
    }
}

impl Drop for BlobGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this guard owns the returned COM reference and releases it exactly once.
            unsafe { ((*(*self.0).vtable).release)(self.0) };
        }
    }
}

type D3DCompile = unsafe extern "system" fn(
    *const c_void,
    usize,
    *const c_char,
    *const c_void,
    *mut c_void,
    *const c_char,
    *const c_char,
    u32,
    u32,
    *mut *mut Blob,
    *mut *mut Blob,
) -> HResult;

// Declaration verified against d3dcompiler.h: HRESULT WINAPI D3DGetDebugInfo(
//     const void *data, SIZE_T data_size, ID3DBlob **blob);
type D3DGetDebugInfo = unsafe extern "system" fn(*const c_void, usize, *mut *mut Blob) -> HResult;

struct CompilerLibrary(*mut c_void);

impl CompilerLibrary {
    fn load() -> Option<Self> {
        let name: Vec<u16> = "d3dcompiler_47.dll".encode_utf16().chain(Some(0)).collect();
        // SAFETY: name is nul-terminated UTF-16 as required by LoadLibraryW.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn symbol<T: Copy>(&self, name: &str) -> Option<T> {
        let name = CString::new(name).ok()?;
        // SAFETY: the module is live and name is nul-terminated.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&address));
            // SAFETY: T is the declared signature for the requested Windows export.
            Some(unsafe { std::mem::transmute_copy(&address) })
        }
    }
}

impl Drop for CompilerLibrary {
    fn drop(&mut self) {
        // SAFETY: this handle came from LoadLibraryW and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

fn compile_shader(compile: D3DCompile, flags: u32) -> BlobGuard {
    let source = b"float4 main() : SV_Target { return float4(1.0, 0.0, 0.0, 1.0); }\n";
    let mut raw_bytecode = ptr::null_mut();
    let mut raw_errors = ptr::null_mut();
    // D3DCOMPILE_DEBUG and D3DCOMPILE_SKIP_OPTIMIZATION are 0x1 and 0x4 in d3dcompiler.h.
    // SAFETY: source has an explicit valid length and both output pointers are writable; returned
    // blobs are immediately wrapped, including the optional compiler diagnostics.
    let hr = unsafe {
        compile(
            source.as_ptr().cast(),
            source.len(),
            c"fxc_debug_info_fixture.hlsl".as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"ps_4_0".as_ptr(),
            flags,
            0,
            &mut raw_bytecode,
            &mut raw_errors,
        )
    };
    let bytecode = BlobGuard(raw_bytecode);
    let _errors = BlobGuard(raw_errors);
    assert!(hr >= 0, "D3DCompile failed: {hr:#x}");
    let bytes = bytecode.bytes();
    assert!(
        bytes.len() >= 4,
        "D3DCompile returned an empty shader container"
    );
    assert_eq!(
        &bytes[..4],
        b"DXBC",
        "D3DCompile should return a DXBC shader container"
    );
    bytecode
}

#[test]
fn d3dgetdebuginfo_returns_debug_blob_or_null_for_shader_without_debug_data() {
    let Some(library) = CompilerLibrary::load() else {
        eprintln!("skipping D3DGetDebugInfo check: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(compile) = library.symbol::<D3DCompile>("D3DCompile") else {
        eprintln!("skipping D3DGetDebugInfo check: D3DCompile export is unavailable");
        return;
    };
    let Some(get_debug_info) = library.symbol::<D3DGetDebugInfo>("D3DGetDebugInfo") else {
        eprintln!("skipping D3DGetDebugInfo check: export is unavailable");
        return;
    };

    // Documented D3DCOMPILE_DEBUG (0x1) | D3DCOMPILE_SKIP_OPTIMIZATION (0x4).
    let debug_shader = compile_shader(compile, 0x1 | 0x4);
    let debug_bytes = debug_shader.bytes();
    let mut raw_debug_info = ptr::null_mut();
    // SAFETY: debug_bytes are live, compiler-produced DXBC; the output is guarded immediately.
    let debug_hr = unsafe {
        get_debug_info(
            debug_bytes.as_ptr().cast(),
            debug_bytes.len(),
            &mut raw_debug_info,
        )
    };
    let debug_info = BlobGuard(raw_debug_info);
    if debug_hr >= 0 {
        assert!(
            !debug_info.bytes().is_empty(),
            "successful D3DGetDebugInfo should return nonempty debug data"
        );
        eprintln!("D3DGetDebugInfo extracted debug data from the flagged shader");
    } else {
        assert!(
            debug_info.0.is_null(),
            "failed D3DGetDebugInfo should leave its output null, got {debug_hr:#x}"
        );
        eprintln!(
            "the flagged shader contained no extractable debug data \
             (D3DGetDebugInfo returned {debug_hr:#x})"
        );
    }

    // A valid shader compiled without D3DCOMPILE_DEBUG is a no-debug-data fixture.
    let plain_shader = compile_shader(compile, 0);
    let plain_bytes = plain_shader.bytes();
    let mut raw_plain_debug_info = ptr::null_mut();
    // SAFETY: plain_bytes are live, compiler-produced DXBC and the output pointer is writable.
    let plain_hr = unsafe {
        get_debug_info(
            plain_bytes.as_ptr().cast(),
            plain_bytes.len(),
            &mut raw_plain_debug_info,
        )
    };
    let _unexpected_plain_info = BlobGuard(raw_plain_debug_info);
    assert!(
        plain_hr < 0,
        "D3DGetDebugInfo should fail for valid shader bytecode without debug data, got {plain_hr:#x}"
    );
    assert!(
        raw_plain_debug_info.is_null(),
        "D3DGetDebugInfo should leave its output null when no debug data is present"
    );
}
