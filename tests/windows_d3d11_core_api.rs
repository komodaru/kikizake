//! Native D3D11 device, immediate-context, and buffer coverage using WARP.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can skip
//! this integration test; once the DLL and export exist, API/runtime failures are
//! assertions rather than skips.

#![cfg(windows)]

use std::ffi::c_void;
use std::mem::transmute;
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
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}

struct ComPtr(*mut c_void);

impl ComPtr {
    fn new() -> Self {
        Self(ptr::null_mut())
    }

    fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }

    fn is_non_null(&self) -> bool {
        !self.0.is_null()
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

#[repr(C)]
struct BufferDesc {
    byte_width: u32,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
    structure_byte_stride: u32,
}

#[repr(C)]
struct MappedSubresource {
    data: *mut c_void,
    row_pitch: u32,
    depth_pitch: u32,
}

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;
const D3D_FEATURE_LEVEL_9_1: u32 = 0x9100;
const D3D11_USAGE_DYNAMIC: u32 = 2;
const D3D11_BIND_VERTEX_BUFFER: u32 = 0x1;
const D3D11_CPU_ACCESS_WRITE: u32 = 0x10000;
const D3D11_MAP_WRITE_DISCARD: u32 = 4;
const D3D11_DEVICE_CONTEXT_IMMEDIATE: u32 = 0;
const D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST: u32 = 4;
const D3D11_PRIMITIVE_TOPOLOGY_UNDEFINED: u32 = 0;
const DXGI_FORMAT_R16_UINT: i32 = 0x39;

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
type CreateBuffer = unsafe extern "system" fn(
    *mut c_void,
    *const BufferDesc,
    *const c_void,
    *mut *mut c_void,
) -> i32;
type GetFeatureLevel = unsafe extern "system" fn(*mut c_void) -> u32;
type GetDevice = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);
type GetContextType = unsafe extern "system" fn(*mut c_void) -> u32;
type GetContextFlags = unsafe extern "system" fn(*mut c_void) -> u32;
type IaSetInputLayout = unsafe extern "system" fn(*mut c_void, *mut c_void);
type IaGetInputLayout = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);
type IaSetIndexBuffer = unsafe extern "system" fn(*mut c_void, *mut c_void, i32, u32);
type IaGetIndexBuffer =
    unsafe extern "system" fn(*mut c_void, *mut *mut c_void, *mut i32, *mut u32);
type IaSetPrimitiveTopology = unsafe extern "system" fn(*mut c_void, u32);
type IaGetPrimitiveTopology = unsafe extern "system" fn(*mut c_void, *mut u32);
type DrawIndexed = unsafe extern "system" fn(*mut c_void, u32, u32, i32);
type Draw = unsafe extern "system" fn(*mut c_void, u32, u32);
type IaSetVertexBuffers =
    unsafe extern "system" fn(*mut c_void, u32, u32, *const *mut c_void, *const u32, *const u32);
type IaGetVertexBuffers =
    unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void, *mut u32, *mut u32);
type Map = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    u32,
    u32,
    u32,
    *mut MappedSubresource,
) -> i32;
type Unmap = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);
type Flush = unsafe extern "system" fn(*mut c_void);

#[test]
fn d3d11_warp_device_context_and_dynamic_buffer_work() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    let create_device: D3d11CreateDevice = unsafe { transmute(create_device) };

    let mut device = ComPtr::new();
    let mut immediate_context = ComPtr::new();
    let mut created_feature_level = 0;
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
            &mut created_feature_level,
            immediate_context.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "D3D11CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(
        device.is_non_null(),
        "D3D11CreateDevice succeeded with a null device"
    );
    assert!(
        immediate_context.is_non_null(),
        "D3D11CreateDevice succeeded with a null immediate context"
    );
    assert!(
        created_feature_level >= D3D_FEATURE_LEVEL_9_1,
        "WARP returned invalid feature level {created_feature_level:#06x}"
    );

    // ID3D11Device::GetFeatureLevel is slot 37; its value must match the
    // feature level reported by D3D11CreateDevice.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    let get_feature_level: GetFeatureLevel = unsafe { transmute(*device_vtable.add(37)) };
    let reported_feature_level = unsafe { get_feature_level(device.as_ptr()) };
    assert_eq!(
        reported_feature_level, created_feature_level,
        "device feature level disagrees with D3D11CreateDevice output"
    );

    // GetDevice is inherited from ID3D11DeviceChild (slot 3). It returns an
    // AddRef'd device pointer, which ComPtr releases at scope exit.
    let context_vtable = unsafe { *(immediate_context.as_ptr() as *mut *const *const c_void) };
    let get_device: GetDevice = unsafe { transmute(*context_vtable.add(3)) };
    let mut context_device = ComPtr::new();
    unsafe { get_device(immediate_context.as_ptr(), context_device.as_mut_ptr()) };
    assert!(
        context_device.is_non_null(),
        "ID3D11DeviceContext::GetDevice returned null"
    );
    let context_device_vtable = unsafe { *(context_device.as_ptr() as *mut *const *const c_void) };
    let context_device_get_feature_level: GetFeatureLevel =
        unsafe { transmute(*context_device_vtable.add(37)) };
    let context_device_feature_level =
        unsafe { context_device_get_feature_level(context_device.as_ptr()) };
    assert_eq!(
        context_device_feature_level, created_feature_level,
        "GetDevice did not return the device that owns the immediate context"
    );

    // d3d11.h places GetType at slot 112; D3D11CreateDevice returns the
    // immediate context, not a deferred context.
    let get_context_type: GetContextType = unsafe { transmute(*context_vtable.add(112)) };
    let context_type = unsafe { get_context_type(immediate_context.as_ptr()) };
    assert_eq!(
        context_type, D3D11_DEVICE_CONTEXT_IMMEDIATE,
        "D3D11CreateDevice did not return an immediate context"
    );

    // d3d11.h declares GetContextFlags immediately after GetType, at slot 113.
    // The D3D11CreateDevice fixture passed zero creation flags.
    let get_context_flags: GetContextFlags = unsafe { transmute(*context_vtable.add(113)) };
    let context_flags = unsafe { get_context_flags(immediate_context.as_ptr()) };
    assert_eq!(
        context_flags, 0,
        "ID3D11DeviceContext::GetContextFlags disagrees with D3D11CreateDevice flags"
    );

    // A dynamic buffer with CPU write access is valid for WRITE_DISCARD mapping.
    // The descriptor layout and vtable slots follow d3d11.h:
    // ID3D11Device::CreateBuffer=3, ID3D11DeviceContext::Map=14, Unmap=15.
    let buffer_desc = BufferDesc {
        byte_width: 256,
        usage: D3D11_USAGE_DYNAMIC,
        bind_flags: D3D11_BIND_VERTEX_BUFFER,
        cpu_access_flags: D3D11_CPU_ACCESS_WRITE,
        misc_flags: 0,
        structure_byte_stride: 0,
    };
    let create_buffer: CreateBuffer = unsafe { transmute(*device_vtable.add(3)) };
    let mut buffer = ComPtr::new();
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &buffer_desc,
            ptr::null(),
            buffer.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateBuffer(dynamic) failed: HRESULT {hr:#010x}"
    );
    assert!(
        buffer.is_non_null(),
        "CreateBuffer succeeded with a null ID3D11Buffer"
    );

    let map: Map = unsafe { transmute(*context_vtable.add(14)) };
    let unmap: Unmap = unsafe { transmute(*context_vtable.add(15)) };
    let mut mapped = MappedSubresource {
        data: ptr::null_mut(),
        row_pitch: 0,
        depth_pitch: 0,
    };
    let hr = unsafe {
        map(
            immediate_context.as_ptr(),
            buffer.as_ptr(),
            0,
            D3D11_MAP_WRITE_DISCARD,
            0,
            &mut mapped,
        )
    };
    assert!(
        hr >= 0,
        "ID3D11DeviceContext::Map failed: HRESULT {hr:#010x}"
    );
    assert!(
        !mapped.data.is_null(),
        "Map succeeded with a null mapped buffer pointer"
    );
    unsafe {
        let bytes = std::slice::from_raw_parts_mut(mapped.data.cast::<u8>(), 16);
        bytes.copy_from_slice(b"D3D11 WARP works");
        unmap(immediate_context.as_ptr(), buffer.as_ptr(), 0);
    }

    // The ID3D11DeviceContextVtbl in d3d11.h declares these exact signatures
    // and slots: IASetVertexBuffers=18, IASetPrimitiveTopology=24,
    // IAGetVertexBuffers=79, and IAGetPrimitiveTopology=83.
    let set_primitive_topology: IaSetPrimitiveTopology =
        unsafe { transmute(*context_vtable.add(24)) };
    let get_primitive_topology: IaGetPrimitiveTopology =
        unsafe { transmute(*context_vtable.add(83)) };
    unsafe {
        set_primitive_topology(
            immediate_context.as_ptr(),
            D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
        )
    };
    let mut topology = 0;
    unsafe { get_primitive_topology(immediate_context.as_ptr(), &mut topology) };
    assert_eq!(
        topology, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
        "IAGetPrimitiveTopology did not return the topology set"
    );

    let set_vertex_buffers: IaSetVertexBuffers = unsafe { transmute(*context_vtable.add(18)) };
    let get_vertex_buffers: IaGetVertexBuffers = unsafe { transmute(*context_vtable.add(79)) };
    let vertex_buffers = [buffer.as_ptr()];
    let strides = [16];
    let offsets = [0];
    unsafe {
        set_vertex_buffers(
            immediate_context.as_ptr(),
            0,
            1,
            vertex_buffers.as_ptr(),
            strides.as_ptr(),
            offsets.as_ptr(),
        )
    };

    let mut returned_buffer = ComPtr::new();
    let mut returned_stride = u32::MAX;
    let mut returned_offset = u32::MAX;
    unsafe {
        get_vertex_buffers(
            immediate_context.as_ptr(),
            0,
            1,
            returned_buffer.as_mut_ptr(),
            &mut returned_stride,
            &mut returned_offset,
        )
    };
    assert!(
        returned_buffer.is_non_null(),
        "IAGetVertexBuffers returned a null buffer"
    );
    assert_eq!(
        returned_buffer.as_ptr(),
        buffer.as_ptr(),
        "IAGetVertexBuffers returned a different buffer"
    );
    assert_eq!(returned_stride, strides[0], "vertex-buffer stride changed");
    assert_eq!(returned_offset, offsets[0], "vertex-buffer offset changed");
    // returned_buffer owns the AddRef from IAGetVertexBuffers and releases it
    // through ComPtr when this scope ends.

    // d3d11.h declares IASetInputLayout=17 and IAGetInputLayout=78.
    let set_input_layout: IaSetInputLayout = unsafe { transmute(*context_vtable.add(17)) };
    let get_input_layout: IaGetInputLayout = unsafe { transmute(*context_vtable.add(78)) };
    unsafe { set_input_layout(immediate_context.as_ptr(), ptr::null_mut()) };
    let mut returned_layout = ComPtr::new();
    unsafe { get_input_layout(immediate_context.as_ptr(), returned_layout.as_mut_ptr()) };
    assert!(
        !returned_layout.is_non_null(),
        "IAGetInputLayout returned a layout after setting null"
    );
    // returned_layout is an RAII COM output guard if a non-null pointer is
    // ever returned, so even the failed-invariant path releases it.

    // d3d11.h declares IASetIndexBuffer=19 and IAGetIndexBuffer=80; DXGI_FORMAT
    // is a 32-bit enum and R16_UINT is 0x39. Keep stable format/offset outputs
    // observable even though the bound index buffer is null.
    let set_index_buffer: IaSetIndexBuffer = unsafe { transmute(*context_vtable.add(19)) };
    let get_index_buffer: IaGetIndexBuffer = unsafe { transmute(*context_vtable.add(80)) };
    unsafe {
        set_index_buffer(
            immediate_context.as_ptr(),
            ptr::null_mut(),
            DXGI_FORMAT_R16_UINT,
            0,
        )
    };
    let mut returned_index_buffer = ComPtr::new();
    let mut index_format = i32::MIN;
    let mut index_offset = u32::MAX;
    unsafe {
        get_index_buffer(
            immediate_context.as_ptr(),
            returned_index_buffer.as_mut_ptr(),
            &mut index_format,
            &mut index_offset,
        )
    };
    assert!(
        !returned_index_buffer.is_non_null(),
        "IAGetIndexBuffer returned a buffer after setting null"
    );
    assert_eq!(
        index_format, DXGI_FORMAT_R16_UINT,
        "IAGetIndexBuffer format output changed"
    );
    assert_eq!(index_offset, 0, "IAGetIndexBuffer offset output changed");
    // returned_index_buffer releases any unexpected AddRef'd COM result.

    // Clear the remaining IA bindings before exercising zero-work draws. The
    // immediate context has not bound any render-target/output state.
    let no_vertex_buffers = [ptr::null_mut()];
    let zero_vertex_values = [0];
    unsafe {
        set_vertex_buffers(
            immediate_context.as_ptr(),
            0,
            1,
            no_vertex_buffers.as_ptr(),
            zero_vertex_values.as_ptr(),
            zero_vertex_values.as_ptr(),
        );
        set_primitive_topology(
            immediate_context.as_ptr(),
            D3D11_PRIMITIVE_TOPOLOGY_UNDEFINED,
        );
    }

    // d3d11.h declares DrawIndexed=12 (UINT, UINT, INT) and Draw=13
    // (UINT, UINT). Zero counts perform no work and need no render target.
    let draw_indexed: DrawIndexed = unsafe { transmute(*context_vtable.add(12)) };
    let draw: Draw = unsafe { transmute(*context_vtable.add(13)) };
    unsafe {
        draw(immediate_context.as_ptr(), 0, 0);
        draw_indexed(immediate_context.as_ptr(), 0, 0, 0);
    }

    // Flush is a successful void operation (ID3D11DeviceContext slot 111).
    let flush: Flush = unsafe { transmute(*context_vtable.add(111)) };
    unsafe { flush(immediate_context.as_ptr()) };
}
