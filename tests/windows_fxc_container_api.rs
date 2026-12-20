//! Exercises FXC signature-blob and shader compression helpers.

#![cfg(windows)]

use std::{
    ffi::{CString, c_char, c_void},
    ptr,
};

type HResult = i32;
const D3D_BLOB_PRIVATE_DATA: u32 = 10;
const D3D_COMPRESS_SHADER_KEEP_ALL_PARTS: u32 = 1;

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
        // SAFETY: this guard owns a valid ID3DBlob and its buffer remains live until drop.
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
            // SAFETY: the guard owns the returned COM interface and releases it exactly once.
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

// Signatures and D3D_SHADER_DATA layout match the declarations in d3dcompiler.h.
type D3DGetInputAndOutputSignatureBlob =
    unsafe extern "system" fn(*const c_void, usize, *mut *mut Blob) -> HResult;
type D3DSetBlobPart = unsafe extern "system" fn(
    *const c_void,
    usize,
    u32,
    u32,
    *const c_void,
    usize,
    *mut *mut Blob,
) -> HResult;
type D3DGetBlobPart =
    unsafe extern "system" fn(*const c_void, usize, u32, u32, *mut *mut Blob) -> HResult;

#[repr(C)]
struct D3dShaderData {
    bytecode: *const c_void,
    bytecode_length: usize,
}

type D3DCompressShaders =
    unsafe extern "system" fn(u32, *mut D3dShaderData, u32, *mut *mut Blob) -> HResult;
type D3DDecompressShaders = unsafe extern "system" fn(
    *const c_void,
    usize,
    u32,
    u32,
    *mut u32,
    u32,
    *mut *mut Blob,
    *mut u32,
) -> HResult;

struct CompilerLibrary(*mut c_void);

impl CompilerLibrary {
    fn load() -> Option<Self> {
        let name: Vec<u16> = "d3dcompiler_47.dll".encode_utf16().chain(Some(0)).collect();
        // SAFETY: the DLL name is nul-terminated and LoadLibraryW accepts it.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn symbol<T: Copy>(&self, name: &str) -> Option<T> {
        let name = CString::new(name).ok()?;
        // SAFETY: the library is live and the export name is nul-terminated.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&address));
            // SAFETY: callers use the function-pointer type declared for this export.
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

fn assert_success(hr: HResult, operation: &str) {
    assert!(hr >= 0, "{operation} failed: {hr:#x}");
}

#[test]
fn fxc_signature_blob_and_shader_compression_helpers_round_trip() {
    let Some(library) = CompilerLibrary::load() else {
        eprintln!("skipping FXC container checks: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(compile) = library.symbol::<D3DCompile>("D3DCompile") else {
        eprintln!("skipping FXC container checks: D3DCompile export is unavailable");
        return;
    };
    let Some(get_signature) =
        library.symbol::<D3DGetInputAndOutputSignatureBlob>("D3DGetInputAndOutputSignatureBlob")
    else {
        eprintln!(
            "skipping FXC signature-blob checks: D3DGetInputAndOutputSignatureBlob export is unavailable"
        );
        return;
    };
    let Some(set_blob_part) = library.symbol::<D3DSetBlobPart>("D3DSetBlobPart") else {
        eprintln!("skipping FXC signature-blob checks: D3DSetBlobPart export is unavailable");
        return;
    };
    let Some(get_blob_part) = library.symbol::<D3DGetBlobPart>("D3DGetBlobPart") else {
        eprintln!("skipping FXC blob-part checks: D3DGetBlobPart export is unavailable");
        return;
    };

    let source =
        b"float4 main(float2 uv : TEXCOORD0) : SV_Target { return float4(uv, 0.0, 1.0); }\n";
    let mut compiled_raw = ptr::null_mut();
    let mut errors_raw = ptr::null_mut();
    // SAFETY: source has an explicit valid length; both output blobs are immediately guarded.
    let compile_hr = unsafe {
        compile(
            source.as_ptr().cast(),
            source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"ps_4_0".as_ptr(),
            0,
            0,
            &mut compiled_raw,
            &mut errors_raw,
        )
    };
    let compiled = BlobGuard(compiled_raw);
    let _errors = BlobGuard(errors_raw);
    assert_success(compile_hr, "D3DCompile");
    let bytecode = compiled.bytes();
    assert!(!bytecode.is_empty(), "compiled shader bytecode is empty");

    let mut signature_raw = ptr::null_mut();
    // SAFETY: bytecode is a live compiler-produced buffer and the output is guarded below.
    let signature_hr =
        unsafe { get_signature(bytecode.as_ptr().cast(), bytecode.len(), &mut signature_raw) };
    let signature = BlobGuard(signature_raw);
    assert_success(signature_hr, "D3DGetInputAndOutputSignatureBlob");
    let signature_bytes = signature.bytes();
    assert!(
        !signature_bytes.is_empty(),
        "input/output signature blob is empty"
    );

    // D3DSetBlobPart currently supports only D3D_BLOB_PRIVATE_DATA (the 11th enumerant).
    let private_data = b"kikizake FXC private-data round trip";
    let mut updated_raw = ptr::null_mut();
    // SAFETY: the source shader and private-data bytes are live; output is guarded immediately.
    let set_hr = unsafe {
        set_blob_part(
            bytecode.as_ptr().cast(),
            bytecode.len(),
            D3D_BLOB_PRIVATE_DATA,
            0,
            private_data.as_ptr().cast(),
            private_data.len(),
            &mut updated_raw,
        )
    };
    let updated = BlobGuard(updated_raw);
    assert_success(set_hr, "D3DSetBlobPart");
    let updated_bytecode = updated.bytes();
    assert!(
        !updated_bytecode.is_empty(),
        "updated shader bytecode is empty"
    );

    let mut private_data_raw = ptr::null_mut();
    // SAFETY: updated_bytecode is live FXC output and the returned blob is guarded below.
    let private_data_hr = unsafe {
        get_blob_part(
            updated_bytecode.as_ptr().cast(),
            updated_bytecode.len(),
            D3D_BLOB_PRIVATE_DATA,
            0,
            &mut private_data_raw,
        )
    };
    let private_data_result = BlobGuard(private_data_raw);
    assert_success(private_data_hr, "D3DGetBlobPart(D3D_BLOB_PRIVATE_DATA)");
    assert_eq!(
        private_data_result.bytes(),
        private_data,
        "D3DSetBlobPart should preserve private data through extraction"
    );

    let Some(compress) = library.symbol::<D3DCompressShaders>("D3DCompressShaders") else {
        eprintln!("D3DCompressShaders export unavailable; skipping compression round trip");
        return;
    };
    let Some(decompress) = library.symbol::<D3DDecompressShaders>("D3DDecompressShaders") else {
        eprintln!("D3DDecompressShaders export unavailable; skipping compression round trip");
        return;
    };

    let mut shader_data = D3dShaderData {
        bytecode: bytecode.as_ptr().cast(),
        bytecode_length: bytecode.len(),
    };
    let mut compressed_raw = ptr::null_mut();
    // D3D_COMPRESS_SHADER_KEEP_ALL_PARTS retains the full container; the shader descriptor points
    // to a live compiler-produced buffer.
    let compress_hr = unsafe {
        compress(
            1,
            &mut shader_data,
            D3D_COMPRESS_SHADER_KEEP_ALL_PARTS,
            &mut compressed_raw,
        )
    };
    let compressed = BlobGuard(compressed_raw);
    assert_success(compress_hr, "D3DCompressShaders");
    let compressed_bytes = compressed.bytes();
    assert!(
        !compressed_bytes.is_empty(),
        "compressed shader data is empty"
    );

    let mut decompressed_raw = [ptr::null_mut()];
    let mut total_shaders = u32::MAX;
    // SAFETY: the compressed buffer is live; the one-element output array matches uNumShaders=1.
    let decompress_hr = unsafe {
        decompress(
            compressed_bytes.as_ptr().cast(),
            compressed_bytes.len(),
            1,
            0,
            ptr::null_mut(),
            0,
            decompressed_raw.as_mut_ptr(),
            &mut total_shaders,
        )
    };
    let decompressed = BlobGuard(decompressed_raw[0]);
    assert_success(decompress_hr, "D3DDecompressShaders");
    assert_eq!(
        total_shaders, 1,
        "compressed data should contain one shader"
    );
    let decompressed_bytecode = decompressed.bytes();
    assert!(
        !decompressed_bytecode.is_empty(),
        "decompressed shader bytecode is empty"
    );

    let mut decompressed_signature_raw = ptr::null_mut();
    // SAFETY: decompressed_bytecode is a live blob returned by FXC and output is guarded below.
    let decompressed_signature_hr = unsafe {
        get_signature(
            decompressed_bytecode.as_ptr().cast(),
            decompressed_bytecode.len(),
            &mut decompressed_signature_raw,
        )
    };
    let decompressed_signature = BlobGuard(decompressed_signature_raw);
    assert_success(
        decompressed_signature_hr,
        "D3DGetInputAndOutputSignatureBlob after D3DDecompressShaders",
    );
    assert_eq!(
        decompressed_signature.bytes(),
        signature_bytes,
        "compression round trip should preserve the shader signatures"
    );
}
