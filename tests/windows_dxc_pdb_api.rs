//! Exercises safe IDxcPdbUtils2 metadata getters against a PDB produced by DXC.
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

#[link(name = "oleaut32")]
unsafe extern "system" {
    fn SysFreeString(value: *mut u16);
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// IDs and vtable layouts are from Microsoft's dxcapi.h.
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
const CLSID_DXC_PDB_UTILS: Guid = Guid {
    data1: 0x5462_1dfb,
    data2: 0xf2ce,
    data3: 0x457e,
    data4: [0xae, 0x8c, 0xec, 0x35, 0x5f, 0xae, 0xec, 0x7c],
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
const IID_IDXC_PDB_UTILS2: Guid = Guid {
    data1: 0x4315_d938,
    data2: 0xf369,
    data3: 0x4f93,
    data4: [0x95, 0xa2, 0x25, 0x20, 0x17, 0xcc, 0x38, 0x07],
};
const IID_IDXC_PDB_UTILS: Guid = Guid {
    data1: 0xe6c9_647e,
    data2: 0x9d6a,
    data3: 0x4c3b,
    data4: [0xb9, 0x4c, 0x52, 0x4b, 0x5a, 0x6c, 0x34, 0x3d],
};

const DXC_OUT_PDB: u32 = 3;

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

#[repr(C)]
struct DxcArgPair {
    name: *const u16,
    value: *const u16,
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

unsafe fn blob_wide_string(blob: *mut c_void) -> Option<String> {
    // IDxcBlobWide::GetStringPointer/GetStringLength are slots 6 and 7.
    type GetStringPointer = unsafe extern "system" fn(*mut c_void) -> *const u16;
    type GetStringLength = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_pointer: GetStringPointer = unsafe { method(blob, 6) };
    let get_length: GetStringLength = unsafe { method(blob, 7) };
    let pointer = unsafe { get_pointer(blob) };
    if pointer.is_null() {
        return None;
    }
    let length = unsafe { get_length(blob) };
    let text = unsafe { std::slice::from_raw_parts(pointer, length) };
    match String::from_utf16(text) {
        Ok(value) => Some(value),
        Err(error) => panic!("DXC returned invalid UTF-16 metadata: {error}"),
    }
}

unsafe fn assert_blob_nonempty(blob: *mut c_void, context: &str) {
    // IDxcBlob::GetBufferPointer/GetBufferSize are slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_pointer: GetBufferPointer = unsafe { method(blob, 3) };
    let get_size: GetBufferSize = unsafe { method(blob, 4) };
    assert!(
        !unsafe { get_pointer(blob) }.is_null(),
        "{context} has a null data pointer"
    );
    assert!(unsafe { get_size(blob) } > 0, "{context} is empty");
}

unsafe fn exercise_legacy_pdb_metadata(pdb_utils: *mut c_void) {
    type GetCount = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
    type GetIndexedBstr = unsafe extern "system" fn(*mut c_void, u32, *mut *mut u16) -> i32;
    type GetBstr = unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> i32;
    type GetIndexedCom = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
    type GetCom = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;

    // IDxcPdbUtils v1 uses BSTR strings. Query its counts and indexed outputs
    // through the separately created v1 interface (not the v2 pointer).
    for (slot, label) in [
        (4, "GetSourceCount"),
        (7, "GetFlagCount"),
        (9, "GetArgCount"),
        (11, "GetArgPairCount"),
        (13, "GetDefineCount"),
    ] {
        let get_count: GetCount = unsafe { method(pdb_utils, slot) };
        let mut count = 0;
        assert_hresult(
            unsafe { get_count(pdb_utils, &mut count) },
            &format!("IDxcPdbUtils::{label}"),
        );
        assert!(count > 0, "legacy {label} unexpectedly returned zero");
    }

    for (slot, label) in [
        (8, "GetFlag"),
        (10, "GetArg"),
        (14, "GetDefine"),
        (6, "GetSourceName"),
    ] {
        let get_value: GetIndexedBstr = unsafe { method(pdb_utils, slot) };
        let mut value = ptr::null_mut();
        assert_hresult(
            unsafe { get_value(pdb_utils, 0, &mut value) },
            &format!("IDxcPdbUtils::{label}"),
        );
        assert!(!value.is_null(), "legacy {label} returned a null BSTR");
        unsafe { SysFreeString(value) };
    }

    type GetPair = unsafe extern "system" fn(*mut c_void, u32, *mut *mut u16, *mut *mut u16) -> i32;
    let get_pair: GetPair = unsafe { method(pdb_utils, 12) };
    let mut pair_name = ptr::null_mut();
    let mut pair_value = ptr::null_mut();
    assert_hresult(
        unsafe { get_pair(pdb_utils, 0, &mut pair_name, &mut pair_value) },
        "IDxcPdbUtils::GetArgPair",
    );
    if !pair_name.is_null() {
        unsafe { SysFreeString(pair_name) };
    }
    if !pair_value.is_null() {
        unsafe { SysFreeString(pair_value) };
    }

    for (slot, label) in [
        (15, "GetTargetProfile"),
        (16, "GetEntryPoint"),
        (17, "GetMainFileName"),
        (19, "GetName"),
    ] {
        let get_value: GetBstr = unsafe { method(pdb_utils, slot) };
        let mut value = ptr::null_mut();
        assert_hresult(
            unsafe { get_value(pdb_utils, &mut value) },
            &format!("IDxcPdbUtils::{label}"),
        );
        if !value.is_null() {
            unsafe { SysFreeString(value) };
        }
    }

    let get_source: GetIndexedCom = unsafe { method(pdb_utils, 5) };
    let mut source_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_source(pdb_utils, 0, &mut source_raw) },
        "IDxcPdbUtils::GetSource",
    );
    let source = ComPtr(source_raw);
    assert!(!source_raw.is_null(), "legacy GetSource returned null");
    unsafe { assert_blob_nonempty(source.0, "legacy PDB source") };

    let get_hash: GetCom = unsafe { method(pdb_utils, 18) };
    let mut hash_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_hash(pdb_utils, &mut hash_raw) },
        "IDxcPdbUtils::GetHash",
    );
    let hash = ComPtr(hash_raw);
    assert!(!hash_raw.is_null(), "legacy GetHash returned null");
    unsafe { assert_blob_nonempty(hash.0, "legacy PDB hash") };

    let get_version: GetCom = unsafe { method(pdb_utils, 22) };
    let mut version_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_version(pdb_utils, &mut version_raw) },
        "IDxcPdbUtils::GetVersionInfo",
    );
    let _version = ComPtr(version_raw);
    assert!(
        !version_raw.is_null(),
        "legacy GetVersionInfo returned null"
    );
}

unsafe fn exercise_legacy_pdb_mutators(pdb_utils: *mut c_void, compiler: *mut c_void) {
    const E_NOTIMPL: i32 = 0x8000_4001u32 as i32;
    type SetCompiler = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
    let set_compiler: SetCompiler = unsafe { method(pdb_utils, 23) };
    let set_compiler_status = unsafe { set_compiler(pdb_utils, compiler) };
    if set_compiler_status == E_NOTIMPL {
        eprintln!("IDxcPdbUtils::SetCompiler is not implemented by this DXC runtime");
    } else {
        assert_hresult(set_compiler_status, "IDxcPdbUtils::SetCompiler");
    }

    // An empty override list is a valid no-op and avoids changing metadata.
    type OverrideArgs = unsafe extern "system" fn(*mut c_void, *const DxcArgPair, u32) -> i32;
    let override_args: OverrideArgs = unsafe { method(pdb_utils, 25) };
    let override_args_status = unsafe { override_args(pdb_utils, ptr::null(), 0) };
    if override_args_status == E_NOTIMPL {
        eprintln!("IDxcPdbUtils::OverrideArgs is not implemented by this DXC runtime");
    } else {
        assert_hresult(override_args_status, "IDxcPdbUtils::OverrideArgs");
    }

    type OverrideRootSignature = unsafe extern "system" fn(*mut c_void, *const u16) -> i32;
    let override_root_signature: OverrideRootSignature = unsafe { method(pdb_utils, 26) };
    let root_signature = wide("RootFlags(0)");
    let root_signature_status =
        unsafe { override_root_signature(pdb_utils, root_signature.as_ptr()) };
    if root_signature_status == E_NOTIMPL {
        eprintln!("IDxcPdbUtils::OverrideRootSignature is not implemented by this DXC runtime");
    } else {
        assert_hresult(root_signature_status, "IDxcPdbUtils::OverrideRootSignature");
    }

    type CompileForFullPdb = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let compile_for_full_pdb: CompileForFullPdb = unsafe { method(pdb_utils, 24) };
    let mut result_raw = ptr::null_mut();
    let status = unsafe { compile_for_full_pdb(pdb_utils, &mut result_raw) };
    let result = ComPtr(result_raw);
    if status == E_NOTIMPL {
        eprintln!("IDxcPdbUtils::CompileForFullPDB is not implemented by this DXC runtime");
    } else {
        assert_hresult(status, "IDxcPdbUtils::CompileForFullPDB");
        assert!(
            !result_raw.is_null(),
            "CompileForFullPDB returned success with a null result"
        );
        type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
        let get_status: GetStatus = unsafe { method(result.0, 3) };
        let mut operation_status = i32::MIN;
        assert_hresult(
            unsafe { get_status(result.0, &mut operation_status) },
            "IDxcOperationResult::GetStatus(CompileForFullPDB)",
        );
    }
}

#[test]
fn dxc_pdb_utils2_reads_compiler_metadata() {
    let dll_name = wide("dxcompiler.dll");
    let module = unsafe { LoadLibraryW(dll_name.as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC PDB test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC PDB test: DxcCreateInstance export is unavailable");
        return;
    }
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };

    let compiler =
        unsafe { create_com_instance(create_instance, &CLSID_DXC_COMPILER, &IID_IDXC_COMPILER3) };
    let source = b"float4 main() : SV_Target { return float4(TEST_VALUE, 0.5, 0.75, 1.0); }\n";
    let buffer = DxcBuffer {
        ptr: source.as_ptr().cast(),
        size: source.len() as u64,
        encoding: 0, // DXC_CP_ACP / source encoding autodetection.
    };
    let args = [
        wide("-E"),
        wide("main"),
        wide("-T"),
        wide("ps_6_0"),
        wide("-Zi"),
        wide("-DTEST_VALUE=0.25"),
    ];
    let arg_ptrs: Vec<*const u16> = args.iter().map(|arg| arg.as_ptr()).collect();

    // IDxcCompiler3::Compile is slot 3.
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

    // IDxcOperationResult::GetStatus is slot 3.
    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(result.0, 3) };
    let mut operation_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(result.0, &mut operation_status) },
        "IDxcOperationResult::GetStatus",
    );
    assert_eq!(operation_status, 0, "DXC compilation did not succeed");

    // IDxcResult::GetOutput is slot 7; DXC_OUT_PDB is 3.
    type GetOutput = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const Guid,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let get_output: GetOutput = unsafe { method(result.0, 7) };
    let mut pdb_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            get_output(
                result.0,
                DXC_OUT_PDB,
                &IID_IDXC_BLOB,
                &mut pdb_raw,
                ptr::null_mut(),
            )
        },
        "IDxcResult::GetOutput(DXC_OUT_PDB)",
    );
    let pdb = ComPtr(pdb_raw);
    assert!(!pdb_raw.is_null(), "DXC returned no PDB output");
    unsafe { assert_blob_nonempty(pdb.0, "PDB output") };

    let utils = unsafe { create_com_instance(create_instance, &CLSID_DXC_UTILS, &IID_IDXC_UTILS) };
    // IDxcUtils::GetPDBContents is slot 15. It returns a PDB hash and a
    // container with the debug contents without assuming byte-exact output.
    type GetPdbContents = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let get_pdb_contents: GetPdbContents = unsafe { method(utils.0, 15) };
    let mut pdb_hash_raw = ptr::null_mut();
    let mut pdb_container_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_pdb_contents(utils.0, pdb.0, &mut pdb_hash_raw, &mut pdb_container_raw) },
        "IDxcUtils::GetPDBContents",
    );
    let pdb_hash = ComPtr(pdb_hash_raw);
    let pdb_container = ComPtr(pdb_container_raw);
    assert!(!pdb_hash_raw.is_null(), "GetPDBContents returned no hash");
    assert!(
        !pdb_container_raw.is_null(),
        "GetPDBContents returned no container"
    );
    unsafe { assert_blob_nonempty(pdb_hash.0, "PDB hash") };
    unsafe { assert_blob_nonempty(pdb_container.0, "PDB contents container") };

    let pdb_utils =
        unsafe { create_com_instance(create_instance, &CLSID_DXC_PDB_UTILS, &IID_IDXC_PDB_UTILS2) };
    // IDxcPdbUtils2::Load is slot 3.
    type Load = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
    let load: Load = unsafe { method(pdb_utils.0, 3) };
    assert_hresult(unsafe { load(pdb_utils.0, pdb.0) }, "IDxcPdbUtils2::Load");

    // IDxcPdbUtils2's metadata slots follow the exact declaration order in
    // dxcapi.h, including the two library-PDB methods after GetSourceName.
    type GetCount = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
    let get_arg_count: GetCount = unsafe { method(pdb_utils.0, 11) };
    let get_define_count: GetCount = unsafe { method(pdb_utils.0, 15) };
    let get_flag_count: GetCount = unsafe { method(pdb_utils.0, 9) };
    let get_arg_pair_count: GetCount = unsafe { method(pdb_utils.0, 13) };
    let mut arg_count = 0;
    let mut define_count = 0;
    let mut flag_count = 0;
    let mut arg_pair_count = 0;
    assert_hresult(
        unsafe { get_arg_count(pdb_utils.0, &mut arg_count) },
        "IDxcPdbUtils2::GetArgCount",
    );
    assert_hresult(
        unsafe { get_define_count(pdb_utils.0, &mut define_count) },
        "IDxcPdbUtils2::GetDefineCount",
    );
    assert_hresult(
        unsafe { get_flag_count(pdb_utils.0, &mut flag_count) },
        "IDxcPdbUtils2::GetFlagCount",
    );
    assert_hresult(
        unsafe { get_arg_pair_count(pdb_utils.0, &mut arg_pair_count) },
        "IDxcPdbUtils2::GetArgPairCount",
    );
    assert!(arg_count > 0, "PDB has no recorded compiler arguments");
    assert!(flag_count > 0, "PDB has no recorded compiler flags");
    assert!(arg_pair_count > 0, "PDB has no recorded argument pairs");
    assert_eq!(define_count, 1, "PDB define count differs");

    type GetIndexedWide = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
    type GetIndexedPair =
        unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void, *mut *mut c_void) -> i32;
    let get_arg: GetIndexedWide = unsafe { method(pdb_utils.0, 12) };
    let get_define: GetIndexedWide = unsafe { method(pdb_utils.0, 16) };
    let get_flag: GetIndexedWide = unsafe { method(pdb_utils.0, 10) };
    let get_arg_pair: GetIndexedPair = unsafe { method(pdb_utils.0, 14) };
    let mut recorded_args = Vec::new();
    for index in 0..arg_count {
        let mut raw = ptr::null_mut();
        assert_hresult(
            unsafe { get_arg(pdb_utils.0, index, &mut raw) },
            "IDxcPdbUtils2::GetArg",
        );
        let blob = ComPtr(raw);
        assert!(!raw.is_null(), "PDB argument is null");
        let value = match unsafe { blob_wide_string(blob.0) } {
            Some(value) => value,
            None => panic!("PDB argument has a null string pointer"),
        };
        recorded_args.push(value);
    }
    let mut recorded_defines = Vec::new();
    for index in 0..define_count {
        let mut raw = ptr::null_mut();
        assert_hresult(
            unsafe { get_define(pdb_utils.0, index, &mut raw) },
            "IDxcPdbUtils2::GetDefine",
        );
        let blob = ComPtr(raw);
        assert!(!raw.is_null(), "PDB define is null");
        let value = match unsafe { blob_wide_string(blob.0) } {
            Some(value) => value,
            None => panic!("PDB define has a null string pointer"),
        };
        recorded_defines.push(value);
    }
    let mut recorded_flags = Vec::new();
    for index in 0..flag_count {
        let mut raw = ptr::null_mut();
        assert_hresult(
            unsafe { get_flag(pdb_utils.0, index, &mut raw) },
            "IDxcPdbUtils2::GetFlag",
        );
        let blob = ComPtr(raw);
        assert!(!raw.is_null(), "PDB flag is null");
        let value = match unsafe { blob_wide_string(blob.0) } {
            Some(value) => value,
            None => panic!("PDB flag has a null string pointer"),
        };
        recorded_flags.push(value);
    }
    let mut recorded_arg_pairs = Vec::new();
    for index in 0..arg_pair_count {
        let mut name_raw = ptr::null_mut();
        let mut value_raw = ptr::null_mut();
        assert_hresult(
            unsafe { get_arg_pair(pdb_utils.0, index, &mut name_raw, &mut value_raw) },
            "IDxcPdbUtils2::GetArgPair",
        );
        let name = ComPtr(name_raw);
        let value = ComPtr(value_raw);
        let name_text = if name_raw.is_null() {
            None
        } else {
            unsafe { blob_wide_string(name.0) }
        };
        let value_text = if value_raw.is_null() {
            None
        } else {
            unsafe { blob_wide_string(value.0) }
        };
        recorded_arg_pairs.push((name_text, value_text));
    }
    for expected in ["-E", "main", "-T", "ps_6_0", "-Zi", "-D", "TEST_VALUE=0.25"] {
        assert!(
            recorded_args.iter().any(|arg| arg == expected),
            "PDB args do not contain provided argument {expected:?}: {recorded_args:?}"
        );
    }
    assert!(
        recorded_defines
            .iter()
            .any(|define| define == "TEST_VALUE=0.25"),
        "PDB define differs from the provided definition: {recorded_defines:?}"
    );
    assert!(
        recorded_flags.iter().any(|flag| flag == "-Zi"),
        "PDB flags do not contain the provided debug flag: {recorded_flags:?}"
    );
    for expected_pair in [
        (Some("E"), Some("main")),
        (Some("T"), Some("ps_6_0")),
        (Some("Zi"), None),
        (Some("D"), Some("TEST_VALUE=0.25")),
    ] {
        assert!(
            recorded_arg_pairs
                .iter()
                .any(|(name, value)| name.as_deref() == expected_pair.0
                    && value.as_deref() == expected_pair.1),
            "PDB argument pairs omit provided pair {expected_pair:?}: {recorded_arg_pairs:?}"
        );
    }

    type GetWide = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let get_target_profile: GetWide = unsafe { method(pdb_utils.0, 17) };
    let get_entry_point: GetWide = unsafe { method(pdb_utils.0, 18) };
    let get_name: GetWide = unsafe { method(pdb_utils.0, 21) };
    let mut target_profile_raw = ptr::null_mut();
    let mut entry_point_raw = ptr::null_mut();
    let mut name_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_target_profile(pdb_utils.0, &mut target_profile_raw) },
        "IDxcPdbUtils2::GetTargetProfile",
    );
    assert_hresult(
        unsafe { get_entry_point(pdb_utils.0, &mut entry_point_raw) },
        "IDxcPdbUtils2::GetEntryPoint",
    );
    assert_hresult(
        unsafe { get_name(pdb_utils.0, &mut name_raw) },
        "IDxcPdbUtils2::GetName",
    );
    let target_profile = ComPtr(target_profile_raw);
    let entry_point = ComPtr(entry_point_raw);
    let name = ComPtr(name_raw);
    assert!(!target_profile_raw.is_null(), "target profile is null");
    assert!(!entry_point_raw.is_null(), "entry point is null");
    assert_eq!(
        unsafe { blob_wide_string(target_profile.0) }.as_deref(),
        Some("ps_6_0"),
        "PDB target profile differs"
    );
    assert_eq!(
        unsafe { blob_wide_string(entry_point.0) }.as_deref(),
        Some("main"),
        "PDB entry point differs"
    );
    // GetName is documented nullable; if present, ensure it is valid UTF-16.
    if !name_raw.is_null() {
        let _ = unsafe { blob_wide_string(name.0) };
    }
    let get_main_file_name: GetWide = unsafe { method(pdb_utils.0, 19) };
    let mut main_file_name_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_main_file_name(pdb_utils.0, &mut main_file_name_raw) },
        "IDxcPdbUtils2::GetMainFileName",
    );
    let main_file_name = ComPtr(main_file_name_raw);
    if !main_file_name_raw.is_null() {
        let file_name = unsafe { blob_wide_string(main_file_name.0) };
        assert!(
            matches!(file_name.as_deref(), Some(value) if !value.is_empty()),
            "PDB main filename is empty or invalid"
        );
    }
    let is_full_pdb: unsafe extern "system" fn(*mut c_void) -> i32 =
        unsafe { method(pdb_utils.0, 26) };
    assert_ne!(
        unsafe { is_full_pdb(pdb_utils.0) },
        0,
        "compiler-produced debug PDB is not full"
    );
    let is_pdb_ref: unsafe extern "system" fn(*mut c_void) -> i32 =
        unsafe { method(pdb_utils.0, 27) };
    assert_eq!(
        unsafe { is_pdb_ref(pdb_utils.0) },
        0,
        "compiler-produced full PDB was reported as a PDB reference"
    );

    // IDxcPdbUtils2 has no GetFullPDB method; dxcapi.h declares it on the
    // legacy IDxcPdbUtils interface at slot 21.
    let legacy_pdb_utils =
        unsafe { create_com_instance(create_instance, &CLSID_DXC_PDB_UTILS, &IID_IDXC_PDB_UTILS) };
    let legacy_load: Load = unsafe { method(legacy_pdb_utils.0, 3) };
    assert_hresult(
        unsafe { legacy_load(legacy_pdb_utils.0, pdb.0) },
        "IDxcPdbUtils::Load",
    );
    let legacy_is_full_pdb: unsafe extern "system" fn(*mut c_void) -> i32 =
        unsafe { method(legacy_pdb_utils.0, 20) };
    assert_ne!(
        unsafe { legacy_is_full_pdb(legacy_pdb_utils.0) },
        0,
        "legacy PDB utils did not recognize the full PDB"
    );
    unsafe { exercise_legacy_pdb_metadata(legacy_pdb_utils.0) };
    type GetBlob = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let get_full_pdb: GetBlob = unsafe { method(legacy_pdb_utils.0, 21) };
    let mut full_pdb_raw = ptr::null_mut();
    let full_pdb_status = unsafe { get_full_pdb(legacy_pdb_utils.0, &mut full_pdb_raw) };
    let full_pdb = ComPtr(full_pdb_raw);
    if full_pdb_status == 0x8000_4001u32 as i32 {
        eprintln!("deferring IDxcPdbUtils::GetFullPDB: runtime returned E_NOTIMPL");
    } else {
        assert_hresult(full_pdb_status, "IDxcPdbUtils::GetFullPDB");
        assert!(!full_pdb_raw.is_null(), "GetFullPDB returned null");
        unsafe { assert_blob_nonempty(full_pdb.0, "full PDB") };
    }
    unsafe { exercise_legacy_pdb_mutators(legacy_pdb_utils.0, compiler.0) };

    // This shader is not linked against library PDBs, so the documented count
    // has the stable expected value zero; no indexed GetLibraryPDB call applies.
    let get_library_pdb_count: GetCount = unsafe { method(pdb_utils.0, 7) };
    let mut library_pdb_count = u32::MAX;
    assert_hresult(
        unsafe { get_library_pdb_count(pdb_utils.0, &mut library_pdb_count) },
        "IDxcPdbUtils2::GetLibraryPDBCount",
    );
    assert_eq!(library_pdb_count, 0, "plain shader PDB has library PDBs");

    // The plain shader has no linked library PDBs. Exercise the indexed
    // getter's out-of-range contract without manufacturing library metadata.
    type GetLibraryPdb =
        unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void, *mut *mut c_void) -> i32;
    let get_library_pdb: GetLibraryPdb = unsafe { method(pdb_utils.0, 8) };
    let mut library_pdb_raw = ptr::null_mut();
    let mut library_name_raw = ptr::null_mut();
    let library_pdb_status =
        unsafe { get_library_pdb(pdb_utils.0, 0, &mut library_pdb_raw, &mut library_name_raw) };
    let _library_pdb = ComPtr(library_pdb_raw);
    let _library_name = ComPtr(library_name_raw);
    assert!(
        library_pdb_status < 0,
        "GetLibraryPDB(0) succeeded despite a zero library-PDB count"
    );
    assert!(
        library_pdb_raw.is_null() && library_name_raw.is_null(),
        "out-of-range GetLibraryPDB returned output objects"
    );

    // A plain shader PDB can expose its originating DXIL container through
    // GetWholeDxil. Keep runtime-specific availability visible rather than
    // fabricating a result on versions that do not implement the getter.
    let get_whole_dxil: GetBlob = unsafe { method(pdb_utils.0, 25) };
    let mut whole_dxil_raw = ptr::null_mut();
    let whole_dxil_status = unsafe { get_whole_dxil(pdb_utils.0, &mut whole_dxil_raw) };
    let whole_dxil = ComPtr(whole_dxil_raw);
    if whole_dxil_status >= 0 {
        if whole_dxil_raw.is_null() {
            eprintln!("IDxcPdbUtils2::GetWholeDxil returned its documented nullable output");
        } else {
            unsafe { assert_blob_nonempty(whole_dxil.0, "whole DXIL") };
        }
    } else {
        eprintln!("IDxcPdbUtils2::GetWholeDxil unavailable: {whole_dxil_status:#x}");
    }

    // These outputs are implementation/toolchain-specific. Exercise both
    // getters, but do not assert an ID or payload for this ordinary shader.
    type GetU32 = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
    let get_custom_toolchain_id: GetU32 = unsafe { method(pdb_utils.0, 23) };
    let mut custom_toolchain_id = 0;
    assert_hresult(
        unsafe { get_custom_toolchain_id(pdb_utils.0, &mut custom_toolchain_id) },
        "IDxcPdbUtils2::GetCustomToolchainID",
    );
    let get_custom_toolchain_data: GetBlob = unsafe { method(pdb_utils.0, 24) };
    let mut custom_toolchain_data_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_custom_toolchain_data(pdb_utils.0, &mut custom_toolchain_data_raw) },
        "IDxcPdbUtils2::GetCustomToolchainData",
    );
    let _custom_toolchain_data = ComPtr(custom_toolchain_data_raw);

    // The in-memory shader provides one source entry; keep the source index
    // bounded by the count returned from the PDB.
    let get_source_count: GetCount = unsafe { method(pdb_utils.0, 4) };
    let mut source_count = 0;
    assert_hresult(
        unsafe { get_source_count(pdb_utils.0, &mut source_count) },
        "IDxcPdbUtils2::GetSourceCount",
    );
    assert!(source_count > 0, "PDB has no source entries");
    type GetSource = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
    let get_source: GetSource = unsafe { method(pdb_utils.0, 5) };
    let get_source_name: GetSource = unsafe { method(pdb_utils.0, 6) };
    let mut source_raw = ptr::null_mut();
    let mut source_name_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_source(pdb_utils.0, 0, &mut source_raw) },
        "IDxcPdbUtils2::GetSource",
    );
    assert_hresult(
        unsafe { get_source_name(pdb_utils.0, 0, &mut source_name_raw) },
        "IDxcPdbUtils2::GetSourceName",
    );
    let source_blob = ComPtr(source_raw);
    let source_name = ComPtr(source_name_raw);
    assert!(!source_raw.is_null(), "PDB source is null");
    assert!(!source_name_raw.is_null(), "PDB source name is null");
    unsafe { assert_blob_nonempty(source_blob.0, "PDB source") };
    let _ = unsafe { blob_wide_string(source_name.0) };

    let get_hash: GetWide = unsafe { method(pdb_utils.0, 20) };
    let mut hash_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_hash(pdb_utils.0, &mut hash_raw) },
        "IDxcPdbUtils2::GetHash",
    );
    let hash = ComPtr(hash_raw);
    assert!(!hash_raw.is_null(), "PDB hash is null");
    unsafe { assert_blob_nonempty(hash.0, "PDB hash") };

    // GetVersionInfo returns IDxcVersionInfo. Its GetVersion is slot 3.
    let get_version_info: GetWide = unsafe { method(pdb_utils.0, 22) };
    let mut version_info_raw = ptr::null_mut();
    assert_hresult(
        unsafe { get_version_info(pdb_utils.0, &mut version_info_raw) },
        "IDxcPdbUtils2::GetVersionInfo",
    );
    let version_info = ComPtr(version_info_raw);
    assert!(
        !version_info_raw.is_null(),
        "GetVersionInfo returned a null interface"
    );
    type GetVersion = unsafe extern "system" fn(*mut c_void, *mut u32, *mut u32) -> i32;
    let get_version: GetVersion = unsafe { method(version_info.0, 3) };
    let mut major = 0;
    let mut minor = 0;
    assert_hresult(
        unsafe { get_version(version_info.0, &mut major, &mut minor) },
        "IDxcVersionInfo::GetVersion",
    );
    assert!(major > 0 || minor > 0, "PDB reports an empty DXC version");
}
