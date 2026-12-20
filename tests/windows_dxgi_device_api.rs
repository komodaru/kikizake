//! Native IDXGIDevice coverage backed by a dynamically-created D3D11 WARP device.
//!
//! D3D11 and DXGI are loaded dynamically so systems without the graphics
//! runtime can explicitly skip this integration test.

#![cfg(windows)]

use std::{ffi::c_void, mem::transmute_copy, ptr};

type HResult = i32;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const IID_IDXGI_DEVICE: Guid = Guid {
    data1: 0x54ec_77fa,
    data2: 0x1377,
    data3: 0x44e6,
    data4: [0x8c, 0x32, 0x88, 0xfd, 0x5f, 0x44, 0xc8, 0x4c],
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u16], description: &str) -> Option<Self> {
        // SAFETY: `name` is a nul-terminated UTF-16 DLL name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            eprintln!("skipped: {description} could not be loaded");
            None
        } else {
            Some(Self(module))
        }
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: the module is live and `name` is a nul-terminated export name.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this handle was returned by LoadLibraryW and is released once.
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

    fn is_null(&self) -> bool {
        self.0.is_null()
    }

    fn query_interface(&self, iid: &Guid) -> (HResult, Self) {
        type QueryInterface =
            unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
        // IUnknown::QueryInterface is vtable slot 0.
        let vtable = unsafe { *(self.0 as *mut *const *const c_void) };
        let query_interface: QueryInterface = unsafe { transmute_copy(&*vtable) };
        let mut result = Self::null();
        // SAFETY: `self` is a live COM interface, `iid` is a valid GUID, and result is writable.
        let hr = unsafe { query_interface(self.0, iid, result.as_mut_ptr()) };
        (hr, result)
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the stored pointer is an owned COM interface reference.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute_copy(&*vtable.add(2));
                release(self.0);
            }
        }
    }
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
) -> HResult;

// IDXGIDevice methods from dxgi.h. Their `This` is the interface pointer;
// GetAdapter returns an owned IDXGIAdapter reference, and priorities are INT.
type GetAdapter = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type SetGpuThreadPriority = unsafe extern "system" fn(*mut c_void, i32) -> HResult;
type GetGpuThreadPriority = unsafe extern "system" fn(*mut c_void, *mut i32) -> HResult;

fn resolve<T: Copy>(address: *mut c_void) -> T {
    assert_eq!(
        std::mem::size_of::<T>(),
        std::mem::size_of_val(&address),
        "resolved function pointer has an unexpected ABI size"
    );
    // SAFETY: the caller casts a resolved export to its documented signature.
    unsafe { transmute_copy(&address) }
}

#[test]
fn dxgi_device_get_adapter_and_gpu_thread_priority_round_trip() {
    const D3D11_DLL: &[u16] = &[
        b'd' as u16,
        b'3' as u16,
        b'd' as u16,
        b'1' as u16,
        b'1' as u16,
        b'.' as u16,
        b'd' as u16,
        b'l' as u16,
        b'l' as u16,
        0,
    ];
    const DXGI_DLL: &[u16] = &[
        b'd' as u16,
        b'x' as u16,
        b'g' as u16,
        b'i' as u16,
        b'.' as u16,
        b'd' as u16,
        b'l' as u16,
        b'l' as u16,
        0,
    ];
    const D3D_DRIVER_TYPE_WARP: i32 = 5;
    const D3D11_SDK_VERSION: u32 = 7;

    let Some(d3d11) = Module::load(D3D11_DLL, "d3d11.dll") else {
        return;
    };
    let Some(_dxgi) = Module::load(DXGI_DLL, "dxgi.dll") else {
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    let create_device: D3d11CreateDevice = resolve(create_device);

    let mut device = ComPtr::null();
    let mut context = ComPtr::null();
    let mut feature_level = 0;
    // SAFETY: arguments match D3D11CreateDevice; null adapter plus WARP selects software rendering.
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

    let (hr, dxgi_device) = device.query_interface(&IID_IDXGI_DEVICE);
    assert!(
        hr >= 0,
        "ID3D11Device::QueryInterface(IDXGIDevice) failed: HRESULT {hr:#010x}"
    );
    assert!(!dxgi_device.is_null(), "IDXGIDevice QI returned null");

    // dxgi.h: IDXGIDevice inherits seven IUnknown/IDXGIObject entries;
    // GetAdapter is slot 7, followed by CreateSurface and
    // QueryResourceResidency, then SetGPUThreadPriority (slot 10) and
    // GetGPUThreadPriority (slot 11).
    let vtable = unsafe { *(dxgi_device.0 as *mut *const *const c_void) };
    let get_adapter: GetAdapter = unsafe { transmute_copy(&*vtable.add(7)) };
    let set_gpu_thread_priority: SetGpuThreadPriority = unsafe { transmute_copy(&*vtable.add(10)) };
    let get_gpu_thread_priority: GetGpuThreadPriority = unsafe { transmute_copy(&*vtable.add(11)) };

    let mut adapter = ComPtr::null();
    // SAFETY: `dxgi_device` is live and the output slot accepts IDXGIAdapter**.
    let hr = unsafe { get_adapter(dxgi_device.0, adapter.as_mut_ptr()) };
    assert_eq!(hr, 0, "IDXGIDevice::GetAdapter failed: HRESULT {hr:#010x}");
    assert!(
        !adapter.is_null(),
        "IDXGIDevice::GetAdapter succeeded with a null adapter"
    );

    let mut original_priority = 0;
    // SAFETY: `original_priority` is writable and the signature uses dxgi.h's INT*.
    let hr = unsafe { get_gpu_thread_priority(dxgi_device.0, &mut original_priority) };
    assert_eq!(
        hr, 0,
        "IDXGIDevice::GetGPUThreadPriority failed: HRESULT {hr:#010x}"
    );
    assert!(
        (-7..=7).contains(&original_priority),
        "IDXGIDevice::GetGPUThreadPriority returned out-of-range priority {original_priority}"
    );

    // Preserve the original state while exercising the setter with a documented value.
    // SAFETY: the priority is the value just returned and is within dxgi.h's -7..=7 range.
    let hr = unsafe { set_gpu_thread_priority(dxgi_device.0, original_priority) };
    assert_eq!(
        hr, 0,
        "IDXGIDevice::SetGPUThreadPriority failed: HRESULT {hr:#010x}"
    );

    let mut resulting_priority = i32::MIN;
    // SAFETY: `resulting_priority` is writable and the signature uses dxgi.h's INT*.
    let hr = unsafe { get_gpu_thread_priority(dxgi_device.0, &mut resulting_priority) };
    assert_eq!(
        hr, 0,
        "IDXGIDevice::GetGPUThreadPriority after Set failed: HRESULT {hr:#010x}"
    );
    assert_eq!(
        resulting_priority, original_priority,
        "IDXGIDevice GPU thread priority changed after setting it to its current value"
    );
}
