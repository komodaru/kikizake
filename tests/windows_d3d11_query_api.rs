//! Native D3D11 occlusion-query completion through a WARP device.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can
//! skip this integration test. Descriptor layouts, signatures, and vtable
//! slots follow d3d11.h.

#![cfg(windows)]

use std::ffi::c_void;
use std::mem::{offset_of, size_of, transmute};
use std::ptr;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u8]) -> Option<Self> {
        // SAFETY: `name` is a nul-terminated DLL name.
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: the module is live and `name` is a nul-terminated export name.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this handle came from LoadLibraryA and is released exactly once.
        unsafe { FreeLibrary(self.0) };
    }
}

/// Owns one COM interface reference and releases it at scope exit.
struct ComPtr(*mut c_void);

impl ComPtr {
    fn null() -> Self {
        Self(ptr::null_mut())
    }

    fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }

    fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this is an owned COM interface; IUnknown::Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

// D3D11_QUERY_DESC field order and widths from d3d11.h.
#[repr(C)]
struct QueryDesc {
    query: i32,
    misc_flags: u32,
}

type D3d11CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    i32,
    *mut c_void,
    u32,
    *const u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut u32,
    *mut *mut c_void,
) -> i32;

// ID3D11Device::CreateQuery from d3d11.h.
type CreateQuery =
    unsafe extern "system" fn(*mut c_void, *const QueryDesc, *mut *mut c_void) -> i32;

// ID3D11DeviceContext signatures from d3d11.h.
type Begin = unsafe extern "system" fn(*mut c_void, *mut c_void);
type End = unsafe extern "system" fn(*mut c_void, *mut c_void);
type GetData = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, u32, u32) -> i32;
type Flush = unsafe extern "system" fn(*mut c_void);

// In ID3D11Device's d3d11.h vtable, CreateQuery is slot 24.
#[repr(C)]
struct DeviceVTable {
    methods_before_create_query: [*const c_void; 24],
    create_query: CreateQuery,
}

// ID3D11DeviceContext inherits seven IUnknown/ID3D11DeviceChild slots.
// Begin, End, and GetData are slots 27, 28, and 29; Flush is slot 111.
#[repr(C)]
struct DeviceContextVTable {
    methods_before_begin: [*const c_void; 27],
    begin: Begin,
    end: End,
    get_data: GetData,
    methods_between_get_data_and_flush: [*const c_void; 81],
    flush: Flush,
}

const _: () = {
    assert!(size_of::<QueryDesc>() == 8);
    assert!(offset_of!(QueryDesc, query) == 0);
    assert!(offset_of!(QueryDesc, misc_flags) == 4);
    assert!(offset_of!(DeviceVTable, create_query) == 24 * size_of::<*const c_void>());
    assert!(offset_of!(DeviceContextVTable, begin) == 27 * size_of::<*const c_void>());
    assert!(offset_of!(DeviceContextVTable, end) == 28 * size_of::<*const c_void>());
    assert!(offset_of!(DeviceContextVTable, get_data) == 29 * size_of::<*const c_void>());
    assert!(offset_of!(DeviceContextVTable, flush) == 111 * size_of::<*const c_void>());
};

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;
const D3D11_QUERY_OCCLUSION: i32 = 2;
const S_OK: i32 = 0;
const S_FALSE: i32 = 1;
const MAX_GET_DATA_ATTEMPTS: usize = 10_000;

#[test]
fn d3d11_warp_occlusion_query_begin_end_completes() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    // SAFETY: this export uses D3D11CreateDevice's d3d11.h signature.
    let create_device: D3d11CreateDevice = unsafe { transmute(create_device) };

    let mut device = ComPtr::null();
    let mut context = ComPtr::null();
    let mut feature_level = 0;
    // SAFETY: arguments match D3D11CreateDevice; null adapter plus
    // D3D_DRIVER_TYPE_WARP selects the software WARP device.
    let hr = unsafe {
        create_device(
            ptr::null_mut(),
            D3D_DRIVER_TYPE_WARP,
            ptr::null_mut(),
            0,
            ptr::null(),
            0,
            D3D11_SDK_VERSION,
            device.as_mut_ptr(),
            &mut feature_level,
            context.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "D3D11CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !device.is_null(),
        "D3D11CreateDevice returned a null device"
    );
    assert!(
        !context.is_null(),
        "D3D11CreateDevice returned a null immediate context"
    );
    assert_ne!(
        feature_level, 0,
        "D3D11CreateDevice returned no feature level"
    );

    let device_vtable =
        unsafe { &*(*(device.as_ptr() as *mut *const *const c_void)).cast::<DeviceVTable>() };
    let query_desc = QueryDesc {
        query: D3D11_QUERY_OCCLUSION,
        misc_flags: 0,
    };
    let mut query = ComPtr::null();
    // SAFETY: query_desc has the d3d11.h layout and query owns the returned
    // ID3D11Query reference.
    let hr =
        unsafe { (device_vtable.create_query)(device.as_ptr(), &query_desc, query.as_mut_ptr()) };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateQuery(OCCLUSION) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !query.is_null(),
        "CreateQuery(OCCLUSION) succeeded with a null ID3D11Query"
    );

    let context_vtable = unsafe {
        &*(*(context.as_ptr() as *mut *const *const c_void)).cast::<DeviceContextVTable>()
    };
    // Begin/End an occlusion interval, then flush so GetData can observe
    // completion. The sample count is deliberately not golden-tested: it can
    // include implementation-specific WARP work unrelated to this fixture.
    unsafe {
        (context_vtable.begin)(context.as_ptr(), query.as_ptr());
        (context_vtable.end)(context.as_ptr(), query.as_ptr());
        (context_vtable.flush)(context.as_ptr());
    }

    let mut samples_passed = 0_u64;
    let mut completion_observed = false;
    for _ in 0..MAX_GET_DATA_ATTEMPTS {
        // D3D11_QUERY_OCCLUSION returns a UINT64 sample count through pData.
        let hr = unsafe {
            (context_vtable.get_data)(
                context.as_ptr(),
                query.as_ptr(),
                (&raw mut samples_passed).cast(),
                size_of::<u64>() as u32,
                0,
            )
        };
        if hr == S_OK {
            completion_observed = true;
            break;
        }
        if hr == S_FALSE {
            // The GPU/runtime has not completed the marker yet; retry without
            // sleeping, but keep the poll count bounded.
            continue;
        }
        assert!(
            hr >= 0,
            "ID3D11DeviceContext::GetData(OCCLUSION) failed: HRESULT {hr:#010x}"
        );
        panic!("GetData(EVENT) returned unexpected success status {hr:#010x}");
    }

    assert!(
        completion_observed,
        "occlusion query was not ready after {MAX_GET_DATA_ATTEMPTS} GetData attempts"
    );
    let _observed_sample_count = samples_passed;
}
