//! D3D12 WARP coverage for the debug-only stable power state API.
//!
//! The debug layer must be enabled before device creation. This test only asks
//! the device to restore normal power state (`FALSE`) and never submits work.

#![cfg(windows)]

use std::{ffi::c_void, mem::transmute, ptr};

type HResult = i32;
const DXGI_ERROR_NOT_FOUND: HResult = 0x887a_0002u32 as i32;
const DXGI_ERROR_UNSUPPORTED: HResult = 0x887a_0004u32 as i32;
const DXGI_ERROR_SDK_COMPONENT_MISSING: HResult = 0x887a_002du32 as i32;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const IID_DXGI_FACTORY4: Guid = Guid {
    data1: 0x1bc6_ea02,
    data2: 0xef36,
    data3: 0x464f,
    data4: [0xbf, 0x0c, 0x21, 0xca, 0x39, 0xe5, 0x16, 0x8a],
};
const IID_DXGI_ADAPTER: Guid = Guid {
    data1: 0x2903_8f61,
    data2: 0x3839,
    data3: 0x4626,
    data4: [0x91, 0xfd, 0x08, 0x68, 0x79, 0x01, 0x1a, 0x05],
};
const IID_D3D12_DEVICE: Guid = Guid {
    data1: 0x1898_19f1,
    data2: 0x1db6,
    data3: 0x4b57,
    data4: [0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7],
};
const IID_D3D12_DEBUG: Guid = Guid {
    data1: 0x3444_88b7,
    data2: 0x6846,
    data3: 0x474b,
    data4: [0xb9, 0x89, 0xf0, 0x27, 0x44, 0x82, 0x45, 0xe0],
};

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
        // SAFETY: this is a live module and `name` is nul-terminated.
        let proc = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!proc.is_null()).then_some(proc)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this handle came from LoadLibraryA and is freed once.
        unsafe { FreeLibrary(self.0) };
    }
}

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
            // SAFETY: this guard owns one live COM reference; Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

#[test]
fn d3d12_warp_debug_device_disables_stable_power_state() {
    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        eprintln!("skipped: optional D3D12 runtime is unavailable");
        return;
    };
    let Some(get_debug_address) = d3d12.proc(b"D3D12GetDebugInterface\0") else {
        eprintln!("skipped: D3D12GetDebugInterface export is unavailable");
        return;
    };
    type GetDebugInterface = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
    type EnableDebugLayer = unsafe extern "system" fn(*mut c_void);
    // SAFETY: this export has the D3D12GetDebugInterface signature in d3d12.h.
    let get_debug_interface: GetDebugInterface = unsafe { transmute(get_debug_address) };
    let mut debug = ComPtr::null();
    let hr = unsafe { get_debug_interface(&IID_D3D12_DEBUG, debug.as_mut_ptr()) };
    if hr == DXGI_ERROR_SDK_COMPONENT_MISSING {
        eprintln!("skipped: optional D3D12 debug layer component is not installed");
        return;
    }
    assert!(hr >= 0, "D3D12GetDebugInterface failed: HRESULT {hr:#010x}");
    assert!(
        !debug.is_null(),
        "D3D12GetDebugInterface succeeded with a null ID3D12Debug"
    );
    // EnableDebugLayer follows IUnknown at ID3D12Debug vtable slot 3.
    let debug_vtable = unsafe { *(debug.as_ptr() as *mut *const *const c_void) };
    let enable_debug_layer: EnableDebugLayer = unsafe { transmute(*debug_vtable.add(3)) };
    unsafe { enable_debug_layer(debug.as_ptr()) };

    let Some(create_d3d12_address) = d3d12.proc(b"D3D12CreateDevice\0") else {
        eprintln!("skipped: D3D12CreateDevice export is unavailable");
        return;
    };
    let Some(dxgi) = Module::load(b"dxgi.dll\0") else {
        eprintln!("skipped: optional DXGI runtime is unavailable");
        return;
    };
    let Some(create_factory_address) = dxgi.proc(b"CreateDXGIFactory1\0") else {
        eprintln!("skipped: CreateDXGIFactory1 export is unavailable");
        return;
    };
    type CreateFactory = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
    type EnumWarpAdapter =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
    type CreateD3d12 =
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> HResult;
    // SAFETY: these addresses are documented exports with the Windows system ABI.
    let create_factory: CreateFactory = unsafe { transmute(create_factory_address) };
    let create_d3d12: CreateD3d12 = unsafe { transmute(create_d3d12_address) };

    let mut factory = ComPtr::null();
    let hr = unsafe { create_factory(&IID_DXGI_FACTORY4, factory.as_mut_ptr()) };
    assert!(hr >= 0, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
    assert!(!factory.is_null(), "CreateDXGIFactory1 returned null");

    // IDXGIFactory4::EnumWarpAdapter is slot 27.
    let factory_vtable = unsafe { *(factory.as_ptr() as *mut *const *const c_void) };
    let enum_warp_adapter: EnumWarpAdapter = unsafe { transmute(*factory_vtable.add(27)) };
    let mut adapter = ComPtr::null();
    let hr =
        unsafe { enum_warp_adapter(factory.as_ptr(), &IID_DXGI_ADAPTER, adapter.as_mut_ptr()) };
    if hr == DXGI_ERROR_NOT_FOUND || hr == DXGI_ERROR_UNSUPPORTED {
        eprintln!("skipped: DXGI reports no available WARP adapter");
        return;
    }
    assert_eq!(hr, 0, "EnumWarpAdapter failed: HRESULT {hr:#010x}");
    assert!(!adapter.is_null(), "EnumWarpAdapter returned null");

    let mut device = ComPtr::null();
    let hr = unsafe {
        create_d3d12(
            adapter.as_ptr(),
            0xb000, // D3D_FEATURE_LEVEL_11_0
            &IID_D3D12_DEVICE,
            device.as_mut_ptr(),
        )
    };
    if hr == DXGI_ERROR_UNSUPPORTED {
        eprintln!("skipped: D3D12 is unsupported by the available WARP runtime");
        return;
    }
    assert_eq!(hr, 0, "D3D12CreateDevice(WARP) failed: HRESULT {hr:#010x}");
    assert!(!device.is_null(), "D3D12CreateDevice returned null");

    // SetStablePowerState is ID3D12Device slot 40. FALSE restores/retains the
    // normal clock policy and avoids requesting elevated stable clocks.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    let set_stable_power_state: unsafe extern "system" fn(*mut c_void, i32) -> HResult =
        unsafe { transmute(*device_vtable.add(40)) };
    let hr = unsafe { set_stable_power_state(device.as_ptr(), 0) };
    assert!(
        hr >= 0,
        "ID3D12Device::SetStablePowerState(FALSE) failed: HRESULT {hr:#010x}"
    );
}
