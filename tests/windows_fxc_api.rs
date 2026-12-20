//! Focused native contract checks for the FXC exports in d3dcompiler_47.dll.

#![cfg(windows)]

use std::ffi::{CString, c_char, c_void};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

type HResult = i32;
static TEMP_FILE_ID: AtomicUsize = AtomicUsize::new(0);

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
    fn from_raw(blob: *mut Blob) -> Self {
        Self(blob)
    }

    fn buffer_ptr(&self) -> *mut u8 {
        assert!(!self.0.is_null(), "FXC returned a null blob");
        // SAFETY: a non-null ID3DBlob has the documented vtable and this guard owns it.
        unsafe { ((*(*self.0).vtable).get_buffer_pointer)(self.0).cast::<u8>() }
    }

    fn bytes(&self) -> &[u8] {
        assert!(!self.0.is_null(), "FXC returned a null blob");
        // SAFETY: a non-null ID3DBlob has the documented vtable. The buffer pointer and size
        // remain valid while this guard owns the blob.
        unsafe {
            let vtable = &*(*self.0).vtable;
            let len = (vtable.get_buffer_size)(self.0);
            if len == 0 {
                return &[];
            }
            let data = self.buffer_ptr();
            assert!(!data.is_null(), "blob has a null buffer with nonzero size");
            std::slice::from_raw_parts(data, len)
        }
    }
}

impl Drop for BlobGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the guard owns the returned COM interface and releases it exactly once.
            unsafe {
                ((*(*self.0).vtable).release)(self.0);
            }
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

type D3DPreprocess = unsafe extern "system" fn(
    *const c_void,
    usize,
    *const c_char,
    *const c_void,
    *mut c_void,
    *mut *mut Blob,
    *mut *mut Blob,
) -> HResult;

type D3DCreateBlob = unsafe extern "system" fn(usize, *mut *mut Blob) -> HResult;
type D3DDisassemble =
    unsafe extern "system" fn(*const c_void, usize, u32, *const c_char, *mut *mut Blob) -> HResult;
type D3DCompile2 = unsafe extern "system" fn(
    *const c_void,
    usize,
    *const c_char,
    *const c_void,
    *mut c_void,
    *const c_char,
    *const c_char,
    u32,
    u32,
    u32,
    *const c_void,
    usize,
    *mut *mut Blob,
    *mut *mut Blob,
) -> HResult;
type D3DCompileFromFile = unsafe extern "system" fn(
    *const u16,
    *const c_void,
    *mut c_void,
    *const c_char,
    *const c_char,
    u32,
    u32,
    *mut *mut Blob,
    *mut *mut Blob,
) -> HResult;
type GetSignatureBlob = unsafe extern "system" fn(*const c_void, usize, *mut *mut Blob) -> HResult;
type D3DGetBlobPart =
    unsafe extern "system" fn(*const c_void, usize, u32, u32, *mut *mut Blob) -> HResult;
type D3DStripShader =
    unsafe extern "system" fn(*const c_void, usize, u32, *mut *mut Blob) -> HResult;

struct TempFixture(PathBuf);

impl TempFixture {
    fn create(contents: &[u8]) -> io::Result<Self> {
        for _ in 0..64 {
            let id = TEMP_FILE_ID.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("kikizake-fxc-{}-{id}.hlsl", std::process::id()));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    let write_result = file.write_all(contents);
                    drop(file);
                    if let Err(error) = write_result {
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
        // SAFETY: the module is live, and the requested symbol name is a nul-terminated string.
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
fn fxc_compile_preprocess_and_blob_helpers() {
    let Some(library) = CompilerLibrary::load() else {
        eprintln!("skipping FXC API checks: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(compile) = library.symbol::<D3DCompile>("D3DCompile") else {
        eprintln!("skipping FXC API checks: D3DCompile export is unavailable");
        return;
    };
    let Some(preprocess) = library.symbol::<D3DPreprocess>("D3DPreprocess") else {
        eprintln!("skipping FXC API checks: D3DPreprocess export is unavailable");
        return;
    };

    let shader = b"float4 main() : SV_Target { return float4(1.0, 0.0, 0.0, 1.0); }\n";
    let mut compiled = ptr::null_mut();
    let mut compile_errors = ptr::null_mut();
    // SAFETY: inputs are valid for their explicit lengths; output pointers are initialized and
    // all returned blobs are immediately placed in guards, including the optional error blob.
    let compile_hr = unsafe {
        compile(
            shader.as_ptr().cast(),
            shader.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"ps_4_0".as_ptr(),
            0,
            0,
            &mut compiled,
            &mut compile_errors,
        )
    };
    let compiled = BlobGuard::from_raw(compiled);
    let _compile_errors = BlobGuard::from_raw(compile_errors);
    assert_eq!(
        compile_hr, 0,
        "D3DCompile should accept the minimal pixel shader"
    );
    let bytecode = compiled.bytes();
    assert!(
        bytecode.len() >= 4,
        "compiled shader should have a nonempty container"
    );
    assert_eq!(
        &bytecode[..4],
        b"DXBC",
        "compiled shader should be a DXBC container"
    );

    if let Some(compile2) = library.symbol::<D3DCompile2>("D3DCompile2") {
        let mut compiled2 = ptr::null_mut();
        let mut compile2_errors = ptr::null_mut();
        // SAFETY: inputs and outputs are valid; both returned blobs are guarded below.
        let hr = unsafe {
            compile2(
                shader.as_ptr().cast(),
                shader.len(),
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                c"main".as_ptr(),
                c"ps_4_0".as_ptr(),
                0,
                0,
                0,
                ptr::null(),
                0,
                &mut compiled2,
                &mut compile2_errors,
            )
        };
        let compiled2 = BlobGuard::from_raw(compiled2);
        let _compile2_errors = BlobGuard::from_raw(compile2_errors);
        assert_eq!(hr, 0, "D3DCompile2 should accept the minimal pixel shader");
        assert!(
            !compiled2.bytes().is_empty(),
            "D3DCompile2 should return compiled bytecode"
        );
    } else {
        eprintln!("D3DCompile2 export unavailable; skipping that check");
    }

    if let Some(compile_from_file) = library.symbol::<D3DCompileFromFile>("D3DCompileFromFile") {
        let fixture = match TempFixture::create(shader) {
            Ok(fixture) => fixture,
            Err(error) => panic!("could not create temporary FXC source fixture: {error}"),
        };
        let path = fixture.wide_path();
        let mut file_compiled = ptr::null_mut();
        let mut file_errors = ptr::null_mut();
        // SAFETY: the fixture exists for the duration of this call, its path is nul-terminated,
        // and both returned blobs are guarded below.
        let hr = unsafe {
            compile_from_file(
                path.as_ptr(),
                ptr::null(),
                ptr::null_mut(),
                c"main".as_ptr(),
                c"ps_4_0".as_ptr(),
                0,
                0,
                &mut file_compiled,
                &mut file_errors,
            )
        };
        let file_compiled = BlobGuard::from_raw(file_compiled);
        let _file_errors = BlobGuard::from_raw(file_errors);
        assert_eq!(
            hr, 0,
            "D3DCompileFromFile should compile a temporary HLSL fixture"
        );
        assert!(
            !file_compiled.bytes().is_empty(),
            "D3DCompileFromFile should return compiled bytecode"
        );
    } else {
        eprintln!("D3DCompileFromFile export unavailable; skipping that check");
    }

    let vertex_shader = b"struct Input { float3 position : POSITION; };\
        float4 main(Input input) : SV_Position { return float4(input.position, 1.0); }\n";
    let mut vertex_bytecode = ptr::null_mut();
    let mut vertex_errors = ptr::null_mut();
    // SAFETY: source and output pointers are valid; returned blobs are guarded below.
    let vertex_hr = unsafe {
        compile(
            vertex_shader.as_ptr().cast(),
            vertex_shader.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"vs_4_0".as_ptr(),
            0,
            0,
            &mut vertex_bytecode,
            &mut vertex_errors,
        )
    };
    let vertex_bytecode = BlobGuard::from_raw(vertex_bytecode);
    let _vertex_errors = BlobGuard::from_raw(vertex_errors);
    assert_eq!(vertex_hr, 0, "the minimal vertex shader should compile");
    assert!(
        !vertex_bytecode.bytes().is_empty(),
        "the vertex shader should return bytecode"
    );

    for (name, export) in [
        (
            "D3DGetInputSignatureBlob",
            library.symbol::<GetSignatureBlob>("D3DGetInputSignatureBlob"),
        ),
        (
            "D3DGetOutputSignatureBlob",
            library.symbol::<GetSignatureBlob>("D3DGetOutputSignatureBlob"),
        ),
    ] {
        if let Some(get_signature) = export {
            let mut signature = ptr::null_mut();
            // SAFETY: the compiler-produced bytecode remains live and the returned blob is guarded.
            let hr = unsafe {
                get_signature(
                    vertex_bytecode.bytes().as_ptr().cast(),
                    vertex_bytecode.bytes().len(),
                    &mut signature,
                )
            };
            let signature = BlobGuard::from_raw(signature);
            assert_eq!(hr, 0, "{name} should extract a vertex shader signature");
            assert!(
                !signature.bytes().is_empty(),
                "{name} should return signature data"
            );
        } else {
            eprintln!("{name} export unavailable; skipping that check");
        }
    }

    if let Some(get_blob_part) = library.symbol::<D3DGetBlobPart>("D3DGetBlobPart") {
        for (part_name, part) in [("input", 0_u32), ("output", 1_u32)] {
            let mut blob_part = ptr::null_mut();
            // SAFETY: source bytecode is valid and the output blob is guarded below.
            let hr = unsafe {
                get_blob_part(
                    vertex_bytecode.bytes().as_ptr().cast(),
                    vertex_bytecode.bytes().len(),
                    part,
                    0,
                    &mut blob_part,
                )
            };
            let blob_part = BlobGuard::from_raw(blob_part);
            assert_eq!(
                hr, 0,
                "D3DGetBlobPart should extract the {part_name} signature"
            );
            assert!(
                !blob_part.bytes().is_empty(),
                "D3DGetBlobPart should return {part_name} signature data"
            );
        }
    } else {
        eprintln!("D3DGetBlobPart export unavailable; skipping that check");
    }

    let mut debug_bytecode = ptr::null_mut();
    let mut debug_errors = ptr::null_mut();
    // Compile a debug variant so D3DStripShader exercises the debug-data strip flag.
    // SAFETY: source and output pointers are valid; returned blobs are guarded below.
    let debug_hr = unsafe {
        compile(
            shader.as_ptr().cast(),
            shader.len(),
            c"fxc_debug_fixture.hlsl".as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"ps_4_0".as_ptr(),
            1 | (1 << 2),
            0,
            &mut debug_bytecode,
            &mut debug_errors,
        )
    };
    let debug_bytecode = BlobGuard::from_raw(debug_bytecode);
    let _debug_errors = BlobGuard::from_raw(debug_errors);
    assert_eq!(
        debug_hr, 0,
        "D3DCompile should accept debug-info compilation"
    );
    assert!(
        !debug_bytecode.bytes().is_empty(),
        "debug compilation should return bytecode"
    );

    if let Some(strip_shader) = library.symbol::<D3DStripShader>("D3DStripShader") {
        let mut stripped = ptr::null_mut();
        // D3DCOMPILER_STRIP_DEBUG_INFO is bit 0.
        // SAFETY: input is compiler-produced bytecode and the output blob is guarded below.
        let hr = unsafe {
            strip_shader(
                debug_bytecode.bytes().as_ptr().cast(),
                debug_bytecode.bytes().len(),
                1,
                &mut stripped,
            )
        };
        let stripped = BlobGuard::from_raw(stripped);
        assert_eq!(hr, 0, "D3DStripShader should strip debug information");
        assert!(
            !stripped.bytes().is_empty(),
            "stripped shader should retain bytecode"
        );
    } else {
        eprintln!("D3DStripShader export unavailable; skipping that check");
    }

    let source =
        b"#define SCALE 2.0\nfloat4 main() : SV_Target { return float4(SCALE, 0.0, 0.0, 1.0); }\n";
    let mut preprocessed = ptr::null_mut();
    let mut preprocess_errors = ptr::null_mut();
    // SAFETY: source and output pointers are valid; returned blobs are guarded below.
    let preprocess_hr = unsafe {
        preprocess(
            source.as_ptr().cast(),
            source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            &mut preprocessed,
            &mut preprocess_errors,
        )
    };
    let preprocessed = BlobGuard::from_raw(preprocessed);
    let _preprocess_errors = BlobGuard::from_raw(preprocess_errors);
    assert_eq!(
        preprocess_hr, 0,
        "D3DPreprocess should accept a simple macro"
    );
    let preprocessed_text = preprocessed.bytes();
    assert!(
        !preprocessed_text.is_empty(),
        "preprocessing should produce source text"
    );
    assert!(
        preprocessed_text
            .windows(b"2.0".len())
            .any(|window| window == b"2.0")
            && !preprocessed_text
                .windows(b"SCALE".len())
                .any(|window| window == b"SCALE"),
        "preprocessing should expand SCALE in the shader body: {}",
        String::from_utf8_lossy(preprocessed_text)
    );

    if let Some(create_blob) = library.symbol::<D3DCreateBlob>("D3DCreateBlob") {
        let mut created = ptr::null_mut();
        // SAFETY: output pointer is valid and the resulting blob is guarded below.
        let hr = unsafe { create_blob(16, &mut created) };
        let created = BlobGuard::from_raw(created);
        assert_eq!(hr, 0, "D3DCreateBlob should create a 16-byte blob");
        assert_eq!(created.bytes().len(), 16);
        let pattern = [0x5a_u8; 16];
        // SAFETY: the returned blob has 16 writable bytes and the source pattern has 16 bytes.
        unsafe {
            ptr::copy_nonoverlapping(pattern.as_ptr(), created.buffer_ptr(), 16);
        }
        assert_eq!(created.bytes(), pattern);
    } else {
        eprintln!("D3DCreateBlob export unavailable; skipping that helper check");
    }

    if let Some(disassemble) = library.symbol::<D3DDisassemble>("D3DDisassemble") {
        let mut disassembly = ptr::null_mut();
        // SAFETY: bytecode is a live compiler-produced blob and the output is guarded below.
        let hr = unsafe {
            disassemble(
                bytecode.as_ptr().cast(),
                bytecode.len(),
                0,
                ptr::null(),
                &mut disassembly,
            )
        };
        let disassembly = BlobGuard::from_raw(disassembly);
        assert_eq!(
            hr, 0,
            "D3DDisassemble should accept compiler-produced bytecode"
        );
        let text = disassembly.bytes();
        assert!(!text.is_empty(), "disassembly should produce text");
        assert!(
            text.windows(b"ps_4_0".len())
                .any(|window| window == b"ps_4_0"),
            "disassembly should identify the shader model"
        );
    } else {
        eprintln!("D3DDisassemble export unavailable; skipping that helper check");
    }
}
