//! Exercises the stable DXC container reflection and builder COM APIs.
//!
//! DXC is loaded dynamically so this test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.

#![cfg(windows)]

use std::{
    ffi::{c_char, c_void},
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

// GUIDs and vtable layouts are from the bundled dxcapi.h.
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
const CLSID_DXC_CONTAINER_REFLECTION: Guid = Guid {
    data1: 0xb9f5_4489,
    data2: 0x55b8,
    data3: 0x400c,
    data4: [0xba, 0x3a, 0x16, 0x75, 0xe4, 0x72, 0x8b, 0x91],
};
const IID_IDXC_CONTAINER_REFLECTION: Guid = Guid {
    data1: 0xd2c2_1b26,
    data2: 0x8350,
    data3: 0x4bdc,
    data4: [0x97, 0x6a, 0x33, 0x1c, 0xe6, 0xf4, 0xc5, 0x4c],
};
const CLSID_DXC_CONTAINER_BUILDER: Guid = Guid {
    data1: 0x9413_4294,
    data2: 0x411f,
    data3: 0x4574,
    data4: [0xb4, 0xd0, 0x87, 0x41, 0xe2, 0x52, 0x40, 0xd2],
};
const IID_IDXC_CONTAINER_BUILDER: Guid = Guid {
    data1: 0x334b_1f50,
    data2: 0x2292,
    data3: 0x4b35,
    data4: [0x99, 0xa1, 0x25, 0x58, 0x8d, 0x8c, 0x17, 0xfe],
};

const DXC_OUT_OBJECT: u32 = 1;
const DXC_PART_DXIL: u32 = u32::from_le_bytes(*b"DXIL");
// Header-defined opaque private-data part; arbitrary unknown FourCCs are not
// accepted by the installed DXC container builder.
const DXC_PART_PRIVATE_DATA: u32 = u32::from_le_bytes(*b"PRIV");

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // Every COM interface is declared after the library and drops first.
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

#[repr(C)]
struct DxcBuffer {
    ptr: *const c_void,
    size: u64,
    encoding: u32,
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

unsafe fn create_com_instance(
    create: unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32,
    class_id: &Guid,
    interface_id: &Guid,
) -> ComPtr {
    let mut raw = ptr::null_mut();
    let status = unsafe { create(class_id, interface_id, &mut raw) };
    let interface = ComPtr(raw);
    assert_hresult(status, "DxcCreateInstance");
    assert!(
        !raw.is_null(),
        "DxcCreateInstance returned a null interface"
    );
    interface
}

unsafe fn assert_container_blob(blob: *mut c_void, context: &str) {
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_buffer_pointer: GetBufferPointer = unsafe { method(blob, 3) };
    let get_buffer_size: GetBufferSize = unsafe { method(blob, 4) };
    let pointer = unsafe { get_buffer_pointer(blob) };
    let size = unsafe { get_buffer_size(blob) };
    assert!(size >= 4, "{context} is too small to be a DXIL container");
    assert!(!pointer.is_null(), "{context} has a null data pointer");
    let magic = unsafe { std::slice::from_raw_parts(pointer.cast::<u8>(), 4) };
    assert_eq!(
        magic, b"DXBC",
        "{context} does not have a DXIL container header"
    );
}

unsafe fn serialize_builder(builder: *mut c_void) -> ComPtr {
    // IDxcContainerBuilder::SerializeContainer is slot 6; its operation result
    // returns the output IDxcBlob through IDxcOperationResult::GetResult (slot 4).
    type SerializeContainer = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let serialize: SerializeContainer = unsafe { method(builder, 6) };
    let mut operation_raw = ptr::null_mut();
    let serialize_status = unsafe { serialize(builder, &mut operation_raw) };
    let operation = ComPtr(operation_raw);
    assert_hresult(serialize_status, "IDxcContainerBuilder::SerializeContainer");
    assert!(!operation_raw.is_null(), "SerializeContainer returned null");

    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(operation.0, 3) };
    let mut operation_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(operation.0, &mut operation_status) },
        "serialized IDxcOperationResult::GetStatus",
    );
    assert_eq!(
        operation_status, 0,
        "container serialization did not succeed"
    );

    type GetResult = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let get_result: GetResult = unsafe { method(operation.0, 4) };
    let mut container_raw = ptr::null_mut();
    let get_result_status = unsafe { get_result(operation.0, &mut container_raw) };
    let container = ComPtr(container_raw);
    assert_hresult(get_result_status, "IDxcOperationResult::GetResult");
    assert!(
        !container_raw.is_null(),
        "serialization returned no container"
    );
    unsafe { assert_container_blob(container.0, "serialized container") };
    container
}

#[test]
fn dxc_container_reflection_and_builder_round_trip() {
    let dll_name = wide("dxcompiler.dll");
    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC container test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC container test: DxcCreateInstance export is unavailable");
        return;
    }
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance_fn: DxcCreateInstance = unsafe { transmute_copy(&export) };

    let compiler = unsafe {
        create_com_instance(create_instance_fn, &CLSID_DXC_COMPILER, &IID_IDXC_COMPILER3)
    };
    let source = b"float4 main() : SV_Target { return float4(0.25, 0.5, 0.75, 1.0); }\n";
    let buffer = DxcBuffer {
        ptr: source.as_ptr().cast(),
        size: source.len() as u64,
        encoding: 0, // DXC_CP_UTF8
    };
    let args = [wide("-E"), wide("main"), wide("-T"), wide("ps_6_0")];
    let arg_ptrs: Vec<*const u16> = args.iter().map(|arg| arg.as_ptr()).collect();

    type Compile = unsafe extern "system" fn(
        *mut c_void,
        *const DxcBuffer,
        *const *const u16,
        u32,
        *mut c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    let compile: Compile = unsafe { method(compiler.0, 3) };
    let mut result_raw = ptr::null_mut();
    let compile_status = unsafe {
        compile(
            compiler.0,
            &buffer,
            arg_ptrs.as_ptr(),
            arg_ptrs.len() as u32,
            ptr::null_mut(),
            &IID_IDXC_RESULT,
            &mut result_raw,
        )
    };
    let result = ComPtr(result_raw);
    assert_hresult(compile_status, "IDxcCompiler3::Compile");
    assert!(!result_raw.is_null(), "Compile returned a null result");

    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(result.0, 3) };
    let mut operation_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(result.0, &mut operation_status) },
        "IDxcOperationResult::GetStatus",
    );
    assert_eq!(operation_status, 0, "DXC compilation did not succeed");

    type HasOutput = unsafe extern "system" fn(*mut c_void, u32) -> i32;
    let has_output: HasOutput = unsafe { method(result.0, 6) };
    assert_ne!(
        unsafe { has_output(result.0, DXC_OUT_OBJECT) },
        0,
        "successful compilation has no object output"
    );
    type GetOutput = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const Guid,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let get_output: GetOutput = unsafe { method(result.0, 7) };
    let mut container_raw = ptr::null_mut();
    let get_output_status = unsafe {
        get_output(
            result.0,
            DXC_OUT_OBJECT,
            &IID_IDXC_BLOB,
            &mut container_raw,
            ptr::null_mut(),
        )
    };
    let container = ComPtr(container_raw);
    assert_hresult(get_output_status, "IDxcResult::GetOutput");
    assert!(!container_raw.is_null(), "DXC returned no object blob");
    unsafe { assert_container_blob(container.0, "compiled object") };

    let reflection = unsafe {
        create_com_instance(
            create_instance_fn,
            &CLSID_DXC_CONTAINER_REFLECTION,
            &IID_IDXC_CONTAINER_REFLECTION,
        )
    };
    type Load = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
    let reflection_load: Load = unsafe { method(reflection.0, 3) };
    assert_hresult(
        unsafe { reflection_load(reflection.0, container.0) },
        "IDxcContainerReflection::Load",
    );

    type GetPartCount = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
    let get_part_count: GetPartCount = unsafe { method(reflection.0, 4) };
    let mut part_count = 0;
    assert_hresult(
        unsafe { get_part_count(reflection.0, &mut part_count) },
        "IDxcContainerReflection::GetPartCount",
    );
    assert!(part_count > 0, "compiled container has no parts");

    type FindFirstPartKind = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> i32;
    let find_first_part_kind: FindFirstPartKind = unsafe { method(reflection.0, 7) };
    let mut dxil_index = u32::MAX;
    assert_hresult(
        unsafe { find_first_part_kind(reflection.0, DXC_PART_DXIL, &mut dxil_index) },
        "IDxcContainerReflection::FindFirstPartKind(DXIL)",
    );
    assert!(
        dxil_index < part_count,
        "DXIL part index is outside the container"
    );

    type GetPartKind = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> i32;
    let get_part_kind: GetPartKind = unsafe { method(reflection.0, 5) };
    let mut dxil_kind = 0;
    assert_hresult(
        unsafe { get_part_kind(reflection.0, dxil_index, &mut dxil_kind) },
        "IDxcContainerReflection::GetPartKind",
    );
    assert_eq!(dxil_kind, DXC_PART_DXIL, "found part is not DXIL");

    type GetPartContent = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
    let get_part_content: GetPartContent = unsafe { method(reflection.0, 6) };
    let mut part_content_raw = ptr::null_mut();
    let get_part_content_status =
        unsafe { get_part_content(reflection.0, dxil_index, &mut part_content_raw) };
    let part_content = ComPtr(part_content_raw);
    assert_hresult(
        get_part_content_status,
        "IDxcContainerReflection::GetPartContent",
    );
    assert!(!part_content_raw.is_null(), "DXIL part content is null");
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_buffer_size: GetBufferSize = unsafe { method(part_content.0, 4) };
    assert!(
        unsafe { get_buffer_size(part_content.0) } > 0,
        "DXIL part content is empty"
    );

    let builder = unsafe {
        create_com_instance(
            create_instance_fn,
            &CLSID_DXC_CONTAINER_BUILDER,
            &IID_IDXC_CONTAINER_BUILDER,
        )
    };
    let builder_load: Load = unsafe { method(builder.0, 3) };
    assert_hresult(
        unsafe { builder_load(builder.0, container.0) },
        "IDxcContainerBuilder::Load",
    );

    let serialized_container = unsafe { serialize_builder(builder.0) };
    let baseline_reflection = unsafe {
        create_com_instance(
            create_instance_fn,
            &CLSID_DXC_CONTAINER_REFLECTION,
            &IID_IDXC_CONTAINER_REFLECTION,
        )
    };
    let reflection_load: Load = unsafe { method(baseline_reflection.0, 3) };
    assert_hresult(
        unsafe { reflection_load(baseline_reflection.0, serialized_container.0) },
        "IDxcContainerReflection::Load(serialized baseline)",
    );
    let get_part_count: GetPartCount = unsafe { method(baseline_reflection.0, 4) };
    let mut baseline_count = 0;
    assert_hresult(
        unsafe { get_part_count(baseline_reflection.0, &mut baseline_count) },
        "IDxcContainerReflection::GetPartCount(serialized baseline)",
    );
    assert_eq!(
        baseline_count, part_count,
        "baseline serialization changed the part count"
    );

    // IDxcUtils::CreateBlob (slot 6) copies this small raw-binary payload into
    // an owned IDxcBlobEncoding, which is also an IDxcBlob for AddPart.
    let utils =
        unsafe { create_com_instance(create_instance_fn, &CLSID_DXC_UTILS, &IID_IDXC_UTILS) };
    type CreateBlob =
        unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut *mut c_void) -> i32;
    let create_blob: CreateBlob = unsafe { method(utils.0, 6) };
    let payload = *b"kz-test";
    let mut payload_raw = ptr::null_mut();
    let create_blob_status = unsafe {
        create_blob(
            utils.0,
            payload.as_ptr().cast(),
            payload.len() as u32,
            0, // DXC_CP_ACP / raw binary
            &mut payload_raw,
        )
    };
    let payload_blob = ComPtr(payload_raw);
    assert_hresult(create_blob_status, "IDxcUtils::CreateBlob");
    assert!(
        !payload_raw.is_null(),
        "IDxcUtils::CreateBlob returned null"
    );

    type AddPart = unsafe extern "system" fn(*mut c_void, u32, *mut c_void) -> i32;
    let add_part: AddPart = unsafe { method(builder.0, 4) };
    assert_hresult(
        unsafe { add_part(builder.0, DXC_PART_PRIVATE_DATA, payload_blob.0) },
        "IDxcContainerBuilder::AddPart",
    );
    let with_custom_part = unsafe { serialize_builder(builder.0) };
    let added_reflection = unsafe {
        create_com_instance(
            create_instance_fn,
            &CLSID_DXC_CONTAINER_REFLECTION,
            &IID_IDXC_CONTAINER_REFLECTION,
        )
    };
    let reflection_load: Load = unsafe { method(added_reflection.0, 3) };
    assert_hresult(
        unsafe { reflection_load(added_reflection.0, with_custom_part.0) },
        "IDxcContainerReflection::Load(after AddPart)",
    );
    let get_part_count: GetPartCount = unsafe { method(added_reflection.0, 4) };
    let mut added_count = 0;
    assert_hresult(
        unsafe { get_part_count(added_reflection.0, &mut added_count) },
        "IDxcContainerReflection::GetPartCount(after AddPart)",
    );
    assert_eq!(
        added_count,
        part_count + 1,
        "AddPart did not add exactly one container part"
    );
    let find_first_part_kind: FindFirstPartKind = unsafe { method(added_reflection.0, 7) };
    let mut custom_part_index = u32::MAX;
    assert_hresult(
        unsafe {
            find_first_part_kind(
                added_reflection.0,
                DXC_PART_PRIVATE_DATA,
                &mut custom_part_index,
            )
        },
        "IDxcContainerReflection::FindFirstPartKind(custom part)",
    );
    assert!(
        custom_part_index < added_count,
        "custom part index is out of range"
    );
    let get_part_kind: GetPartKind = unsafe { method(added_reflection.0, 5) };
    let mut custom_part_kind = 0;
    assert_hresult(
        unsafe { get_part_kind(added_reflection.0, custom_part_index, &mut custom_part_kind) },
        "IDxcContainerReflection::GetPartKind(custom part)",
    );
    assert_eq!(custom_part_kind, DXC_PART_PRIVATE_DATA);

    type RemovePart = unsafe extern "system" fn(*mut c_void, u32) -> i32;
    let remove_part: RemovePart = unsafe { method(builder.0, 5) };
    assert_hresult(
        unsafe { remove_part(builder.0, DXC_PART_PRIVATE_DATA) },
        "IDxcContainerBuilder::RemovePart",
    );
    let without_custom_part = unsafe { serialize_builder(builder.0) };
    let removed_reflection = unsafe {
        create_com_instance(
            create_instance_fn,
            &CLSID_DXC_CONTAINER_REFLECTION,
            &IID_IDXC_CONTAINER_REFLECTION,
        )
    };
    let reflection_load: Load = unsafe { method(removed_reflection.0, 3) };
    assert_hresult(
        unsafe { reflection_load(removed_reflection.0, without_custom_part.0) },
        "IDxcContainerReflection::Load(after RemovePart)",
    );
    let get_part_count: GetPartCount = unsafe { method(removed_reflection.0, 4) };
    let mut removed_count = 0;
    assert_hresult(
        unsafe { get_part_count(removed_reflection.0, &mut removed_count) },
        "IDxcContainerReflection::GetPartCount(after RemovePart)",
    );
    assert_eq!(
        removed_count, part_count,
        "RemovePart did not restore the original part count"
    );
    let find_first_part_kind: FindFirstPartKind = unsafe { method(removed_reflection.0, 7) };
    let mut absent_part_index = u32::MAX;
    let find_absent_status = unsafe {
        find_first_part_kind(
            removed_reflection.0,
            DXC_PART_PRIVATE_DATA,
            &mut absent_part_index,
        )
    };
    assert!(
        find_absent_status < 0,
        "removed private-data FourCC is still present in the serialized container"
    );
}
