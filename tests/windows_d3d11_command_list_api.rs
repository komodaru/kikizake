//! Record and execute a D3D11 command list on a WARP device.
//!
//! The D3D11 runtime is loaded dynamically so the test does not add a link-time
//! dependency on the optional graphics runtime. Signatures and vtable slots
//! follow the local Windows SDK's d3d11.h.

#![cfg(windows)]

use std::{ffi::c_void, mem::transmute, ptr};

type HResult = i32;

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
        // SAFETY: the module is loaded and `name` is a nul-terminated export name.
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

/// An owned COM interface pointer; each non-null pointer is released once.
struct ComPtr(*mut c_void);

impl ComPtr {
    fn new() -> Self {
        Self(ptr::null_mut())
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }

    fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }

    fn is_non_null(&self) -> bool {
        !self.0.is_null()
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this is an owned COM interface. IUnknown::Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;

// D3D11CreateDevice signature from d3d11.h.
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
) -> HResult;

// ID3D11Device::CreateDeferredContext(ContextFlags, ppDeferredContext).
type CreateDeferredContext =
    unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult;

// ID3D11DeviceContext signatures from d3d11.h.
type ClearState = unsafe extern "system" fn(*mut c_void);
type FinishCommandList = unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> HResult;
type ExecuteCommandList = unsafe extern "system" fn(*mut c_void, *mut c_void, i32);
type Flush = unsafe extern "system" fn(*mut c_void);

#[test]
fn d3d11_warp_deferred_context_records_and_executes_command_list() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    // SAFETY: the export and its ABI follow the D3D11CreateDevice declaration.
    let create_device: D3d11CreateDevice = unsafe { transmute(create_device) };

    let mut device = ComPtr::new();
    let mut immediate_context = ComPtr::new();
    let mut feature_level = 0;
    // SAFETY: null adapter plus WARP selects the software device; output pointers
    // are writable and the remaining arguments match D3D11CreateDevice.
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
            immediate_context.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "D3D11CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(
        device.is_non_null(),
        "D3D11CreateDevice returned a null device"
    );
    assert!(
        immediate_context.is_non_null(),
        "D3D11CreateDevice returned a null immediate context"
    );
    assert_ne!(
        feature_level, 0,
        "D3D11CreateDevice returned no feature level"
    );

    // ID3D11Device::CreateDeferredContext is slot 27 in d3d11.h.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    let create_deferred_context: CreateDeferredContext =
        unsafe { transmute(*device_vtable.add(27)) };
    let mut deferred_context = ComPtr::new();
    // SAFETY: this uses the ID3D11Device method's d3d11.h signature and slot;
    // zero context flags are valid and the output pointer is writable.
    let hr = unsafe { create_deferred_context(device.as_ptr(), 0, deferred_context.as_mut_ptr()) };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateDeferredContext failed: HRESULT {hr:#010x}"
    );
    assert!(
        deferred_context.is_non_null(),
        "CreateDeferredContext returned a null context"
    );

    let deferred_vtable = unsafe { *(deferred_context.as_ptr() as *mut *const *const c_void) };
    // ID3D11DeviceContext::ClearState is slot 110; it records a harmless reset
    // without requiring resources, a window, or a render target.
    let clear_state: ClearState = unsafe { transmute(*deferred_vtable.add(110)) };
    // SAFETY: deferred_context is a live ID3D11DeviceContext; ClearState has no
    // arguments other than `this` and returns void, per d3d11.h.
    unsafe { clear_state(deferred_context.as_ptr()) };

    // ID3D11DeviceContext::FinishCommandList is slot 114 in d3d11.h.
    let finish_command_list: FinishCommandList = unsafe { transmute(*deferred_vtable.add(114)) };
    let mut command_list = ComPtr::new();
    // SAFETY: FALSE requests that deferred-context state not be restored;
    // command_list is a writable ID3D11CommandList** output.
    let hr =
        unsafe { finish_command_list(deferred_context.as_ptr(), 0, command_list.as_mut_ptr()) };
    assert!(
        hr >= 0,
        "ID3D11DeviceContext::FinishCommandList failed: HRESULT {hr:#010x}"
    );
    assert!(
        command_list.is_non_null(),
        "FinishCommandList succeeded with a null command list"
    );

    let immediate_vtable = unsafe { *(immediate_context.as_ptr() as *mut *const *const c_void) };
    // ID3D11DeviceContext::ExecuteCommandList is slot 58; RestoreContextState
    // is FALSE as requested.
    let execute_command_list: ExecuteCommandList = unsafe { transmute(*immediate_vtable.add(58)) };
    // SAFETY: both interfaces are live and ExecuteCommandList takes an owned
    // command list reference plus a 32-bit Windows BOOL.
    unsafe { execute_command_list(immediate_context.as_ptr(), command_list.as_ptr(), 0) };

    // ID3D11DeviceContext::Flush is slot 111 in d3d11.h.
    let flush: Flush = unsafe { transmute(*immediate_vtable.add(111)) };
    // SAFETY: immediate_context is a live ID3D11DeviceContext; Flush is void.
    unsafe { flush(immediate_context.as_ptr()) };
}
