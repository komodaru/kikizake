//! A real CPU-to-GPU-to-CPU buffer transfer through a D3D11 WARP device.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can
//! skip this integration test. API signatures, descriptors, and vtable slots
//! follow d3d11.h.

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

// D3D11_BUFFER_DESC field order and widths from d3d11.h.
#[repr(C)]
struct BufferDesc {
    byte_width: u32,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
    structure_byte_stride: u32,
}

// D3D11_MAPPED_SUBRESOURCE from d3d11.h.
#[repr(C)]
struct MappedSubresource {
    data: *mut c_void,
    row_pitch: u32,
    depth_pitch: u32,
}

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;
const D3D11_USAGE_DEFAULT: u32 = 0;
const D3D11_USAGE_STAGING: u32 = 3;
const D3D11_BIND_VERTEX_BUFFER: u32 = 0x1;
const D3D11_CPU_ACCESS_READ: u32 = 0x20000;
const D3D11_MAP_READ: u32 = 1;

// D3D11CreateDevice from d3d11.h.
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

// ID3D11Device::CreateBuffer from d3d11.h.
type CreateBuffer = unsafe extern "system" fn(
    *mut c_void,
    *const BufferDesc,
    *const c_void,
    *mut *mut c_void,
) -> i32;

// ID3D11DeviceContext signatures from d3d11.h.
type Map = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    u32,
    u32,
    u32,
    *mut MappedSubresource,
) -> i32;
type Unmap = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);
type CopyResource = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void);
type UpdateSubresource = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    u32,
    *const c_void,
    *const c_void,
    u32,
    u32,
);

/// A successful Map(READ) is paired with Unmap, including during unwinding.
struct MappedRead {
    context: *mut c_void,
    resource: *mut c_void,
    data: *const u8,
    unmap: Unmap,
}

impl MappedRead {
    fn bytes(&self, len: usize) -> &[u8] {
        // SAFETY: the successful Map keeps this resource mapped and D3D11
        // guarantees the mapped buffer memory is readable until Unmap.
        unsafe { std::slice::from_raw_parts(self.data, len) }
    }
}

impl Drop for MappedRead {
    fn drop(&mut self) {
        unsafe {
            (self.unmap)(self.context, self.resource, 0);
        }
    }
}

#[test]
fn d3d11_warp_default_to_staging_buffer_round_trip_preserves_bytes() {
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
    let mut context = ComPtr::new();
    let mut feature_level = 0;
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
        device.is_non_null(),
        "D3D11CreateDevice returned a null device"
    );
    assert!(
        context.is_non_null(),
        "D3D11CreateDevice returned a null immediate context"
    );
    assert_ne!(
        feature_level, 0,
        "D3D11CreateDevice returned no feature level"
    );

    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    // ID3D11Device::CreateBuffer is the fourth declared method after IUnknown,
    // hence vtable slot 3.
    let create_buffer: CreateBuffer = unsafe { transmute(*device_vtable.add(3)) };

    const BYTE_COUNT: usize = 64;
    const INPUT: [u8; BYTE_COUNT] = [
        0x00, 0x01, 0x02, 0x03, 0x10, 0x11, 0x12, 0x13, 0x20, 0x21, 0x22, 0x23, 0x30, 0x31, 0x32,
        0x33, 0x40, 0x41, 0x42, 0x43, 0x50, 0x51, 0x52, 0x53, 0x60, 0x61, 0x62, 0x63, 0x70, 0x71,
        0x72, 0x73, 0x80, 0x81, 0x82, 0x83, 0x90, 0x91, 0x92, 0x93, 0xa0, 0xa1, 0xa2, 0xa3, 0xb0,
        0xb1, 0xb2, 0xb3, 0xc0, 0xc1, 0xc2, 0xc3, 0xd0, 0xd1, 0xd2, 0xd3, 0xe0, 0xe1, 0xe2, 0xe3,
        0xf0, 0xf1, 0xf2, 0xf3,
    ];

    // A DEFAULT vertex buffer is writable through UpdateSubresource; the
    // matching STAGING buffer is CPU-readable and has no bind flags. These
    // documented descriptors also satisfy CopyResource's matching dimensions.
    let source_desc = BufferDesc {
        byte_width: BYTE_COUNT as u32,
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: D3D11_BIND_VERTEX_BUFFER,
        cpu_access_flags: 0,
        misc_flags: 0,
        structure_byte_stride: 0,
    };
    let staging_desc = BufferDesc {
        byte_width: BYTE_COUNT as u32,
        usage: D3D11_USAGE_STAGING,
        bind_flags: 0,
        cpu_access_flags: D3D11_CPU_ACCESS_READ,
        misc_flags: 0,
        structure_byte_stride: 0,
    };

    let mut source = ComPtr::new();
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &source_desc,
            ptr::null(),
            source.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateBuffer(DEFAULT) failed: HRESULT {hr:#010x}"
    );
    assert!(source.is_non_null(), "CreateBuffer(DEFAULT) returned null");

    let mut staging = ComPtr::new();
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &staging_desc,
            ptr::null(),
            staging.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateBuffer(STAGING) failed: HRESULT {hr:#010x}"
    );
    assert!(staging.is_non_null(), "CreateBuffer(STAGING) returned null");

    let context_vtable = unsafe { *(context.as_ptr() as *mut *const *const c_void) };
    // d3d11.h's ID3D11DeviceContext declaration puts Map and Unmap at slots
    // 14 and 15, and CopyResource and UpdateSubresource at slots 47 and 48.
    let map: Map = unsafe { transmute(*context_vtable.add(14)) };
    let unmap: Unmap = unsafe { transmute(*context_vtable.add(15)) };
    let copy_resource: CopyResource = unsafe { transmute(*context_vtable.add(47)) };
    let update_subresource: UpdateSubresource = unsafe { transmute(*context_vtable.add(48)) };

    // For a buffer, d3d11.h's UpdateSubresource parameters use subresource 0,
    // a null destination box, and ignored row/depth pitches (zero here).
    unsafe {
        update_subresource(
            context.as_ptr(),
            source.as_ptr(),
            0,
            ptr::null(),
            INPUT.as_ptr().cast(),
            0,
            0,
        );
        // Commands submitted to one immediate context retain order. Map(READ)
        // on the staging resource waits for the preceding copy to complete.
        copy_resource(context.as_ptr(), staging.as_ptr(), source.as_ptr());
    }

    let mut mapped = MappedSubresource {
        data: ptr::null_mut(),
        row_pitch: 0,
        depth_pitch: 0,
    };
    let hr = unsafe {
        map(
            context.as_ptr(),
            staging.as_ptr(),
            0,
            D3D11_MAP_READ,
            0,
            &mut mapped,
        )
    };
    assert!(
        hr >= 0,
        "ID3D11DeviceContext::Map(READ) failed: HRESULT {hr:#010x}"
    );
    let mapped = MappedRead {
        context: context.as_ptr(),
        resource: staging.as_ptr(),
        data: mapped.data.cast(),
        unmap,
    };
    assert!(
        !mapped.data.is_null(),
        "Map(READ) succeeded with a null mapped pointer"
    );
    assert_eq!(
        mapped.bytes(BYTE_COUNT),
        INPUT,
        "CPU→GPU→CPU buffer round trip changed the input bytes"
    );
}
