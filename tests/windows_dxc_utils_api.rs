//! Smoke tests for IDxcUtils and its encoded/text blob interfaces.
//!
//! DXC is loaded dynamically so the test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.

#![cfg(windows)]

use std::{
    ffi::{c_char, c_void},
    marker::PhantomData,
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

// dxcapi.h: CLSID_DxcUtils is an alias of CLSID_DxcLibrary.
const CLSID_DXC_UTILS: Guid = Guid {
    data1: 0x6245_d6af,
    data2: 0x66e0,
    data3: 0x48fd,
    data4: [0x80, 0xb4, 0x4d, 0x27, 0x17, 0x96, 0x74, 0x8c],
};
const IID_IDXC_UTILS: Guid = Guid {
    data1: 0x4605_c4cb,
    data2: 0x2019,
    data3: 0x492a,
    data4: [0xad, 0xa4, 0x65, 0xf2, 0x0b, 0xb7, 0xd6, 0x7f],
};
const CLSID_DXC_COMPILER: Guid = Guid {
    data1: 0x73e2_2d93,
    data2: 0xe6ce,
    data3: 0x47f3,
    data4: [0xb5, 0xbf, 0xf0, 0x66, 0x4f, 0x39, 0xc1, 0xb0],
};
const IID_IDXC_COMPILER3: Guid = Guid {
    data1: 0x228b_4687,
    data2: 0x5a6a,
    data3: 0x4730,
    data4: [0x90, 0x0c, 0x97, 0x02, 0xb2, 0x20, 0x3f, 0x54],
};
const IID_IDXC_RESULT: Guid = Guid {
    data1: 0x5834_6cda,
    data2: 0xdde7,
    data3: 0x4497,
    data4: [0x94, 0x61, 0x6f, 0x87, 0xaf, 0x5e, 0x06, 0x59],
};
const IID_IDXC_BLOB: Guid = Guid {
    data1: 0x8ba5_fb08,
    data2: 0x5195,
    data3: 0x40e2,
    data4: [0xac, 0x58, 0x0d, 0x98, 0x9c, 0x3a, 0x01, 0x02],
};
const DXC_OUT_OBJECT: u32 = 1;
const DXC_PART_DXIL: u32 = u32::from_le_bytes(*b"DXIL");

const DXC_CP_UTF8: u32 = 65001;
const DXC_CP_UTF16: u32 = 1200;

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // COM interfaces are dropped before the module is unloaded.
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

/// A blob backed by caller-owned storage; the borrow enforces that storage
/// outlives the COM reference to it.
struct PinnedBlob<'a> {
    com: ComPtr,
    _input: PhantomData<&'a [u8]>,
}

unsafe fn method<T: Copy>(this: *mut c_void, index: usize) -> T {
    let vtable = unsafe { *(this as *mut *mut *mut c_void) };
    unsafe { transmute_copy(&*vtable.add(index)) }
}

fn wide(value: &str) -> Vec<u16> {
    std::ffi::OsStr::new(value)
        .encode_wide()
        .chain(Some(0))
        .collect()
}

fn assert_hresult(status: i32, operation: &str) {
    assert!(status >= 0, "{operation} failed: {status:#x}");
}

unsafe fn create_utils(module: *mut c_void) -> ComPtr {
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    assert!(!export.is_null(), "DxcCreateInstance export disappeared");
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };
    let mut raw = ptr::null_mut();
    let status = unsafe { create_instance(&CLSID_DXC_UTILS, &IID_IDXC_UTILS, &mut raw) };
    assert_hresult(status, "DxcCreateInstance(IDxcUtils)");
    assert!(
        !raw.is_null(),
        "DxcCreateInstance returned a null IDxcUtils"
    );
    ComPtr(raw)
}

unsafe fn create_blob(utils: *mut c_void, data: &[u8], code_page: u32) -> ComPtr {
    // IDxcUtils::CreateBlob is vtable slot 6 after IUnknown.
    type CreateBlob =
        unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut *mut c_void) -> i32;
    let create: CreateBlob = unsafe { method(utils, 6) };
    let mut raw = ptr::null_mut();
    let status = unsafe {
        create(
            utils,
            data.as_ptr().cast(),
            data.len() as u32,
            code_page,
            &mut raw,
        )
    };
    assert_hresult(status, "IDxcUtils::CreateBlob");
    assert!(!raw.is_null(), "CreateBlob returned a null blob");
    ComPtr(raw)
}

unsafe fn create_pinned_blob<'a>(
    utils: *mut c_void,
    data: &'a [u8],
    code_page: u32,
) -> PinnedBlob<'a> {
    // IDxcUtils::CreateBlobFromPinned is vtable slot 4 after IUnknown.
    type CreateBlobFromPinned =
        unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut *mut c_void) -> i32;
    let create: CreateBlobFromPinned = unsafe { method(utils, 4) };
    let mut raw = ptr::null_mut();
    let status = unsafe {
        create(
            utils,
            data.as_ptr().cast(),
            data.len() as u32,
            code_page,
            &mut raw,
        )
    };
    assert_hresult(status, "IDxcUtils::CreateBlobFromPinned");
    assert!(!raw.is_null(), "CreateBlobFromPinned returned a null blob");
    PinnedBlob {
        com: ComPtr(raw),
        _input: PhantomData,
    }
}

unsafe fn assert_encoding(blob: *mut c_void, expected_code_page: u32) {
    // IDxcBlobEncoding::GetEncoding follows the two IDxcBlob methods (slot 5).
    type GetEncoding = unsafe extern "system" fn(*mut c_void, *mut i32, *mut u32) -> i32;
    let get_encoding: GetEncoding = unsafe { method(blob, 5) };
    let mut known = 0;
    let mut code_page = 0;
    let status = unsafe { get_encoding(blob, &mut known, &mut code_page) };
    assert_hresult(status, "IDxcBlobEncoding::GetEncoding");
    assert_ne!(known, 0, "blob encoding was not reported as known");
    assert_eq!(code_page, expected_code_page);
}

unsafe fn assert_blob_contents(blob: *mut c_void, expected: &[u8]) {
    // IDxcBlob::GetBufferPointer/GetBufferSize are slots 3 and 4.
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

#[test]
fn dxc_utils_create_and_convert_encoded_blobs() {
    let dll_name: Vec<u16> = std::ffi::OsStr::new("dxcompiler.dll")
        .encode_wide()
        .chain(Some(0))
        .collect();
    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC utils test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC utils test: DxcCreateInstance export is unavailable");
        return;
    }

    let utils = unsafe { create_utils(module) };
    let text = "DXC utils ✓";
    let utf8 = text.as_bytes();

    let copied_blob = unsafe { create_blob(utils.0, utf8, DXC_CP_UTF8) };
    let mut copied_contents = utf8.to_vec();
    copied_contents.push(0);
    unsafe {
        assert_encoding(copied_blob.0, DXC_CP_UTF8);
        assert_blob_contents(copied_blob.0, &copied_contents);
    }

    // Declared before the pinned COM blob so it outlives that reference.
    let pinned_input = text.as_bytes().to_vec();
    let pinned_blob = unsafe { create_pinned_blob(utils.0, &pinned_input, DXC_CP_UTF8) };
    unsafe {
        assert_encoding(pinned_blob.com.0, DXC_CP_UTF8);
        assert_blob_contents(pinned_blob.com.0, &pinned_input);
    }

    // IDxcUtils::GetBlobAsUtf8 and GetBlobAsUtf16 are slots 10 and 11.
    type GetBlobAs = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32;
    let get_utf8: GetBlobAs = unsafe { method(utils.0, 10) };
    let get_utf16: GetBlobAs = unsafe { method(utils.0, 11) };

    let mut utf8_raw = ptr::null_mut();
    let status = unsafe { get_utf8(utils.0, copied_blob.0, &mut utf8_raw) };
    assert_hresult(status, "IDxcUtils::GetBlobAsUtf8");
    let utf8_blob = ComPtr(utf8_raw);
    assert!(!utf8_blob.0.is_null(), "GetBlobAsUtf8 returned a null blob");
    unsafe {
        assert_encoding(utf8_blob.0, DXC_CP_UTF8);
    }

    // IDxcBlobUtf8::GetStringPointer/GetStringLength are slots 6 and 7.
    type GetUtf8StringPointer = unsafe extern "system" fn(*mut c_void) -> *const c_char;
    type GetStringLength = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_utf8_string: GetUtf8StringPointer = unsafe { method(utf8_blob.0, 6) };
    let get_utf8_length: GetStringLength = unsafe { method(utf8_blob.0, 7) };
    let utf8_pointer = unsafe { get_utf8_string(utf8_blob.0) };
    let utf8_length = unsafe { get_utf8_length(utf8_blob.0) };
    assert!(!utf8_pointer.is_null(), "UTF-8 string pointer is null");
    assert_eq!(utf8_length, utf8.len(), "UTF-8 string length differs");
    let converted_utf8 =
        unsafe { std::slice::from_raw_parts(utf8_pointer.cast::<u8>(), utf8_length) };
    assert_eq!(converted_utf8, utf8, "GetBlobAsUtf8 text differs");
    unsafe { assert_blob_contents(utf8_blob.0, &copied_contents) };

    let mut utf16_raw = ptr::null_mut();
    let status = unsafe { get_utf16(utils.0, copied_blob.0, &mut utf16_raw) };
    assert_hresult(status, "IDxcUtils::GetBlobAsUtf16");
    let utf16_blob = ComPtr(utf16_raw);
    assert!(
        !utf16_blob.0.is_null(),
        "GetBlobAsUtf16 returned a null blob"
    );
    unsafe {
        assert_encoding(utf16_blob.0, DXC_CP_UTF16);
    }

    // IDxcBlobUtf16 has the same string accessor slots as IDxcBlobUtf8.
    type GetUtf16StringPointer = unsafe extern "system" fn(*mut c_void) -> *const u16;
    let get_utf16_string: GetUtf16StringPointer = unsafe { method(utf16_blob.0, 6) };
    let get_utf16_length: GetStringLength = unsafe { method(utf16_blob.0, 7) };
    let utf16_pointer = unsafe { get_utf16_string(utf16_blob.0) };
    let utf16_length = unsafe { get_utf16_length(utf16_blob.0) };
    assert!(!utf16_pointer.is_null(), "UTF-16 string pointer is null");
    let utf16_slice = unsafe { std::slice::from_raw_parts(utf16_pointer, utf16_length) };
    assert_eq!(
        String::from_utf16(utf16_slice).ok().as_deref(),
        Some(text),
        "GetBlobAsUtf16 returned invalid or different text"
    );
    let mut expected_utf16: Vec<u16> = text.encode_utf16().collect();
    expected_utf16.push(0);
    assert_eq!(utf16_length, expected_utf16.len() - 1);
    let expected_utf16_bytes = unsafe {
        std::slice::from_raw_parts(
            expected_utf16.as_ptr().cast::<u8>(),
            expected_utf16.len() * std::mem::size_of::<u16>(),
        )
    };
    unsafe {
        assert_blob_contents(utf16_blob.0, expected_utf16_bytes);
    }
}

#[repr(C)]
struct DxcBuffer {
    ptr: *const c_void,
    size: usize,
    encoding: u32,
}

#[test]
fn dxc_utils_create_read_only_stream_and_get_dxil_container_part() {
    let dll_name: Vec<u16> = std::ffi::OsStr::new("dxcompiler.dll")
        .encode_wide()
        .chain(Some(0))
        .collect();
    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC utils stream/container test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC utils stream/container test: DxcCreateInstance is unavailable");
        return;
    }
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };
    let utils = unsafe { create_utils(module) };

    // IDxcUtils::CreateReadOnlyStreamFromBlob is slot 8 (the preceding
    // IDxcUtils methods occupy slots 3 through 7 in dxcapi.h).
    type CreateReadOnlyStreamFromBlob =
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32;
    let create_stream: CreateReadOnlyStreamFromBlob = unsafe { method(utils.0, 8) };
    let stream_input = [0x00, 0x7f, 0x80, 0xff, 0x23, 0x00];
    let stream_blob = unsafe { create_blob(utils.0, &stream_input, 0) };
    let mut stream_raw = ptr::null_mut();
    assert_hresult(
        unsafe { create_stream(utils.0, stream_blob.0, &mut stream_raw) },
        "IDxcUtils::CreateReadOnlyStreamFromBlob",
    );
    let stream = ComPtr(stream_raw);
    assert!(
        !stream.0.is_null(),
        "CreateReadOnlyStreamFromBlob returned a null stream"
    );
    // The stream must retain the blob independently of this caller reference.
    drop(stream_blob);

    // IStream::Read is slot 3 after IUnknown. Its HRESULT may be S_FALSE for a
    // short read, so validate the byte count and contents as well.
    type Read = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut u32) -> i32;
    let read: Read = unsafe { method(stream.0, 3) };
    let mut stream_output = vec![0; stream_input.len()];
    let mut bytes_read = 0;
    let status = unsafe {
        read(
            stream.0,
            stream_output.as_mut_ptr().cast(),
            stream_output.len() as u32,
            &mut bytes_read,
        )
    };
    assert_hresult(status, "IStream::Read");
    assert_eq!(bytes_read as usize, stream_input.len());
    assert_eq!(stream_output, stream_input);

    // Compile a tiny shader so GetDxilContainerPart receives a valid,
    // compiler-produced DXIL container rather than a hand-built byte sequence.
    let compiler_raw = unsafe {
        let mut raw = ptr::null_mut();
        let status = create_instance(&CLSID_DXC_COMPILER, &IID_IDXC_COMPILER3, &mut raw);
        let compiler = ComPtr(raw);
        assert_hresult(status, "DxcCreateInstance(IDxcCompiler3)");
        assert!(
            !compiler.0.is_null(),
            "DxcCreateInstance returned null compiler"
        );
        compiler
    };
    let source = b"float4 main() : SV_Target { return float4(0.25, 0.5, 0.75, 1.0); }\n";
    let source_buffer = DxcBuffer {
        ptr: source.as_ptr().cast(),
        size: source.len(),
        encoding: 0,
    };
    let args = [wide("-E"), wide("main"), wide("-T"), wide("ps_6_0")];
    let arg_ptrs: Vec<*const u16> = args.iter().map(|arg| arg.as_ptr()).collect();

    // IDxcCompiler3::Compile is slot 3; this signature follows dxcapi.h.
    type Compile = unsafe extern "system" fn(
        *mut c_void,
        *const DxcBuffer,
        *const *const u16,
        u32,
        *mut c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    let compile: Compile = unsafe { method(compiler_raw.0, 3) };
    let mut result_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            compile(
                compiler_raw.0,
                &source_buffer,
                arg_ptrs.as_ptr(),
                arg_ptrs.len() as u32,
                ptr::null_mut(),
                &IID_IDXC_RESULT,
                &mut result_raw,
            )
        },
        "IDxcCompiler3::Compile",
    );
    let result = ComPtr(result_raw);
    assert!(!result.0.is_null(), "Compile returned a null result");

    // IDxcOperationResult::GetStatus is slot 3; IDxcResult::GetOutput is slot 7.
    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(result.0, 3) };
    let mut compile_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(result.0, &mut compile_status) },
        "IDxcOperationResult::GetStatus",
    );
    assert_eq!(compile_status, 0, "DXC compilation did not succeed");

    type GetOutput = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const Guid,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let get_output: GetOutput = unsafe { method(result.0, 7) };
    let mut object_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            get_output(
                result.0,
                DXC_OUT_OBJECT,
                &IID_IDXC_BLOB,
                &mut object_raw,
                ptr::null_mut(),
            )
        },
        "IDxcResult::GetOutput(DXC_OUT_OBJECT)",
    );
    let object = ComPtr(object_raw);
    assert!(!object.0.is_null(), "DXC returned a null object blob");

    // IDxcBlob buffer accessors are slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_pointer: GetBufferPointer = unsafe { method(object.0, 3) };
    let get_size: GetBufferSize = unsafe { method(object.0, 4) };
    let container_ptr = unsafe { get_pointer(object.0) };
    let container_size = unsafe { get_size(object.0) };
    assert!(!container_ptr.is_null(), "DXIL container has a null buffer");
    assert!(container_size > 0, "DXIL container is empty");
    let container = DxcBuffer {
        ptr: container_ptr,
        size: container_size,
        encoding: 0,
    };

    // IDxcUtils::GetDxilContainerPart is slot 12 in dxcapi.h:
    // HRESULT(const DxcBuffer*, UINT32, void**, UINT32*).
    type GetDxilContainerPart = unsafe extern "system" fn(
        *mut c_void,
        *const DxcBuffer,
        u32,
        *mut *mut c_void,
        *mut u32,
    ) -> i32;
    let get_part: GetDxilContainerPart = unsafe { method(utils.0, 12) };
    let mut part_ptr = ptr::null_mut();
    let mut part_size = 0;
    assert_hresult(
        unsafe {
            get_part(
                utils.0,
                &container,
                DXC_PART_DXIL,
                &mut part_ptr,
                &mut part_size,
            )
        },
        "IDxcUtils::GetDxilContainerPart(DXIL)",
    );
    assert!(
        !part_ptr.is_null(),
        "GetDxilContainerPart returned null data"
    );
    assert!(part_size > 0, "GetDxilContainerPart returned an empty part");
    let container_start = container_ptr as usize;
    let container_end = match container_start.checked_add(container_size) {
        Some(end) => end,
        None => panic!("DXIL container address range overflowed"),
    };
    let part_start = part_ptr as usize;
    let part_end = match part_start.checked_add(part_size as usize) {
        Some(end) => end,
        None => panic!("DXIL part address range overflowed"),
    };
    assert!(
        part_start >= container_start && part_end <= container_end,
        "GetDxilContainerPart data does not point inside the input container"
    );
}
