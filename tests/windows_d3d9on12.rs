#![cfg(windows)]

//! Small native smoke tests for the dynamically exported D3D9On12 entrypoints.

use std::ffi::c_void;
use std::mem::transmute_copy;
use std::ptr;

type HResult = i32;
type Create9On12 = unsafe extern "system" fn(u32, *mut c_void, u32) -> *mut c_void;
type Create9On12Ex = unsafe extern "system" fn(u32, *mut c_void, u32, *mut *mut c_void) -> HResult;
type GetD3D12Device =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
type UnwrapUnderlyingResource = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type ReturnUnderlyingResource =
    unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut u64, *mut *mut c_void) -> HResult;
type CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    *mut c_void,
    u32,
    *mut PresentParameters,
    *mut *mut c_void,
) -> HResult;
type CreateTexture = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;
type CreateCommandQueue = unsafe extern "system" fn(
    *mut c_void,
    *const CommandQueueDesc,
    *const Guid,
    *mut *mut c_void,
) -> HResult;
type CreateFence =
    unsafe extern "system" fn(*mut c_void, u64, u32, *const Guid, *mut *mut c_void) -> HResult;
type QueueSignal = unsafe extern "system" fn(*mut c_void, *mut c_void, u64) -> HResult;

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
struct PresentParameters {
    back_buffer_width: u32,
    back_buffer_height: u32,
    back_buffer_format: u32,
    back_buffer_count: u32,
    multi_sample_type: u32,
    multi_sample_quality: u32,
    swap_effect: u32,
    device_window: *mut c_void,
    windowed: i32,
    enable_auto_depth_stencil: i32,
    auto_depth_stencil_format: u32,
    flags: u32,
    fullscreen_refresh_rate: u32,
    presentation_interval: u32,
}

#[repr(C)]
struct D3D9On12Args {
    enable_9on12: i32,
    d3d12_device: *mut c_void,
    d3d12_queues: [*mut c_void; 2],
    num_queues: u32,
    node_mask: u32,
}

#[repr(C)]
struct CommandQueueDesc {
    queue_type: i32,
    priority: i32,
    flags: i32,
    node_mask: u32,
}

const D3D_SDK_VERSION: u32 = 32;
const D3DDEVTYPE_HAL: u32 = 1;
const D3DCREATE_SOFTWARE_VERTEXPROCESSING: u32 = 0x20;
const D3DSWAPEFFECT_DISCARD: u32 = 1;
const D3DFMT_A8R8G8B8: u32 = 21;
const D3DPOOL_DEFAULT: u32 = 0;

const IID_IDIRECT3DDEVICE9_ON12: Guid = Guid {
    data1: 0xe7fda234,
    data2: 0xb589,
    data3: 0x4049,
    data4: [0x94, 0x0d, 0x88, 0x78, 0x97, 0x75, 0x31, 0xc8],
};

const IID_ID3D12_DEVICE: Guid = Guid {
    data1: 0x1898_19f1,
    data2: 0x1db6,
    data3: 0x4b57,
    data4: [0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7],
};

const IID_ID3D12_COMMAND_QUEUE: Guid = Guid {
    data1: 0x0ec8_70a6,
    data2: 0x5d7e,
    data3: 0x4c22,
    data4: [0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed],
};

const IID_ID3D12_RESOURCE: Guid = Guid {
    data1: 0x6964_42be,
    data2: 0xa72e,
    data3: 0x4059,
    data4: [0xbc, 0x79, 0x5b, 0x5c, 0x98, 0x04, 0x0f, 0xad],
};

const IID_ID3D12_FENCE: Guid = Guid {
    data1: 0x0a75_3dcf,
    data2: 0xc4d8,
    data3: 0x4b91,
    data4: [0xad, 0xf6, 0xbe, 0x5a, 0x60, 0xd9, 0x5a, 0x76],
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetDesktopWindow() -> *mut c_void;
}

struct Runtime {
    module: *mut c_void,
    create9on12: Option<Create9On12>,
    create9on12_ex: Option<Create9On12Ex>,
}

impl Runtime {
    fn load() -> Result<Self, &'static str> {
        let name = [b'd' as u16, b'3' as u16, b'd' as u16, b'9' as u16, 0];
        // SAFETY: The module name is a valid, NUL-terminated UTF-16 string.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            return Err("d3d9.dll is unavailable");
        }

        // SAFETY: GetProcAddress is called with a live module and static NUL-terminated names.
        let create9on12 = unsafe { symbol(module, b"Direct3DCreate9On12\0") };
        // SAFETY: Same as above.
        let create9on12_ex = unsafe { symbol(module, b"Direct3DCreate9On12Ex\0") };
        Ok(Self {
            module,
            create9on12,
            create9on12_ex,
        })
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if !self.module.is_null() {
            // SAFETY: This handle was returned by LoadLibraryW and is released once.
            unsafe {
                FreeLibrary(self.module);
            }
        }
    }
}

unsafe fn symbol<T: Copy>(module: *mut c_void, name: &'static [u8]) -> Option<T> {
    // SAFETY: Caller provides a valid module; all call sites pass NUL-terminated names.
    let address = unsafe { GetProcAddress(module, name.as_ptr()) };
    if address.is_null() {
        None
    } else {
        // SAFETY: The caller chooses T to match the documented exported function signature.
        Some(unsafe { transmute_copy::<*mut c_void, T>(&address) })
    }
}

struct ComPtr(*mut c_void);

impl ComPtr {
    fn new(ptr: *mut c_void) -> Self {
        Self(ptr)
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: All pointers wrapped here are successful COM interface references.
            unsafe {
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    vtable_method(self.0, 2);
                release(self.0);
            }
        }
    }
}

unsafe fn vtable_method<T: Copy>(object: *mut c_void, slot: usize) -> T {
    // SAFETY: object is a live COM interface pointer and slot is for its documented vtable.
    let table = unsafe { *(object as *mut *const *const c_void) };
    // SAFETY: The caller selects a valid vtable slot and matching function type.
    let address = unsafe { *table.add(slot) };
    unsafe { transmute_copy::<*const c_void, T>(&address) }
}

fn runtime_or_skip() -> Option<Runtime> {
    match Runtime::load() {
        Ok(runtime) => Some(runtime),
        Err(reason) => {
            eprintln!("skipping D3D9On12 integration test: {reason}");
            None
        }
    }
}

#[test]
fn direct3d_create9_on12_returns_a_d3d9_interface() {
    let Some(runtime) = runtime_or_skip() else {
        return;
    };
    let Some(create) = runtime.create9on12 else {
        eprintln!("skipping Direct3DCreate9On12: entrypoint is unavailable");
        return;
    };

    // SAFETY: The documented SDK version and an empty override list are valid inputs.
    let interface = unsafe { create(D3D_SDK_VERSION, ptr::null_mut(), 0) };
    let interface = ComPtr::new(interface);
    assert!(
        !interface.as_ptr().is_null(),
        "Direct3DCreate9On12 was exported but failed to create IDirect3D9"
    );
}

#[test]
fn direct3d_create9_on12_ex_returns_a_d3d9ex_interface() {
    let Some(runtime) = runtime_or_skip() else {
        return;
    };
    let Some(create) = runtime.create9on12_ex else {
        eprintln!("skipping Direct3DCreate9On12Ex: entrypoint is unavailable");
        return;
    };

    let mut raw_interface = ptr::null_mut();
    // SAFETY: The documented SDK version and an empty override list are valid inputs.
    let hr = unsafe { create(D3D_SDK_VERSION, ptr::null_mut(), 0, &mut raw_interface) };
    let interface = ComPtr::new(raw_interface);
    assert!(
        hr >= 0,
        "Direct3DCreate9On12Ex failed despite the entrypoint being available: {hr:#x}"
    );
    assert!(
        !interface.as_ptr().is_null(),
        "Direct3DCreate9On12Ex succeeded without returning IDirect3D9Ex"
    );
}

#[test]
fn device9_on12_exposes_device_and_resource_handoff_methods() {
    let Some(runtime) = runtime_or_skip() else {
        return;
    };
    let Some(create) = runtime.create9on12 else {
        eprintln!("skipping IDirect3DDevice9On12 method test: factory entrypoint is unavailable");
        return;
    };

    let mut override_args = D3D9On12Args {
        enable_9on12: 1,
        d3d12_device: ptr::null_mut(),
        d3d12_queues: [ptr::null_mut(); 2],
        num_queues: 0,
        node_mask: 0,
    };
    // SAFETY: This is one initialized D3D9ON12_ARGS override enabling 9On12
    // for the default adapter, with no caller-supplied D3D12 objects.
    let raw_d3d9 = unsafe { create(D3D_SDK_VERSION, &raw mut override_args as *mut c_void, 1) };
    let d3d9 = ComPtr::new(raw_d3d9);
    assert!(
        !d3d9.as_ptr().is_null(),
        "Direct3DCreate9On12 was exported but failed to create IDirect3D9"
    );

    // IDirect3D9::CreateDevice is vtable slot 16. A 1x1 windowed HAL device
    // avoids a separate window and uses no application-created GPU resources.
    let mut present = PresentParameters {
        back_buffer_width: 1,
        back_buffer_height: 1,
        back_buffer_format: 0, // D3DFMT_UNKNOWN for windowed mode.
        back_buffer_count: 1,
        multi_sample_type: 0,
        multi_sample_quality: 0,
        swap_effect: D3DSWAPEFFECT_DISCARD,
        // SAFETY: GetDesktopWindow returns a valid system window handle.
        device_window: unsafe { GetDesktopWindow() },
        windowed: 1,
        enable_auto_depth_stencil: 0,
        auto_depth_stencil_format: 0,
        flags: 0,
        fullscreen_refresh_rate: 0,
        presentation_interval: 0,
    };
    assert!(
        !present.device_window.is_null(),
        "GetDesktopWindow did not return a window"
    );
    let mut raw_device = ptr::null_mut();
    // SAFETY: d3d9 is a live IDirect3D9, and present/output pointers are valid.
    let create_device: CreateDevice = unsafe { vtable_method(d3d9.as_ptr(), 16) };
    // SAFETY: Parameters describe a minimal windowed HAL device.
    let hr = unsafe {
        create_device(
            d3d9.as_ptr(),
            0,
            D3DDEVTYPE_HAL,
            present.device_window,
            D3DCREATE_SOFTWARE_VERTEXPROCESSING,
            &mut present,
            &mut raw_device,
        )
    };
    let device = ComPtr::new(raw_device);
    assert!(hr >= 0, "D3D9On12 IDirect3D9::CreateDevice failed: {hr:#x}");
    assert!(
        !device.as_ptr().is_null(),
        "IDirect3D9::CreateDevice succeeded without returning a device"
    );

    let mut raw_on12 = ptr::null_mut();
    // SAFETY: QueryInterface uses the documented IDirect3DDevice9On12 IID.
    let query_interface: unsafe extern "system" fn(
        *mut c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> HResult = unsafe { vtable_method(device.as_ptr(), 0) };
    // SAFETY: Both interface and output pointer are valid.
    let hr = unsafe { query_interface(device.as_ptr(), &IID_IDIRECT3DDEVICE9_ON12, &mut raw_on12) };
    let on12 = ComPtr::new(raw_on12);
    assert!(
        hr >= 0,
        "D3D9On12 device did not expose IDirect3DDevice9On12: {hr:#x}"
    );
    assert!(
        !on12.as_ptr().is_null(),
        "QueryInterface succeeded without returning IDirect3DDevice9On12"
    );

    // IDirect3DDevice9On12 is an IUnknown-derived interface; GetD3D12Device
    // is its first method at slot 3.
    let get_device: GetD3D12Device = unsafe { vtable_method(on12.as_ptr(), 3) };
    let mut raw_d3d12 = ptr::null_mut();
    // SAFETY: The IID requests the documented ID3D12Device interface.
    let hr = unsafe { get_device(on12.as_ptr(), &IID_ID3D12_DEVICE, &mut raw_d3d12) };
    let d3d12 = ComPtr::new(raw_d3d12);
    assert!(
        hr >= 0,
        "IDirect3DDevice9On12::GetD3D12Device failed: {hr:#x}"
    );
    assert!(
        !d3d12.as_ptr().is_null(),
        "GetD3D12Device succeeded without returning an interface"
    );

    // Create a direct queue and fence on the device returned by 9On12. The queue
    // is used only for the fence hand-off; no command lists or GPU work are issued.
    let queue_desc = CommandQueueDesc {
        queue_type: 0, // D3D12_COMMAND_LIST_TYPE_DIRECT
        priority: 0,
        flags: 0,
        node_mask: 0,
    };
    // ID3D12Device::CreateCommandQueue is slot 8 in d3d12.h.
    let create_queue: CreateCommandQueue = unsafe { vtable_method(d3d12.as_ptr(), 8) };
    let mut raw_queue = ptr::null_mut();
    // SAFETY: The descriptor is valid and the queue is created on this device.
    let hr = unsafe {
        create_queue(
            d3d12.as_ptr(),
            &queue_desc,
            &IID_ID3D12_COMMAND_QUEUE,
            &mut raw_queue,
        )
    };
    let queue = ComPtr::new(raw_queue);
    assert!(hr >= 0, "ID3D12Device::CreateCommandQueue failed: {hr:#x}");
    assert!(
        !queue.as_ptr().is_null(),
        "CreateCommandQueue succeeded without returning a queue"
    );

    // ID3D12Device::CreateFence is slot 36 in d3d12.h.
    let create_fence: CreateFence = unsafe { vtable_method(d3d12.as_ptr(), 36) };
    let mut raw_fence = ptr::null_mut();
    // SAFETY: A zero initial value and no special flags are valid fence settings.
    let hr = unsafe { create_fence(d3d12.as_ptr(), 0, 0, &IID_ID3D12_FENCE, &mut raw_fence) };
    let fence = ComPtr::new(raw_fence);
    assert!(hr >= 0, "ID3D12Device::CreateFence failed: {hr:#x}");
    assert!(
        !fence.as_ptr().is_null(),
        "CreateFence succeeded without returning a fence"
    );

    // IDirect3DDevice9::CreateTexture is slot 23 in d3d9.h. A 1x1 default-pool
    // texture is a minimal IDirect3DResource9 suitable for the 9On12 hand-off.
    let create_texture: CreateTexture = unsafe { vtable_method(device.as_ptr(), 23) };
    let mut raw_texture = ptr::null_mut();
    // SAFETY: These are valid 1x1 texture parameters and no shared handle is requested.
    let hr = unsafe {
        create_texture(
            device.as_ptr(),
            1,
            1,
            1,
            0,
            D3DFMT_A8R8G8B8,
            D3DPOOL_DEFAULT,
            &mut raw_texture,
            ptr::null_mut(),
        )
    };
    let texture = ComPtr::new(raw_texture);
    assert!(hr >= 0, "IDirect3DDevice9::CreateTexture failed: {hr:#x}");
    assert!(
        !texture.as_ptr().is_null(),
        "CreateTexture succeeded without returning a texture"
    );

    // IDirect3DDevice9On12::UnwrapUnderlyingResource is slot 4, and
    // ReturnUnderlyingResource is slot 5 in d3d9on12.h.
    let unwrap: UnwrapUnderlyingResource = unsafe { vtable_method(on12.as_ptr(), 4) };
    let return_resource: ReturnUnderlyingResource = unsafe { vtable_method(on12.as_ptr(), 5) };
    let mut raw_unwrapped = ptr::null_mut();
    // SAFETY: texture is a live D3D9 resource, queue belongs to its underlying
    // D3D12 device, and IID_ID3D12_RESOURCE requests its native resource.
    let hr = unsafe {
        unwrap(
            on12.as_ptr(),
            texture.as_ptr(),
            queue.as_ptr(),
            &IID_ID3D12_RESOURCE,
            &mut raw_unwrapped,
        )
    };
    let unwrapped = ComPtr::new(raw_unwrapped);
    assert!(
        hr >= 0,
        "IDirect3DDevice9On12::UnwrapUnderlyingResource failed: {hr:#x}"
    );
    assert!(
        !unwrapped.as_ptr().is_null(),
        "UnwrapUnderlyingResource succeeded without returning a resource"
    );
    // No D3D12 resource use follows; release the borrowed native-resource ref
    // before handing ownership/synchronization back to the D3D9 runtime.
    drop(unwrapped);

    // Signal a completion fence on the same queue, then return the resource with
    // that fence/value pair as required by the D3D9On12 synchronization contract.
    let signal: QueueSignal = unsafe { vtable_method(queue.as_ptr(), 14) };
    let signal_value = 1u64;
    // SAFETY: queue and fence were created from the same ID3D12Device.
    let signal_hr = unsafe { signal(queue.as_ptr(), fence.as_ptr(), signal_value) };
    assert!(
        signal_hr >= 0,
        "ID3D12CommandQueue::Signal failed: {signal_hr:#x}"
    );
    let mut fence_values = [signal_value];
    let mut fences = [fence.as_ptr()];
    // SAFETY: The one-element arrays satisfy NumSync=1 and refer to the fence
    // signaled on the same queue, with no driver-specific value assumptions.
    let return_hr = unsafe {
        return_resource(
            on12.as_ptr(),
            texture.as_ptr(),
            1,
            fence_values.as_mut_ptr(),
            fences.as_mut_ptr(),
        )
    };
    assert!(
        return_hr >= 0,
        "IDirect3DDevice9On12::ReturnUnderlyingResource failed: {return_hr:#x}"
    );
}
