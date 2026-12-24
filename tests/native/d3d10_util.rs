//! Standalone helpers for the Direct3D 10 native smoke tests.
//!
//! The runtime DLLs deliberately stay loaded for the lifetime of the test process: COM
//! objects created through them can outlive any local `Module` value, and unloading their
//! implementation DLL before the final `Release` would be unsafe.

#![allow(dead_code)]

use std::{ffi::c_void, mem::transmute_copy, ptr};

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

pub const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Guid {
    Guid {
        data1,
        data2,
        data3,
        data4,
    }
}

pub const IID_ID3D10_MULTITHREAD: Guid = guid(
    0x9b7e4e00,
    0x342c,
    0x4106,
    [0xa1, 0x9f, 0x4f, 0x27, 0x04, 0xf6, 0x89, 0xf0],
);
pub const IID_ID3D10_DEBUG: Guid = guid(
    0x9b7e4e01,
    0x342c,
    0x4106,
    [0xa1, 0x9f, 0x4f, 0x27, 0x04, 0xf6, 0x89, 0xf0],
);
pub const IID_ID3D10_SWITCH_TO_REF: Guid = guid(
    0x9b7e4e02,
    0x342c,
    0x4106,
    [0xa1, 0x9f, 0x4f, 0x27, 0x04, 0xf6, 0x89, 0xf0],
);
pub const IID_ID3D10_INFO_QUEUE: Guid = guid(
    0x1b940b17,
    0x2642,
    0x4d1f,
    [0xab, 0x1f, 0xb9, 0x9b, 0xad, 0x0c, 0x39, 0x5f],
);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

pub fn resolve<T: Copy>(address: *mut c_void) -> T {
    assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&address));
    unsafe { transmute_copy(&address) }
}

pub struct Module(*mut c_void);

impl Module {
    pub fn load(name: &str) -> Option<Self> {
        let wide = wide(name);
        let module = unsafe { LoadLibraryW(wide.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    pub fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

pub struct ComPtr(pub *mut c_void);

impl ComPtr {
    pub fn null() -> Self {
        Self(ptr::null_mut())
    }

    pub fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }

    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }

    pub fn query_interface(&self, iid: &Guid) -> (i32, Self) {
        type QueryInterface =
            unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
        let query_interface: QueryInterface = unsafe { vtable(self.0, 0) };
        let mut result = Self::null();
        let hr = unsafe { query_interface(self.0, iid, result.as_mut_ptr()) };
        (hr, result)
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let release: unsafe extern "system" fn(*mut c_void) -> u32 = vtable(self.0, 2);
                release(self.0);
            }
        }
    }
}

/// Read a function pointer from a live COM interface's vtable.
///
/// # Safety
/// The caller must use the exact method slot and the documented function-pointer type.
pub unsafe fn vtable<T: Copy>(object: *mut c_void, slot: usize) -> T {
    assert!(!object.is_null());
    let table = unsafe { *(object as *mut *const *const c_void) };
    resolve(unsafe { *table.add(slot) } as *mut c_void)
}

pub type D3D10CreateDevice =
    unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32, u32, *mut *mut c_void) -> i32;
pub type D3D10CreateDevice1 = unsafe extern "system" fn(
    *mut c_void,
    u32,
    *mut c_void,
    u32,
    u32,
    u32,
    *mut *mut c_void,
) -> i32;

pub fn create_device() -> Option<ComPtr> {
    create_device_flags(0)
}

pub fn create_device_flags(flags: u32) -> Option<ComPtr> {
    let d3d10 = Module::load("d3d10.dll")?;
    let address = d3d10.proc(b"D3D10CreateDevice\0")?;
    let create: D3D10CreateDevice = resolve(address);
    let mut device = ComPtr::null();
    // D3D10_DRIVER_TYPE_WARP and D3D10_SDK_VERSION.
    let hr = unsafe {
        create(
            ptr::null_mut(),
            5,
            ptr::null_mut(),
            flags,
            29,
            device.as_mut_ptr(),
        )
    };
    (hr >= 0 && !device.is_null()).then_some(device)
}

pub fn create_device1(feature_level: u32) -> Option<ComPtr> {
    let d3d10 = Module::load("d3d10_1.dll")?;
    let address = d3d10.proc(b"D3D10CreateDevice1\0")?;
    let create: D3D10CreateDevice1 = resolve(address);
    let mut device = ComPtr::null();
    // D3D10_DRIVER_TYPE_WARP and D3D10_1_SDK_VERSION.
    let hr = unsafe {
        create(
            ptr::null_mut(),
            5,
            ptr::null_mut(),
            0,
            feature_level,
            0x20,
            device.as_mut_ptr(),
        )
    };
    (hr >= 0 && !device.is_null()).then_some(device)
}

pub fn blob_pointer(blob: &ComPtr) -> *const c_void {
    type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *const c_void;
    let get: GetBufferPointer = unsafe { vtable(blob.0, 3) };
    unsafe { get(blob.0) }
}

pub fn blob_size(blob: &ComPtr) -> usize {
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get: GetBufferSize = unsafe { vtable(blob.0, 4) };
    unsafe { get(blob.0) }
}

pub type CompileShader = unsafe extern "system" fn(
    *const u8,
    usize,
    *const u8,
    *const c_void,
    *mut c_void,
    *const u8,
    *const u8,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> i32;

pub fn compile_shader(
    source: &str,
    entry: &'static [u8],
    profile: &'static [u8],
    flags: u32,
) -> (i32, ComPtr, ComPtr) {
    let Some(d3d10) = Module::load("d3d10.dll") else {
        return (-1, ComPtr::null(), ComPtr::null());
    };
    let Some(address) = d3d10.proc(b"D3D10CompileShader\0") else {
        return (-1, ComPtr::null(), ComPtr::null());
    };
    let compile: CompileShader = resolve(address);
    let mut shader = ComPtr::null();
    let mut errors = ComPtr::null();
    let hr = unsafe {
        compile(
            source.as_ptr(),
            source.len(),
            c"memory.hlsl".as_ptr().cast(),
            ptr::null(),
            ptr::null_mut(),
            entry.as_ptr(),
            profile.as_ptr(),
            flags,
            shader.as_mut_ptr(),
            errors.as_mut_ptr(),
        )
    };
    (hr, shader, errors)
}

pub type CompileEffect = unsafe extern "system" fn(
    *const u8,
    usize,
    *const u8,
    *const c_void,
    *mut c_void,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> i32;

pub fn compile_effect(source: &str, hlsl_flags: u32, fx_flags: u32) -> (i32, ComPtr, ComPtr) {
    let Some(d3d10) = Module::load("d3d10.dll") else {
        return (-1, ComPtr::null(), ComPtr::null());
    };
    let Some(address) = d3d10.proc(b"D3D10CompileEffectFromMemory\0") else {
        return (-1, ComPtr::null(), ComPtr::null());
    };
    let compile: CompileEffect = resolve(address);
    let mut effect = ComPtr::null();
    let mut errors = ComPtr::null();
    let hr = unsafe {
        compile(
            source.as_ptr(),
            source.len(),
            c"memory.fx".as_ptr().cast(),
            ptr::null(),
            ptr::null_mut(),
            hlsl_flags,
            fx_flags,
            effect.as_mut_ptr(),
            errors.as_mut_ptr(),
        )
    };
    (hr, effect, errors)
}

pub fn create_effect(
    device: &ComPtr,
    compiled: &ComPtr,
    flags: u32,
    pool: *mut c_void,
) -> (i32, ComPtr) {
    let Some(d3d10) = Module::load("d3d10.dll") else {
        return (-1, ComPtr::null());
    };
    let Some(address) = d3d10.proc(b"D3D10CreateEffectFromMemory\0") else {
        return (-1, ComPtr::null());
    };
    type CreateEffect = unsafe extern "system" fn(
        *const c_void,
        usize,
        u32,
        *mut c_void,
        *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let create: CreateEffect = resolve(address);
    let mut effect = ComPtr::null();
    let hr = unsafe {
        create(
            blob_pointer(compiled),
            blob_size(compiled),
            flags,
            device.0,
            pool,
            effect.as_mut_ptr(),
        )
    };
    (hr, effect)
}

pub fn create_effect_pool(device: &ComPtr, compiled: &ComPtr) -> (i32, ComPtr) {
    let Some(d3d10) = Module::load("d3d10.dll") else {
        return (-1, ComPtr::null());
    };
    let Some(address) = d3d10.proc(b"D3D10CreateEffectPoolFromMemory\0") else {
        return (-1, ComPtr::null());
    };
    type CreatePool =
        unsafe extern "system" fn(*const c_void, usize, u32, *mut c_void, *mut *mut c_void) -> i32;
    let create: CreatePool = resolve(address);
    let mut pool = ComPtr::null();
    let hr = unsafe {
        create(
            blob_pointer(compiled),
            blob_size(compiled),
            0,
            device.0,
            pool.as_mut_ptr(),
        )
    };
    (hr, pool)
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BufferDesc {
    pub byte_width: u32,
    pub usage: u32,
    pub bind_flags: u32,
    pub cpu_access_flags: u32,
    pub misc_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Texture1DDesc {
    pub width: u32,
    pub mip_levels: u32,
    pub array_size: u32,
    pub format: u32,
    pub usage: u32,
    pub bind_flags: u32,
    pub cpu_access_flags: u32,
    pub misc_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SampleDesc {
    pub count: u32,
    pub quality: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Texture2DDesc {
    pub width: u32,
    pub height: u32,
    pub mip_levels: u32,
    pub array_size: u32,
    pub format: u32,
    pub sample_desc: SampleDesc,
    pub usage: u32,
    pub bind_flags: u32,
    pub cpu_access_flags: u32,
    pub misc_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Texture3DDesc {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub mip_levels: u32,
    pub format: u32,
    pub usage: u32,
    pub bind_flags: u32,
    pub cpu_access_flags: u32,
    pub misc_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlendDesc {
    pub alpha_to_coverage_enable: i32,
    pub blend_enable: [i32; 8],
    pub src_blend: u32,
    pub dest_blend: u32,
    pub blend_op: u32,
    pub src_blend_alpha: u32,
    pub dest_blend_alpha: u32,
    pub blend_op_alpha: u32,
    pub render_target_write_mask: [u8; 8],
}

impl Default for BlendDesc {
    fn default() -> Self {
        Self {
            alpha_to_coverage_enable: 0,
            blend_enable: [0; 8],
            src_blend: 2,
            dest_blend: 1,
            blend_op: 1,
            src_blend_alpha: 2,
            dest_blend_alpha: 1,
            blend_op_alpha: 1,
            render_target_write_mask: [15; 8],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DepthStencilDesc {
    pub depth_enable: i32,
    pub depth_write_mask: u32,
    pub depth_func: u32,
    pub stencil_enable: i32,
    pub stencil_read_mask: u8,
    pub stencil_write_mask: u8,
    pub front_stencil_fail_op: u32,
    pub front_stencil_depth_fail_op: u32,
    pub front_stencil_pass_op: u32,
    pub front_stencil_func: u32,
    pub back_stencil_fail_op: u32,
    pub back_stencil_depth_fail_op: u32,
    pub back_stencil_pass_op: u32,
    pub back_stencil_func: u32,
}

impl Default for DepthStencilDesc {
    fn default() -> Self {
        Self {
            depth_enable: 1,
            depth_write_mask: 1,
            depth_func: 2,
            stencil_enable: 0,
            stencil_read_mask: 0xff,
            stencil_write_mask: 0xff,
            front_stencil_fail_op: 1,
            front_stencil_depth_fail_op: 1,
            front_stencil_pass_op: 1,
            front_stencil_func: 1,
            back_stencil_fail_op: 1,
            back_stencil_depth_fail_op: 1,
            back_stencil_pass_op: 1,
            back_stencil_func: 1,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RasterizerDesc {
    pub fill_mode: u32,
    pub cull_mode: u32,
    pub front_counter_clockwise: i32,
    pub depth_bias: i32,
    pub depth_bias_clamp: f32,
    pub slope_scaled_depth_bias: f32,
    pub depth_clip_enable: i32,
    pub scissor_enable: i32,
    pub multisample_enable: i32,
    pub antialiased_line_enable: i32,
}

impl Default for RasterizerDesc {
    fn default() -> Self {
        Self {
            fill_mode: 3,
            cull_mode: 3,
            front_counter_clockwise: 0,
            depth_bias: 0,
            depth_bias_clamp: 0.0,
            slope_scaled_depth_bias: 0.0,
            depth_clip_enable: 1,
            scissor_enable: 0,
            multisample_enable: 0,
            antialiased_line_enable: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplerDesc {
    pub filter: u32,
    pub address_u: u32,
    pub address_v: u32,
    pub address_w: u32,
    pub mip_lod_bias: f32,
    pub max_anisotropy: u32,
    pub comparison_func: u32,
    pub border_color: [f32; 4],
    pub min_lod: f32,
    pub max_lod: f32,
}

impl Default for SamplerDesc {
    fn default() -> Self {
        Self {
            filter: 0x15,
            address_u: 1,
            address_v: 1,
            address_w: 1,
            mip_lod_bias: 0.0,
            max_anisotropy: 1,
            comparison_func: 1,
            border_color: [0.0; 4],
            min_lod: 0.0,
            max_lod: f32::MAX,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct QueryDesc {
    pub query: u32,
    pub misc_flags: u32,
}

pub fn create_buffer(device: &ComPtr, desc: &BufferDesc) -> (i32, ComPtr) {
    type CreateBuffer = unsafe extern "system" fn(
        *mut c_void,
        *const BufferDesc,
        *const c_void,
        *mut *mut c_void,
    ) -> i32;
    let create: CreateBuffer = unsafe { vtable(device.0, 71) };
    let mut buffer = ComPtr::null();
    let hr = unsafe { create(device.0, desc, ptr::null(), buffer.as_mut_ptr()) };
    (hr, buffer)
}

pub fn create_texture2d(device: &ComPtr, desc: &Texture2DDesc) -> (i32, ComPtr) {
    type CreateTexture2D = unsafe extern "system" fn(
        *mut c_void,
        *const Texture2DDesc,
        *const c_void,
        *mut *mut c_void,
    ) -> i32;
    let create: CreateTexture2D = unsafe { vtable(device.0, 73) };
    let mut texture = ComPtr::null();
    let hr = unsafe { create(device.0, desc, ptr::null(), texture.as_mut_ptr()) };
    (hr, texture)
}

pub fn texture2d_rtv_desc(width: u32, height: u32) -> Texture2DDesc {
    Texture2DDesc {
        width,
        height,
        mip_levels: 1,
        array_size: 1,
        format: 28, // DXGI_FORMAT_R8G8B8A8_UNORM
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        usage: 0,
        bind_flags: 0x20,
        cpu_access_flags: 0,
        misc_flags: 0,
    }
}

pub fn texture2d_srv_desc(width: u32, height: u32) -> Texture2DDesc {
    let mut desc = texture2d_rtv_desc(width, height);
    desc.bind_flags = 0x8;
    desc
}

pub fn texture2d_ds_desc(width: u32, height: u32) -> Texture2DDesc {
    let mut desc = texture2d_rtv_desc(width, height);
    desc.format = 45; // DXGI_FORMAT_D24_UNORM_S8_UINT
    desc.bind_flags = 0x40;
    desc
}

pub fn create_view(device: &ComPtr, slot: usize, resource: &ComPtr) -> (i32, ComPtr) {
    type CreateView =
        unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_void, *mut *mut c_void) -> i32;
    let create: CreateView = unsafe { vtable(device.0, slot) };
    let mut view = ComPtr::null();
    let hr = unsafe { create(device.0, resource.0, ptr::null(), view.as_mut_ptr()) };
    (hr, view)
}

pub fn create_state(device: &ComPtr, slot: usize, desc: *const c_void) -> (i32, ComPtr) {
    type CreateState =
        unsafe extern "system" fn(*mut c_void, *const c_void, *mut *mut c_void) -> i32;
    let create: CreateState = unsafe { vtable(device.0, slot) };
    let mut state = ComPtr::null();
    let hr = unsafe { create(device.0, desc, state.as_mut_ptr()) };
    (hr, state)
}
