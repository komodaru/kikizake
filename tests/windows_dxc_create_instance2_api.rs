//! Smoke test for the DxcCreateInstance2 factory export in dxcompiler.dll.
//!
//! DXC is loaded dynamically so the test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.
//!
//! On this machine the PATH-resolved Obsidian DXC runtime is 1.8.2505.0.
//! DxcCreateInstance2 returns E_INVALIDARG with null outputs for each of the
//! documented Utils, Library, Compiler, and Compiler3 class/interface pairs.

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

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoGetMalloc(mem_context: u32, allocator: *mut *mut c_void) -> i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// CLSID_DxcUtils and IID_IDxcUtils from Microsoft's dxcapi.h.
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
const IID_IDXC_LIBRARY: Guid = Guid {
    data1: 0xe520_4dc7,
    data2: 0xd18c,
    data3: 0x4c3c,
    data4: [0xbd, 0xfb, 0x85, 0x16, 0x73, 0x98, 0x0f, 0xe7],
};
const IID_IDXC_COMPILER: Guid = Guid {
    data1: 0x8c21_0bf3,
    data2: 0x011f,
    data3: 0x4422,
    data4: [0x8d, 0x70, 0x6f, 0x9a, 0xcb, 0x8d, 0xb6, 0x17],
};
const IID_IDXC_COMPILER3: Guid = Guid {
    data1: 0x228b_4687,
    data2: 0x5a6a,
    data3: 0x4730,
    data4: [0x90, 0x0c, 0x97, 0x02, 0xb2, 0x20, 0x3f, 0x54],
};
const MEMCTX_TASK: u32 = 1;
const E_INVALIDARG: i32 = 0x8007_0057u32 as i32;
const E_NOINTERFACE: i32 = 0x8000_4002u32 as i32;

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // All COM interfaces are released before the DLL is unloaded.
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

#[test]
fn dxc_create_instance2_reports_the_measured_factory_behavior() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC CreateInstance2 test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance2\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC CreateInstance2 test: export is unavailable");
        return;
    }

    // CoGetMalloc(MEMCTX_TASK) returns the system task allocator as IMalloc*.
    let mut allocator_raw = ptr::null_mut();
    let allocator_status = unsafe { CoGetMalloc(MEMCTX_TASK, &mut allocator_raw) };
    let allocator = ComPtr(allocator_raw);
    assert_hresult(allocator_status, "CoGetMalloc(MEMCTX_TASK)");
    assert!(
        !allocator.0.is_null(),
        "CoGetMalloc returned a null allocator"
    );

    // HRESULT WINAPI DxcCreateInstance2(
    //     IMalloc *pMalloc, REFCLSID rclsid, REFIID riid, LPVOID *ppv);
    type DxcCreateInstance2 =
        unsafe extern "system" fn(*mut c_void, *const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance2 = unsafe { transmute_copy(&export) };
    // CLSID_DxcUtils and CLSID_DxcLibrary are aliases in dxcapi.h. These
    // documented supported interfaces check whether the behavior is limited
    // to IDxcUtils or affects the library/compiler factories as well.
    let cases = [
        ("IDxcUtils", &CLSID_DXC_UTILS, &IID_IDXC_UTILS, Some(6)),
        ("IDxcLibrary", &CLSID_DXC_UTILS, &IID_IDXC_LIBRARY, Some(7)),
        (
            "IDxcCompiler",
            &CLSID_DXC_COMPILER,
            &IID_IDXC_COMPILER,
            None,
        ),
        (
            "IDxcCompiler3",
            &CLSID_DXC_COMPILER,
            &IID_IDXC_COMPILER3,
            None,
        ),
    ];
    let mut created = Vec::new();
    for (name, class_id, interface_id, blob_slot) in cases {
        let mut raw = ptr::null_mut();
        let status = unsafe { create_instance(allocator.0, class_id, interface_id, &mut raw) };
        eprintln!("DxcCreateInstance2({name}): {status:#x}, output={raw:p}");
        if status >= 0 {
            let interface = ComPtr(raw);
            assert!(
                !interface.0.is_null(),
                "DxcCreateInstance2({name}) succeeded with a null output"
            );
            created.push((name, blob_slot, interface));
        } else {
            assert!(
                raw.is_null(),
                "DxcCreateInstance2({name}) failed but did not clear its output pointer"
            );
            assert_eq!(
                status, E_INVALIDARG,
                "unexpected DxcCreateInstance2({name}) failure"
            );
        }
    }

    // IDxcUtils::CreateBlob is slot 6; the legacy
    // IDxcLibrary::CreateBlobWithEncodingOnHeapCopy is slot 7.
    if let Some((name, blob_slot, interface)) = created.iter().find(|(_, slot, _)| slot.is_some()) {
        let blob_slot = match blob_slot {
            Some(slot) => *slot,
            None => unreachable!("the iterator predicate selected a blob-capable interface"),
        };
        unsafe { verify_blob(interface.0, blob_slot, name) };
    } else if let Some((name, _, interface)) = created.first() {
        // If only a compiler class was created, ask its IUnknown for a
        // documented blob-capable interface before deciding CreateBlob is
        // unavailable on that object.
        for (interface_name, interface_id, slot) in [
            ("IDxcUtils", &IID_IDXC_UTILS, 6),
            ("IDxcLibrary", &IID_IDXC_LIBRARY, 7),
        ] {
            match unsafe { query_interface(interface.0, interface_id) } {
                Ok(blob_interface) => {
                    unsafe { verify_blob(blob_interface.0, slot, interface_name) };
                    return;
                }
                Err(E_NOINTERFACE) => {}
                Err(status) => {
                    panic!("QueryInterface({interface_name}) on {name} failed: {status:#x}")
                }
            }
        }
        eprintln!(
            "DxcCreateInstance2 created {name}, but its object exposes no blob-capable interface"
        );
    } else if created.is_empty() {
        // Measured on the PATH-resolved DXC 1.8.2505.0 runtime: all listed
        // valid factory pairs return E_INVALIDARG and leave ppv null.
        eprintln!("all tested DxcCreateInstance2 pairs rejected with E_INVALIDARG");
    } else {
        // A compiler factory succeeded, but neither blob-capable interface
        // was returned by DxcCreateInstance2, so a CreateBlob call is unsafe.
        eprintln!("DxcCreateInstance2 created a compiler interface, but no blob interface");
    }
}

unsafe fn query_interface(this: *mut c_void, interface_id: &Guid) -> Result<ComPtr, i32> {
    type QueryInterface =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    let query: QueryInterface = unsafe { method(this, 0) };
    let mut raw = ptr::null_mut();
    let status = unsafe { query(this, interface_id, &mut raw) };
    if status >= 0 {
        let interface = ComPtr(raw);
        assert!(
            !interface.0.is_null(),
            "QueryInterface succeeded with null output"
        );
        Ok(interface)
    } else {
        assert!(raw.is_null(), "QueryInterface failed with non-null output");
        Err(status)
    }
}

unsafe fn verify_blob(instance: *mut c_void, blob_slot: usize, interface_name: &str) {
    type CreateBlob =
        unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut *mut c_void) -> i32;
    let create_blob: CreateBlob = unsafe { method(instance, blob_slot) };
    let expected = b"instance2";
    let mut blob_raw = ptr::null_mut();
    let status = unsafe {
        create_blob(
            instance,
            expected.as_ptr().cast(),
            expected.len() as u32,
            0, // DXC_CP_ACP; raw byte contents are checked without decoding.
            &mut blob_raw,
        )
    };
    assert_hresult(status, &format!("{interface_name}::CreateBlob"));
    let blob = ComPtr(blob_raw);
    assert!(
        !blob.0.is_null(),
        "{interface_name}::CreateBlob returned null"
    );

    // IDxcBlob::GetBufferPointer/GetBufferSize are slots 3 and 4.
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_pointer: GetBufferPointer = unsafe { method(blob.0, 3) };
    let get_size: GetBufferSize = unsafe { method(blob.0, 4) };
    let pointer = unsafe { get_pointer(blob.0) };
    let size = unsafe { get_size(blob.0) };
    assert_eq!(
        size,
        expected.len(),
        "CreateBlob returned an unexpected size"
    );
    assert!(
        !pointer.is_null(),
        "CreateBlob returned a null buffer pointer"
    );
    let actual = unsafe { std::slice::from_raw_parts(pointer.cast::<u8>(), size) };
    assert_eq!(actual, expected, "CreateBlob changed the input bytes");
}
