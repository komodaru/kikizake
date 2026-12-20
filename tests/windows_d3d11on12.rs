//! Minimal native integration coverage for D3D11On12.
//!
//! This test uses WARP so it does not depend on a physical GPU. The APIs are loaded
//! dynamically because D3D11On12 is optional on Windows installations.

#![cfg(windows)]

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr;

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
const IID_D3D12_COMMAND_QUEUE: Guid = Guid {
    data1: 0x0ec8_70a6,
    data2: 0x5d7e,
    data3: 0x4c22,
    data4: [0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed],
};
const IID_D3D12_RESOURCE: Guid = Guid {
    data1: 0x6964_42be,
    data2: 0xa72e,
    data3: 0x4059,
    data4: [0xbc, 0x79, 0x5b, 0x5c, 0x98, 0x04, 0x0f, 0xad],
};
const IID_D3D12_FENCE: Guid = Guid {
    data1: 0x0a75_3dcf,
    data2: 0xc4d8,
    data3: 0x4b91,
    data4: [0xad, 0xf6, 0xbe, 0x5a, 0x60, 0xd9, 0x5a, 0x76],
};
const IID_D3D11_RESOURCE: Guid = Guid {
    data1: 0xdc8e_63f3,
    data2: 0xd12b,
    data3: 0x4952,
    data4: [0xb4, 0x7b, 0x5e, 0x45, 0x02, 0x6a, 0x86, 0x2d],
};
const IID_D3D11ON12_DEVICE: Guid = Guid {
    data1: 0x8561_1e73,
    data2: 0x70a9,
    data3: 0x490e,
    data4: [0x96, 0x14, 0xa9, 0xe3, 0x02, 0x77, 0x79, 0x04],
};
const IID_D3D11ON12_DEVICE1: Guid = Guid {
    data1: 0xbdb6_4df4,
    data2: 0xea2f,
    data3: 0x4c70,
    data4: [0xb8, 0x61, 0xaa, 0xab, 0x12, 0x58, 0xbb, 0x5d],
};
const IID_D3D11ON12_DEVICE2: Guid = Guid {
    data1: 0xdc90_f331,
    data2: 0x4740,
    data3: 0x43fa,
    data4: [0x86, 0x6e, 0x67, 0xf1, 0x2c, 0xb5, 0x82, 0x23],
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

struct ComOut(*mut c_void);

impl ComOut {
    fn new() -> Self {
        Self(ptr::null_mut())
    }

    fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }

    fn is_non_null(&self) -> bool {
        !self.0.is_null()
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for ComOut {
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
struct CommandQueueDesc {
    type_: i32,
    priority: i32,
    flags: i32,
    node_mask: u32,
}

#[repr(C)]
struct HeapProperties {
    type_: i32,
    cpu_page_property: i32,
    memory_pool_preference: i32,
    creation_node_mask: u32,
    visible_node_mask: u32,
}

#[repr(C)]
struct SampleDesc {
    count: u32,
    quality: u32,
}

#[repr(C)]
struct ResourceDesc {
    dimension: i32,
    alignment: u64,
    width: u64,
    height: u32,
    depth_or_array_size: u16,
    mip_levels: u16,
    format: i32,
    sample_desc: SampleDesc,
    layout: i32,
    flags: i32,
}

#[repr(C)]
struct D3D11ResourceFlags {
    bind_flags: u32,
    misc_flags: u32,
    cpu_access_flags: u32,
    structure_byte_stride: u32,
}

#[test]
fn d3d11on12_create_wrap_acquire_unwrap_and_return_resources() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_d3d11on12) = d3d11.proc(b"D3D11On12CreateDevice\0") else {
        eprintln!("skipped: D3D11On12CreateDevice entrypoint is unavailable");
        return;
    };
    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        eprintln!("skipped: optional d3d12.dll is unavailable");
        return;
    };
    let Some(create_d3d12) = d3d12.proc(b"D3D12CreateDevice\0") else {
        eprintln!("skipped: D3D12CreateDevice entrypoint is unavailable");
        return;
    };
    let dxgi = Module::load(b"dxgi.dll\0")
        .unwrap_or_else(|| panic!("required DXGI runtime is unavailable"));
    let create_factory = dxgi
        .proc(b"CreateDXGIFactory1\0")
        .unwrap_or_else(|| panic!("required CreateDXGIFactory1 entrypoint is unavailable"));

    type CreateFactory = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> i32;
    type EnumWarpAdapter =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    type CreateD3D12 =
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> i32;
    type CreateCommandQueue = unsafe extern "system" fn(
        *mut c_void,
        *const CommandQueueDesc,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    type CreateD3D11On12 = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const u32,
        u32,
        *const *mut c_void,
        u32,
        u32,
        *mut *mut c_void,
        *mut *mut c_void,
        *mut u32,
    ) -> i32;
    type CreateCommittedResource = unsafe extern "system" fn(
        *mut c_void,
        *const HeapProperties,
        u32,
        *const ResourceDesc,
        u32,
        *const c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    type CreateWrappedResource = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const D3D11ResourceFlags,
        u32,
        u32,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    type WrappedResources = unsafe extern "system" fn(*mut c_void, *const *mut c_void, u32);
    type GetD3D12Device =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    type UnwrapUnderlyingResource = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    type ReturnUnderlyingResource = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        u32,
        *mut u64,
        *const *mut c_void,
    ) -> i32;
    type CreateFence =
        unsafe extern "system" fn(*mut c_void, u64, u32, *const Guid, *mut *mut c_void) -> i32;
    type QueueSignal = unsafe extern "system" fn(*mut c_void, *mut c_void, u64) -> i32;
    type QueryInterface =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;

    let create_factory: CreateFactory = unsafe { transmute(create_factory) };
    let create_d3d12: CreateD3D12 = unsafe { transmute(create_d3d12) };
    let create_d3d11on12: CreateD3D11On12 = unsafe { transmute(create_d3d11on12) };

    let mut factory = ComOut::new();
    let hr = unsafe { create_factory(&IID_DXGI_FACTORY4, factory.as_mut_ptr()) };
    assert!(hr >= 0, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
    assert!(
        factory.is_non_null(),
        "CreateDXGIFactory1 succeeded with a null factory"
    );

    // IDXGIFactory4::EnumWarpAdapter is vtable slot 27.
    let factory_vtable = unsafe { *(factory.as_ptr() as *mut *const *const c_void) };
    let enum_warp_adapter: EnumWarpAdapter = unsafe { transmute(*factory_vtable.add(27)) };
    let mut adapter = ComOut::new();
    let hr =
        unsafe { enum_warp_adapter(factory.as_ptr(), &IID_DXGI_ADAPTER, adapter.as_mut_ptr()) };
    assert!(
        hr >= 0,
        "IDXGIFactory4::EnumWarpAdapter failed: HRESULT {hr:#010x}"
    );
    assert!(
        adapter.is_non_null(),
        "EnumWarpAdapter succeeded with a null adapter"
    );

    let mut d3d12_device = ComOut::new();
    let hr = unsafe {
        create_d3d12(
            adapter.as_ptr(),
            0xb000, // D3D_FEATURE_LEVEL_11_0
            &IID_D3D12_DEVICE,
            d3d12_device.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "D3D12CreateDevice (WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(
        d3d12_device.is_non_null(),
        "D3D12CreateDevice succeeded with a null device"
    );

    // ID3D12Device::CreateCommandQueue is vtable slot 8.
    let d3d12_vtable = unsafe { *(d3d12_device.as_ptr() as *mut *const *const c_void) };
    let create_command_queue: CreateCommandQueue = unsafe { transmute(*d3d12_vtable.add(8)) };
    let queue_desc = CommandQueueDesc {
        type_: 0, // D3D12_COMMAND_LIST_TYPE_DIRECT
        priority: 0,
        flags: 0,
        node_mask: 0,
    };
    let mut queue = ComOut::new();
    let hr = unsafe {
        create_command_queue(
            d3d12_device.as_ptr(),
            &queue_desc,
            &IID_D3D12_COMMAND_QUEUE,
            queue.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Device::CreateCommandQueue failed: HRESULT {hr:#010x}"
    );
    assert!(
        queue.is_non_null(),
        "CreateCommandQueue succeeded with a null queue"
    );

    // Create a small default-heap buffer, which is valid for the base wrapped-resource methods.
    let d3d12_vtable = unsafe { *(d3d12_device.as_ptr() as *mut *const *const c_void) };
    let create_committed_resource: CreateCommittedResource =
        unsafe { transmute(*d3d12_vtable.add(27)) };
    let heap_properties = HeapProperties {
        type_: 1, // D3D12_HEAP_TYPE_DEFAULT
        cpu_page_property: 0,
        memory_pool_preference: 0,
        creation_node_mask: 1,
        visible_node_mask: 1,
    };
    let buffer_desc = ResourceDesc {
        dimension: 1, // D3D12_RESOURCE_DIMENSION_BUFFER
        alignment: 0,
        width: 256,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: 0, // DXGI_FORMAT_UNKNOWN
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: 1, // D3D12_TEXTURE_LAYOUT_ROW_MAJOR
        flags: 0,
    };
    let mut buffer = ComOut::new();
    let hr = unsafe {
        create_committed_resource(
            d3d12_device.as_ptr(),
            &heap_properties,
            0,
            &buffer_desc,
            0, // D3D12_RESOURCE_STATE_COMMON
            ptr::null(),
            &IID_D3D12_RESOURCE,
            buffer.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Device::CreateCommittedResource(buffer) failed: HRESULT {hr:#010x}"
    );
    assert!(
        buffer.is_non_null(),
        "CreateCommittedResource(buffer) succeeded with a null resource"
    );

    let queues = [queue.as_ptr()];
    let mut d3d11_device = ComOut::new();
    let mut immediate_context = ComOut::new();
    let mut chosen_feature_level = 0;
    let hr = unsafe {
        create_d3d11on12(
            d3d12_device.as_ptr(),
            0,
            ptr::null(),
            0,
            queues.as_ptr(),
            queues.len() as u32,
            0,
            d3d11_device.as_mut_ptr(),
            immediate_context.as_mut_ptr(),
            &mut chosen_feature_level,
        )
    };
    assert!(hr >= 0, "D3D11On12CreateDevice failed: HRESULT {hr:#010x}");
    assert!(
        d3d11_device.is_non_null(),
        "D3D11On12CreateDevice returned a null device"
    );
    assert!(
        immediate_context.is_non_null(),
        "D3D11On12CreateDevice returned a null immediate context"
    );
    assert_ne!(
        chosen_feature_level, 0,
        "D3D11On12CreateDevice returned no feature level"
    );

    // Query the base IID separately for CreateWrappedResource/Acquire/Release.
    let d3d11_vtable = unsafe { *(d3d11_device.as_ptr() as *mut *const *const c_void) };
    let query_interface: QueryInterface = unsafe { transmute(*d3d11_vtable) };
    let mut on12_base = ComOut::new();
    let hr = unsafe {
        query_interface(
            d3d11_device.as_ptr(),
            &IID_D3D11ON12_DEVICE,
            on12_base.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "QueryInterface(ID3D11On12Device) failed: HRESULT {hr:#010x}"
    );
    assert!(
        on12_base.is_non_null(),
        "QueryInterface succeeded with a null ID3D11On12Device"
    );

    // ID3D11On12Device methods and slots are verified against d3d11on12.h.
    let on12_vtable = unsafe { *(on12_base.as_ptr() as *mut *const *const c_void) };
    let create_wrapped_resource: CreateWrappedResource = unsafe { transmute(*on12_vtable.add(3)) };
    let release_wrapped_resources: WrappedResources = unsafe { transmute(*on12_vtable.add(4)) };
    let acquire_wrapped_resources: WrappedResources = unsafe { transmute(*on12_vtable.add(5)) };
    let resource_flags = D3D11ResourceFlags {
        bind_flags: 0,
        misc_flags: 0,
        cpu_access_flags: 0,
        structure_byte_stride: 0,
    };
    let mut wrapped_buffer = ComOut::new();
    let hr = unsafe {
        create_wrapped_resource(
            on12_base.as_ptr(),
            buffer.as_ptr(),
            &resource_flags,
            0,
            0,
            &IID_D3D11_RESOURCE,
            wrapped_buffer.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11On12Device::CreateWrappedResource(buffer) failed: HRESULT {hr:#010x}"
    );
    assert!(
        wrapped_buffer.is_non_null(),
        "CreateWrappedResource(buffer) succeeded with a null resource"
    );
    let wrapped_buffer_array = [wrapped_buffer.as_ptr()];
    unsafe {
        acquire_wrapped_resources(
            on12_base.as_ptr(),
            wrapped_buffer_array.as_ptr(),
            wrapped_buffer_array.len() as u32,
        );
        release_wrapped_resources(
            on12_base.as_ptr(),
            wrapped_buffer_array.as_ptr(),
            wrapped_buffer_array.len() as u32,
        );
    }

    // GetD3D12Device is declared by ID3D11On12Device1, not the base interface.
    let mut on12_device1 = ComOut::new();
    let hr = unsafe {
        query_interface(
            d3d11_device.as_ptr(),
            &IID_D3D11ON12_DEVICE1,
            on12_device1.as_mut_ptr(),
        )
    };
    if hr == 0x8000_4002u32 as i32 {
        eprintln!("skipped ID3D11On12Device1::GetD3D12Device: optional interface unavailable");
    } else {
        assert!(
            hr >= 0,
            "QueryInterface(ID3D11On12Device1) failed: HRESULT {hr:#010x}"
        );
        assert!(
            on12_device1.is_non_null(),
            "QueryInterface succeeded with a null ID3D11On12Device1"
        );
        let device1_vtable = unsafe { *(on12_device1.as_ptr() as *mut *const *const c_void) };
        let get_d3d12_device: GetD3D12Device = unsafe { transmute(*device1_vtable.add(6)) };
        let mut returned_d3d12_device = ComOut::new();
        let hr = unsafe {
            get_d3d12_device(
                on12_device1.as_ptr(),
                &IID_D3D12_DEVICE,
                returned_d3d12_device.as_mut_ptr(),
            )
        };
        assert!(
            hr >= 0,
            "ID3D11On12Device1::GetD3D12Device failed: HRESULT {hr:#010x}"
        );
        assert!(
            returned_d3d12_device.is_non_null(),
            "GetD3D12Device succeeded with a null device"
        );
    }

    // ID3D11On12Device2 adds unwrapping/returning. Buffers are explicitly not
    // supported by UnwrapUnderlyingResource, so use a minimal 1x1 texture there.
    let mut on12_device2 = ComOut::new();
    let hr = unsafe {
        query_interface(
            d3d11_device.as_ptr(),
            &IID_D3D11ON12_DEVICE2,
            on12_device2.as_mut_ptr(),
        )
    };
    if hr == 0x8000_4002u32 as i32 {
        eprintln!("skipped ID3D11On12Device2 methods: optional interface unavailable");
    } else {
        assert!(
            hr >= 0,
            "QueryInterface(ID3D11On12Device2) failed: HRESULT {hr:#010x}"
        );
        assert!(
            on12_device2.is_non_null(),
            "QueryInterface succeeded with a null ID3D11On12Device2"
        );

        let texture_desc = ResourceDesc {
            dimension: 3, // D3D12_RESOURCE_DIMENSION_TEXTURE2D
            alignment: 0,
            width: 1,
            height: 1,
            depth_or_array_size: 1,
            mip_levels: 1,
            format: 28, // DXGI_FORMAT_R8G8B8A8_UNORM
            sample_desc: SampleDesc {
                count: 1,
                quality: 0,
            },
            layout: 0, // D3D12_TEXTURE_LAYOUT_UNKNOWN
            flags: 0,
        };
        let mut texture = ComOut::new();
        let hr = unsafe {
            create_committed_resource(
                d3d12_device.as_ptr(),
                &heap_properties,
                0,
                &texture_desc,
                0,
                ptr::null(),
                &IID_D3D12_RESOURCE,
                texture.as_mut_ptr(),
            )
        };
        assert!(
            hr >= 0,
            "ID3D12Device::CreateCommittedResource(texture) failed: HRESULT {hr:#010x}"
        );
        assert!(
            texture.is_non_null(),
            "CreateCommittedResource(texture) succeeded with a null resource"
        );

        let mut wrapped_texture = ComOut::new();
        let hr = unsafe {
            create_wrapped_resource(
                on12_base.as_ptr(),
                texture.as_ptr(),
                &resource_flags,
                0,
                0,
                &IID_D3D11_RESOURCE,
                wrapped_texture.as_mut_ptr(),
            )
        };
        assert!(
            hr >= 0,
            "ID3D11On12Device::CreateWrappedResource(texture) failed: HRESULT {hr:#010x}"
        );
        assert!(
            wrapped_texture.is_non_null(),
            "CreateWrappedResource(texture) succeeded with a null resource"
        );

        // Create the completion fence before checking the resource out, then signal it
        // on the same queue after the unwrap as required by ReturnUnderlyingResource.
        let create_fence: CreateFence = unsafe { transmute(*d3d12_vtable.add(36)) };
        let mut fence = ComOut::new();
        let hr = unsafe {
            create_fence(
                d3d12_device.as_ptr(),
                0,
                0,
                &IID_D3D12_FENCE,
                fence.as_mut_ptr(),
            )
        };
        assert!(
            hr >= 0,
            "ID3D12Device::CreateFence failed: HRESULT {hr:#010x}"
        );
        assert!(
            fence.is_non_null(),
            "CreateFence succeeded with a null fence"
        );

        // ID3D11On12Device2::UnwrapUnderlyingResource is vtable slot 7.
        let device2_vtable = unsafe { *(on12_device2.as_ptr() as *mut *const *const c_void) };
        let unwrap_underlying_resource: UnwrapUnderlyingResource =
            unsafe { transmute(*device2_vtable.add(7)) };
        let mut unwrapped_texture = ComOut::new();
        let hr = unsafe {
            unwrap_underlying_resource(
                on12_device2.as_ptr(),
                wrapped_texture.as_ptr(),
                queue.as_ptr(),
                &IID_D3D12_RESOURCE,
                unwrapped_texture.as_mut_ptr(),
            )
        };
        assert!(
            hr >= 0,
            "ID3D11On12Device2::UnwrapUnderlyingResource failed: HRESULT {hr:#010x}"
        );
        assert!(
            unwrapped_texture.is_non_null(),
            "UnwrapUnderlyingResource succeeded with a null resource"
        );

        let queue_vtable = unsafe { *(queue.as_ptr() as *mut *const *const c_void) };
        let queue_signal: QueueSignal = unsafe { transmute(*queue_vtable.add(14)) };
        let mut signal_value = 1u64;
        let signal_hr = unsafe { queue_signal(queue.as_ptr(), fence.as_ptr(), signal_value) };
        let return_underlying_resource: ReturnUnderlyingResource =
            unsafe { transmute(*device2_vtable.add(8)) };
        let fence_ptrs = [fence.as_ptr()];
        let return_hr = if signal_hr >= 0 {
            unsafe {
                return_underlying_resource(
                    on12_device2.as_ptr(),
                    wrapped_texture.as_ptr(),
                    1,
                    &mut signal_value,
                    fence_ptrs.as_ptr(),
                )
            }
        } else {
            // Keep the API object checked in even if signaling failed; still fail below.
            unsafe {
                return_underlying_resource(
                    on12_device2.as_ptr(),
                    wrapped_texture.as_ptr(),
                    0,
                    ptr::null_mut(),
                    ptr::null(),
                )
            }
        };
        assert!(
            signal_hr >= 0,
            "ID3D12CommandQueue::Signal failed: HRESULT {signal_hr:#010x}"
        );
        assert!(
            return_hr >= 0,
            "ID3D11On12Device2::ReturnUnderlyingResource failed: HRESULT {return_hr:#010x}"
        );
    }
}
