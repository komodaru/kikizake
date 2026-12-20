//! Focused native checks for additional d3dcompiler_47.dll exports.
//!
//! D3DDisassemble10Effect accepts a live ID3D10Effect interface, not effect bytecode. Creating
//! that object requires the Effects runtime and a D3D10 device, so this compiler-only fixture
//! deliberately reports the export but defers invoking it instead of guessing an interface.

#![cfg(windows)]

use std::ffi::{CString, c_char, c_void};
use std::ptr;

type HResult = i32;

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// IID_ID3D12LibraryReflection from d3d12shader.h.
const IID_ID3D12_LIBRARY_REFLECTION: Guid = Guid {
    data1: 0x8e34_9d19,
    data2: 0x54db,
    data3: 0x4a56,
    data4: [0x9d, 0xc9, 0x11, 0x9d, 0x87, 0xbd, 0xb8, 0x04],
};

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
        // SAFETY: this guard owns a live ID3DBlob; its buffer remains valid for this borrow.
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

#[repr(C)]
struct LibraryReflection {
    vtable: *const LibraryReflectionVTable,
}

#[repr(C)]
struct LibraryReflectionVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut LibraryReflection) -> u32,
    get_desc: unsafe extern "system" fn(*mut LibraryReflection, *mut LibraryDesc) -> HResult,
    get_function_by_index: *const c_void,
}

// D3D12_LIBRARY_DESC from d3d12shader.h.
#[repr(C)]
struct LibraryDesc {
    creator: *const c_char,
    flags: u32,
    function_count: u32,
}

struct LibraryReflectionGuard(*mut LibraryReflection);

impl Drop for LibraryReflectionGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this guard owns the returned COM interface and releases it exactly once.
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

type D3DDisassembleRegion = unsafe extern "system" fn(
    *const c_void,
    usize,
    u32,
    *const c_char,
    usize,
    usize,
    *mut usize,
    *mut *mut Blob,
) -> HResult;

type D3DGetTraceInstructionOffsets = unsafe extern "system" fn(
    *const c_void,
    usize,
    u32,
    usize,
    usize,
    *mut usize,
    *mut usize,
) -> HResult;

type D3DReflectLibrary =
    unsafe extern "system" fn(*const c_void, usize, *const Guid, *mut *mut c_void) -> HResult;

type D3DDisassemble10Effect =
    unsafe extern "system" fn(*mut c_void, u32, *mut *mut Blob) -> HResult;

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

#[test]
fn fxc_trace_region_disassembly_and_library_reflection() {
    let Some(library) = CompilerLibrary::load() else {
        eprintln!("skipping FXC advanced API checks: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(compile) = library.symbol::<D3DCompile>("D3DCompile") else {
        eprintln!("skipping FXC advanced API checks: D3DCompile export is unavailable");
        return;
    };

    let trace_offsets =
        library.symbol::<D3DGetTraceInstructionOffsets>("D3DGetTraceInstructionOffsets");
    let disassemble_region = library.symbol::<D3DDisassembleRegion>("D3DDisassembleRegion");
    if trace_offsets.is_some() || disassemble_region.is_some() {
        // Simple valid DXBC fixture; assertions concern API success and useful output, not exact
        // compiler-generated bytecode or disassembly text.
        let shader = b"float4 main() : SV_Target { return float4(1.0, 0.0, 0.0, 1.0); }\n";
        let mut raw_shader = ptr::null_mut();
        let mut raw_errors = ptr::null_mut();
        // SAFETY: source/output pointers are valid; both returned blobs are guarded immediately.
        let hr = unsafe {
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
                &mut raw_shader,
                &mut raw_errors,
            )
        };
        let bytecode = BlobGuard(raw_shader);
        let _errors = BlobGuard(raw_errors);
        assert_eq!(hr, 0, "D3DCompile should accept the minimal pixel shader");
        let bytes = bytecode.bytes();
        assert!(bytes.len() >= 4, "compiled shader should contain bytecode");
        assert_eq!(
            &bytes[..4],
            b"DXBC",
            "compiled shader should be a DXBC container"
        );

        let mut first_instruction_offset = None;
        if let Some(get_offsets) = trace_offsets {
            // D3DGetTraceInstructionOffsets takes flags, a starting instruction index, a
            // requested instruction count, the SIZE_T offset array and total-count output.
            let mut offsets = [usize::MAX; 32];
            let mut total_instructions = 0_usize;
            // SAFETY: bytecode is live; the array has room for the requested 32 offsets and both
            // output pointers are writable.
            let offsets_hr = unsafe {
                get_offsets(
                    bytes.as_ptr().cast(),
                    bytes.len(),
                    0,
                    0,
                    offsets.len(),
                    offsets.as_mut_ptr(),
                    &mut total_instructions,
                )
            };
            assert_eq!(
                offsets_hr, 0,
                "D3DGetTraceInstructionOffsets should accept compiler-produced DXBC"
            );
            assert!(
                total_instructions > 0,
                "the compiled shader should have traceable instructions"
            );
            assert_ne!(
                offsets[0],
                usize::MAX,
                "the first requested trace instruction offset should be returned"
            );
            assert!(
                offsets[0] < bytes.len(),
                "the first trace offset should lie within the compiled shader"
            );
            first_instruction_offset = Some(offsets[0]);
        } else {
            eprintln!("D3DGetTraceInstructionOffsets export unavailable; skipping that check");
        }

        if let Some(disassemble) = disassemble_region {
            let start_offset = if let Some(offset) = first_instruction_offset {
                offset
            } else {
                // The documented byte offset is in the instruction stream. Without the trace
                // helper, zero is the beginning of that stream.
                0
            };
            let mut finish_offset = 0_usize;
            let mut raw_disassembly = ptr::null_mut();
            // SAFETY: the compiler-produced shader is live; start_offset is either the first
            // reported instruction byte offset or the documented stream start; outputs are valid.
            let disassemble_hr = unsafe {
                disassemble(
                    bytes.as_ptr().cast(),
                    bytes.len(),
                    0,
                    ptr::null(),
                    start_offset,
                    1,
                    &mut finish_offset,
                    &mut raw_disassembly,
                )
            };
            let disassembly = BlobGuard(raw_disassembly);
            assert_eq!(
                disassemble_hr, 0,
                "D3DDisassembleRegion should accept one compiler-produced instruction"
            );
            assert!(
                !disassembly.bytes().is_empty(),
                "region disassembly should produce text"
            );
            assert!(
                finish_offset > start_offset,
                "region disassembly should report a finish after its start"
            );
        } else {
            eprintln!("D3DDisassembleRegion export unavailable; skipping that check");
        }
    } else {
        eprintln!(
            "D3DDisassembleRegion and D3DGetTraceInstructionOffsets exports unavailable; \
             skipping shader-region checks"
        );
    }

    if let Some(reflect_library) = library.symbol::<D3DReflectLibrary>("D3DReflectLibrary") {
        // A single exported function is a stable library-profile fixture.
        let source = b"export float4 main(float4 color : COLOR) : SV_Target { return color; }\n";
        let mut raw_library = ptr::null_mut();
        let mut raw_errors = ptr::null_mut();
        // SAFETY: source/output pointers are valid; returned blobs are guarded immediately.
        let compile_hr = unsafe {
            compile(
                source.as_ptr().cast(),
                source.len(),
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null(),
                c"lib_5_0".as_ptr(),
                0,
                0,
                &mut raw_library,
                &mut raw_errors,
            )
        };
        let bytecode = BlobGuard(raw_library);
        let _errors = BlobGuard(raw_errors);
        assert_eq!(
            compile_hr, 0,
            "D3DCompile should accept the minimal lib_5_0 fixture"
        );
        assert!(
            !bytecode.bytes().is_empty(),
            "compiled library should contain bytecode"
        );

        let mut raw_reflection = ptr::null_mut();
        // SAFETY: the library bytecode is live and the IID is ID3D12LibraryReflection from
        // d3d12shader.h; the output interface is guarded below.
        let reflect_hr = unsafe {
            reflect_library(
                bytecode.bytes().as_ptr().cast(),
                bytecode.bytes().len(),
                &IID_ID3D12_LIBRARY_REFLECTION,
                &mut raw_reflection,
            )
        };
        let reflection = LibraryReflectionGuard(raw_reflection.cast());
        assert_eq!(
            reflect_hr, 0,
            "D3DReflectLibrary should reflect compiler-produced lib_5_0 bytecode"
        );
        assert!(
            !reflection.0.is_null(),
            "D3DReflectLibrary returned a null interface"
        );

        let mut desc = std::mem::MaybeUninit::<LibraryDesc>::uninit();
        // SAFETY: GetDesc is vtable slot 3 in ID3D12LibraryReflection per d3d12shader.h; the
        // descriptor has the matching C layout and is initialized on success.
        let desc_hr =
            unsafe { ((*(*reflection.0).vtable).get_desc)(reflection.0, desc.as_mut_ptr()) };
        assert_eq!(
            desc_hr, 0,
            "ID3D12LibraryReflection::GetDesc should succeed"
        );
        // SAFETY: successful GetDesc initialized the complete descriptor.
        let desc = unsafe { desc.assume_init() };
        assert_eq!(
            desc.function_count, 1,
            "fixture exports exactly one function"
        );
    } else {
        eprintln!("D3DReflectLibrary export unavailable; skipping library reflection check");
    }

    if library
        .symbol::<D3DDisassemble10Effect>("D3DDisassemble10Effect")
        .is_some()
    {
        eprintln!(
            "D3DDisassemble10Effect export is present, but its ID3D10Effect input requires a \
             live Effects-runtime object and D3D10 device; invocation is deferred rather than \
             passing guessed or unsupported fixture data"
        );
    } else {
        eprintln!("D3DDisassemble10Effect export unavailable; skipping that check");
    }
}
