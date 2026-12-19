//! Native D3D11 Texture2D unordered-access-view clears using WARP.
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

#[repr(C)]
struct SampleDesc {
    count: u32,
    quality: u32,
}

// D3D11_TEXTURE2D_DESC field order and widths from d3d11.h.
#[repr(C)]
struct Texture2DDesc {
    width: u32,
    height: u32,
    mip_levels: u32,
    array_size: u32,
    format: i32,
    sample_desc: SampleDesc,
    usage: i32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
}

#[repr(C)]
struct BufferDesc {
    byte_width: u32,
    usage: i32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
    structure_byte_stride: u32,
}

#[repr(C)]
struct SubresourceData {
    system_memory: *const c_void,
    system_memory_pitch: u32,
    system_memory_slice_pitch: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct BufferUav {
    first_element: u32,
    num_elements: u32,
    flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Texture1DUav {
    mip_slice: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Texture1DArrayUav {
    mip_slice: u32,
    first_array_slice: u32,
    array_size: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Texture2DUav {
    mip_slice: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Texture2DArrayUav {
    mip_slice: u32,
    first_array_slice: u32,
    array_size: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Texture3DUav {
    mip_slice: u32,
    first_w_slice: u32,
    w_size: u32,
}

// D3D11_UNORDERED_ACCESS_VIEW_DESC's anonymous union from d3d11.h.
#[repr(C)]
union UavView {
    buffer: BufferUav,
    texture1d: Texture1DUav,
    texture1d_array: Texture1DArrayUav,
    texture2d: Texture2DUav,
    texture2d_array: Texture2DArrayUav,
    texture3d: Texture3DUav,
}

// D3D11_UNORDERED_ACCESS_VIEW_DESC field order and widths from d3d11.h.
#[repr(C)]
struct UnorderedAccessViewDesc {
    format: i32,
    view_dimension: i32,
    view: UavView,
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

type CreateTexture2D = unsafe extern "system" fn(
    *mut c_void,
    *const Texture2DDesc,
    *const c_void,
    *mut *mut c_void,
) -> i32;
type CreateUnorderedAccessView = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *const UnorderedAccessViewDesc,
    *mut *mut c_void,
) -> i32;
type ClearUnorderedAccessViewUint = unsafe extern "system" fn(*mut c_void, *mut c_void, *const u32);
type ClearUnorderedAccessViewFloat =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *const f32);
type Flush = unsafe extern "system" fn(*mut c_void);

// ID3D11Device: CreateTexture2D is slot 5 and CreateUnorderedAccessView is
// slot 8, with Texture3D and ShaderResourceView occupying slots 6 and 7.
#[repr(C)]
struct DeviceVTable {
    methods_before_texture2d: [*const c_void; 5],
    create_texture2d: CreateTexture2D,
    methods_between_texture2d_and_uav: [*const c_void; 2],
    create_unordered_access_view: CreateUnorderedAccessView,
}

// ID3D11DeviceContext: ClearUnorderedAccessViewUint is slot 51,
// ClearUnorderedAccessViewFloat is slot 52, and Flush is slot 111.
#[repr(C)]
struct DeviceContextVTable {
    methods_before_clear_uav_uint: [*const c_void; 51],
    clear_unordered_access_view_uint: ClearUnorderedAccessViewUint,
    clear_unordered_access_view_float: ClearUnorderedAccessViewFloat,
    methods_between_clear_and_flush: [*const c_void; 58],
    flush: Flush,
}

const _: () = {
    assert!(size_of::<SampleDesc>() == 8);
    assert!(size_of::<Texture2DDesc>() == 44);
    assert!(offset_of!(Texture2DDesc, width) == 0);
    assert!(offset_of!(Texture2DDesc, height) == 4);
    assert!(offset_of!(Texture2DDesc, mip_levels) == 8);
    assert!(offset_of!(Texture2DDesc, array_size) == 12);
    assert!(offset_of!(Texture2DDesc, format) == 16);
    assert!(offset_of!(Texture2DDesc, sample_desc) == 20);
    assert!(offset_of!(Texture2DDesc, usage) == 28);
    assert!(offset_of!(Texture2DDesc, bind_flags) == 32);
    assert!(offset_of!(Texture2DDesc, cpu_access_flags) == 36);
    assert!(offset_of!(Texture2DDesc, misc_flags) == 40);

    assert!(size_of::<BufferUav>() == 12);
    assert!(offset_of!(BufferUav, first_element) == 0);
    assert!(offset_of!(BufferUav, num_elements) == 4);
    assert!(offset_of!(BufferUav, flags) == 8);
    assert!(size_of::<Texture1DUav>() == 4);
    assert!(offset_of!(Texture1DUav, mip_slice) == 0);
    assert!(size_of::<Texture1DArrayUav>() == 12);
    assert!(offset_of!(Texture1DArrayUav, mip_slice) == 0);
    assert!(offset_of!(Texture1DArrayUav, first_array_slice) == 4);
    assert!(offset_of!(Texture1DArrayUav, array_size) == 8);
    assert!(size_of::<Texture2DUav>() == 4);
    assert!(offset_of!(Texture2DUav, mip_slice) == 0);
    assert!(size_of::<Texture2DArrayUav>() == 12);
    assert!(offset_of!(Texture2DArrayUav, mip_slice) == 0);
    assert!(offset_of!(Texture2DArrayUav, first_array_slice) == 4);
    assert!(offset_of!(Texture2DArrayUav, array_size) == 8);
    assert!(size_of::<Texture3DUav>() == 12);
    assert!(offset_of!(Texture3DUav, mip_slice) == 0);
    assert!(offset_of!(Texture3DUav, first_w_slice) == 4);
    assert!(offset_of!(Texture3DUav, w_size) == 8);
    assert!(size_of::<UavView>() == 12);
    assert!(size_of::<UnorderedAccessViewDesc>() == 20);
    assert!(offset_of!(UnorderedAccessViewDesc, format) == 0);
    assert!(offset_of!(UnorderedAccessViewDesc, view_dimension) == 4);
    assert!(offset_of!(UnorderedAccessViewDesc, view) == 8);

    assert!(offset_of!(DeviceVTable, create_texture2d) == 5 * size_of::<*const c_void>());
    assert!(
        offset_of!(DeviceVTable, create_unordered_access_view) == 8 * size_of::<*const c_void>()
    );
    assert!(
        offset_of!(DeviceContextVTable, clear_unordered_access_view_uint)
            == 51 * size_of::<*const c_void>()
    );
    assert!(
        offset_of!(DeviceContextVTable, clear_unordered_access_view_float)
            == 52 * size_of::<*const c_void>()
    );
    assert!(offset_of!(DeviceContextVTable, flush) == 111 * size_of::<*const c_void>());
};

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;
const D3D11_USAGE_DEFAULT: i32 = 0;
const D3D11_BIND_UNORDERED_ACCESS: u32 = 0x80;
const DXGI_FORMAT_R32_FLOAT: i32 = 41;
const DXGI_FORMAT_R32_UINT: i32 = 42;

#[test]
fn d3d11_warp_texture2d_uav_float_and_uint_clear() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    // SAFETY: the resolved export has D3D11CreateDevice's d3d11.h signature.
    let create_device: D3d11CreateDevice = unsafe { transmute(create_device) };

    let mut device = ComPtr::null();
    let mut context = ComPtr::null();
    let mut feature_level = 0;
    // SAFETY: pointers and arguments match D3D11CreateDevice; null adapter plus
    // D3D_DRIVER_TYPE_WARP selects WARP.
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

    let device_vtable =
        unsafe { &*(*(device.as_ptr() as *mut *const *const c_void)).cast::<DeviceVTable>() };
    let context_vtable = unsafe {
        &*(*(context.as_ptr() as *mut *const *const c_void)).cast::<DeviceContextVTable>()
    };

    let cases = [
        ("R32_FLOAT", DXGI_FORMAT_R32_FLOAT),
        ("R32_UINT", DXGI_FORMAT_R32_UINT),
    ];

    for (name, format) in cases {
        let desc = Texture2DDesc {
            width: 8,
            height: 4,
            mip_levels: 1,
            array_size: 1,
            format,
            sample_desc: SampleDesc {
                count: 1,
                quality: 0,
            },
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_UNORDERED_ACCESS,
            cpu_access_flags: 0,
            misc_flags: 0,
        };
        let mut texture = ComPtr::null();
        // SAFETY: desc has the d3d11.h layout; a default-usage texture needs no
        // initial data, and texture owns the returned COM reference.
        let hr = unsafe {
            (device_vtable.create_texture2d)(
                device.as_ptr(),
                &desc,
                ptr::null(),
                texture.as_mut_ptr(),
            )
        };
        assert!(hr >= 0, "{name} CreateTexture2D failed: HRESULT {hr:#010x}");
        assert!(
            !texture.is_null(),
            "{name} CreateTexture2D succeeded with a null ID3D11Texture2D"
        );

        // Null requests the runtime's default UAV descriptor for the texture.
        let mut uav = ComPtr::null();
        // SAFETY: texture is a live ID3D11Resource; null selects its default
        // UAV descriptor, and uav is a writable COM output.
        let hr = unsafe {
            (device_vtable.create_unordered_access_view)(
                device.as_ptr(),
                texture.as_ptr(),
                ptr::null(),
                uav.as_mut_ptr(),
            )
        };
        assert!(
            hr >= 0,
            "{name} CreateUnorderedAccessView failed: HRESULT {hr:#010x}"
        );
        assert!(
            !uav.is_null(),
            "{name} CreateUnorderedAccessView succeeded with a null UAV"
        );

        // d3d11.h declares both clear values as pointers to four UINTs/FLOATs.
        // R32_UINT uses integer clear values; R32_FLOAT uses finite FLOATs.
        if format == DXGI_FORMAT_R32_UINT {
            let uint_clear = [17_u32, 29, 43, 61];
            // SAFETY: context and UAV are live; uint_clear contains four
            // readable UINTs. This only issues a clear, without readback.
            unsafe {
                (context_vtable.clear_unordered_access_view_uint)(
                    context.as_ptr(),
                    uav.as_ptr(),
                    uint_clear.as_ptr(),
                );
            }
        } else {
            let float_clear = [0.125_f32, 0.25, 0.5, 1.0];
            // SAFETY: context and UAV are live; all four clear values are
            // finite FLOATs. This only issues a clear, without readback.
            unsafe {
                (context_vtable.clear_unordered_access_view_float)(
                    context.as_ptr(),
                    uav.as_ptr(),
                    float_clear.as_ptr(),
                );
            }
        }
    }

    // SAFETY: context remains live; Flush has no additional arguments.
    unsafe { (context_vtable.flush)(context.as_ptr()) };
}

#[test]
fn d3d11_warp_copy_structure_count_from_append_uav() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    // SAFETY: this export has D3D11CreateDevice's d3d11.h signature.
    let create_device: D3d11CreateDevice = unsafe { transmute(create_device) };

    let mut device = ComPtr::null();
    let mut context = ComPtr::null();
    let mut feature_level = 0;
    // SAFETY: a null adapter plus WARP selects the software device.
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
    assert!(!device.is_null(), "D3D11CreateDevice returned null device");
    assert!(
        !context.is_null(),
        "D3D11CreateDevice returned null context"
    );
    assert_ne!(
        feature_level, 0,
        "D3D11CreateDevice returned no feature level"
    );

    type CreateBuffer = unsafe extern "system" fn(
        *mut c_void,
        *const BufferDesc,
        *const SubresourceData,
        *mut *mut c_void,
    ) -> i32;
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    // ID3D11Device::CreateBuffer and CreateUnorderedAccessView are slots 3 and 8.
    let create_buffer: CreateBuffer = unsafe { transmute(*device_vtable.add(3)) };
    let create_uav: CreateUnorderedAccessView = unsafe { transmute(*device_vtable.add(8)) };

    let structured_buffer_desc = BufferDesc {
        byte_width: 16,
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: D3D11_BIND_UNORDERED_ACCESS,
        cpu_access_flags: 0,
        misc_flags: 0x40, // D3D11_RESOURCE_MISC_BUFFER_STRUCTURED
        structure_byte_stride: 4,
    };
    let mut structured_buffer = ComPtr::null();
    // SAFETY: four 4-byte elements form a valid structured buffer with UAV binding.
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &structured_buffer_desc,
            ptr::null(),
            structured_buffer.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateBuffer(structured) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !structured_buffer.is_null(),
        "CreateBuffer(structured) returned null"
    );

    let append_uav_desc = UnorderedAccessViewDesc {
        format: 0,         // DXGI_FORMAT_UNKNOWN for structured buffers
        view_dimension: 1, // D3D11_UAV_DIMENSION_BUFFER
        view: UavView {
            buffer: BufferUav {
                first_element: 0,
                num_elements: 4,
                flags: 2, // D3D11_BUFFER_UAV_FLAG_APPEND
            },
        },
    };
    let mut append_uav = ComPtr::null();
    // SAFETY: this buffer UAV describes all four structured elements with an append counter.
    let hr = unsafe {
        create_uav(
            device.as_ptr(),
            structured_buffer.as_ptr(),
            &append_uav_desc,
            append_uav.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateUnorderedAccessView(APPEND) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !append_uav.is_null(),
        "CreateUnorderedAccessView returned null"
    );

    const DRAW_ARGS: [u32; 4] = [0, 1, 0, 0];
    let destination_desc = BufferDesc {
        byte_width: 16,
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: 1, // D3D11_BIND_VERTEX_BUFFER
        cpu_access_flags: 0,
        misc_flags: 0x10, // D3D11_RESOURCE_MISC_DRAWINDIRECT_ARGS
        structure_byte_stride: 0,
    };
    let destination_data = SubresourceData {
        system_memory: DRAW_ARGS.as_ptr().cast(),
        system_memory_pitch: 0,
        system_memory_slice_pitch: 0,
    };
    let mut destination = ComPtr::null();
    // SAFETY: this 16-byte vertex/indirect-args buffer is valid for CopyStructureCount.
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &destination_desc,
            &destination_data,
            destination.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "CreateBuffer(destination) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !destination.is_null(),
        "CreateBuffer(destination) returned null"
    );

    type SetComputeUavs =
        unsafe extern "system" fn(*mut c_void, u32, u32, *const *mut c_void, *const u32);
    type CopyStructureCount = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut c_void);
    let context_vtable = unsafe { *(context.as_ptr() as *mut *const *const c_void) };
    // d3d11.h: CSSetUnorderedAccessViews=68, CopyStructureCount=49, Flush=111.
    let set_compute_uavs: SetComputeUavs = unsafe { transmute(*context_vtable.add(68)) };
    let copy_structure_count: CopyStructureCount = unsafe { transmute(*context_vtable.add(49)) };
    let flush: Flush = unsafe { transmute(*context_vtable.add(111)) };
    let append_uav_ptr = append_uav.as_ptr();
    let initial_count = 3_u32;
    // Set the append counter to a valid element count, copy it to byte offset
    // zero of the indirect-args buffer, then submit the commands.
    unsafe {
        set_compute_uavs(context.as_ptr(), 0, 1, &append_uav_ptr, &initial_count);
        copy_structure_count(
            context.as_ptr(),
            destination.as_ptr(),
            0,
            append_uav.as_ptr(),
        );
        flush(context.as_ptr());
    }
}
