//! Shared dynamically loaded Direct3D 9 fixtures for the native integration tests.
//!
//! The layouts and vtable slots in this module follow d3d9.h/d3d9types.h. Each
//! tests/*.rs integration test is a separate crate, so the module is included
//! directly by the tests that need it.

#![allow(dead_code)]

use std::ffi::c_void;
use std::mem::transmute_copy;
use std::ptr;

pub type HResult = i32;

pub const S_OK: HResult = 0;
pub const S_FALSE: HResult = 1;
pub const D3DERR_INVALIDCALL: HResult = 0x8876_086c_u32 as HResult;
pub const D3DERR_NOTAVAILABLE: HResult = 0x8876_086a_u32 as HResult;
pub const D3DERR_NOTFOUND: HResult = 0x8876_0866_u32 as HResult;
pub const D3DERR_DEVICELOST: HResult = 0x8876_0868_u32 as HResult;

pub const D3D_SDK_VERSION: u32 = 32;
pub const D3DADAPTER_DEFAULT: u32 = 0;
pub const D3DDEVTYPE_HAL: u32 = 1;
pub const D3DCREATE_SOFTWARE_VERTEXPROCESSING: u32 = 0x20;
pub const D3DCREATE_ENABLE_PRESENTSTATS: u32 = 0x4000;
pub const D3DSWAPEFFECT_DISCARD: u32 = 1;
pub const D3DSWAPEFFECT_FLIPEX: u32 = 5;
pub const D3DBACKBUFFER_TYPE_MONO: u32 = 0;

pub const D3DFMT_UNKNOWN: u32 = 0;
pub const D3DFMT_A8R8G8B8: u32 = 21;
pub const D3DFMT_X8R8G8B8: u32 = 22;
pub const D3DFMT_D16: u32 = 80;
pub const D3DFMT_INDEX16: u32 = 101;
pub const D3DFMT_A1: u32 = 118;

pub const D3DPOOL_DEFAULT: u32 = 0;
pub const D3DPOOL_MANAGED: u32 = 1;
pub const D3DPOOL_SYSTEMMEM: u32 = 2;
pub const D3DPOOL_SCRATCH: u32 = 3;

pub const D3DUSAGE_WRITEONLY: u32 = 0x0000_0008;
pub const D3DUSAGE_SOFTWAREPROCESSING: u32 = 0x0000_0010;
pub const D3DUSAGE_DYNAMIC: u32 = 0x0000_0200;
pub const D3DUSAGE_AUTOGENMIPMAP: u32 = 0x0000_0400;

pub const D3DPT_TRIANGLELIST: u32 = 4;
pub const D3DFVF_XYZ: u32 = 0x0002;
pub const D3DDECLTYPE_FLOAT3: u8 = 2;
pub const D3DDECLTYPE_UNUSED: u8 = 17;
pub const D3DDECLMETHOD_DEFAULT: u8 = 0;
pub const D3DDECLUSAGE_POSITION: u8 = 0;

pub const D3DQUERYTYPE_EVENT: u32 = 8;
pub const D3DISSUE_END: u32 = 1;
pub const D3DGETDATA_FLUSH: u32 = 1;

pub const D3DTEXF_POINT: u32 = 1;
pub const D3DTEXF_LINEAR: u32 = 2;
pub const D3DTS_WORLD: u32 = 256;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: *mut c_void,
        menu: *mut c_void,
        instance: *mut c_void,
        param: *mut c_void,
    ) -> *mut c_void;
    fn DestroyWindow(window: *mut c_void) -> i32;
}

/// Owns a d3d9.dll reference while COM objects created from it are alive.
pub struct Runtime(*mut c_void);

impl Runtime {
    pub fn load() -> Option<Self> {
        let name = [b'd' as u16, b'3' as u16, b'd' as u16, b'9' as u16, 0];
        // SAFETY: name is a valid NUL-terminated UTF-16 library name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    pub unsafe fn export<T: Copy>(&self, name: &'static [u8]) -> Option<T> {
        // SAFETY: the caller promises that T is the export's documented signature.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            // SAFETY: T is selected by the caller for this exact export.
            Some(unsafe { transmute_copy::<*mut c_void, T>(&address) })
        }
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this handle came from LoadLibraryW and is released once.
            unsafe {
                FreeLibrary(self.0);
            }
        }
    }
}

/// Owns one COM interface reference.
pub struct ComPtr(*mut c_void);

impl ComPtr {
    pub fn new(ptr: *mut c_void) -> Self {
        Self(ptr)
    }

    pub fn null() -> Self {
        Self(ptr::null_mut())
    }

    pub fn as_ptr(&self) -> *mut c_void {
        self.0
    }

    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }

    pub fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        debug_assert!(
            self.0.is_null(),
            "COM output would overwrite a live reference"
        );
        &raw mut self.0
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this is a live COM reference owned by this wrapper; Release is slot 2.
            unsafe {
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    vtable_method(self.0, 2);
                release(self.0);
            }
        }
    }
}

/// Read one method from a COM vtable as its documented function type.
pub unsafe fn vtable_method<T: Copy>(object: *mut c_void, slot: usize) -> T {
    // SAFETY: the caller supplies a live COM interface and a documented slot.
    let table = unsafe { *(object as *mut *const *const c_void) };
    // SAFETY: the slot is in range and T is that entry's documented signature.
    let address = unsafe { *table.add(slot) };
    // SAFETY: the vtable entry has the selected ABI and signature.
    unsafe { transmute_copy::<*const c_void, T>(&address) }
}

/// A hidden popup window. It exists so Present/Reset tests never paint on the
/// user's desktop while still providing a valid window handle.
pub struct HiddenWindow(*mut c_void);

impl HiddenWindow {
    pub fn create() -> Option<Self> {
        const WS_POPUP: u32 = 0x8000_0000;
        const WS_DISABLED: u32 = 0x0800_0000;
        let class = [
            b'S' as u16,
            b't' as u16,
            b'a' as u16,
            b't' as u16,
            b'i' as u16,
            b'c' as u16,
            0,
        ];
        let title = [b'k' as u16, b'z' as u16, 0];
        // SAFETY: null selects the current module instance.
        let instance = unsafe { GetModuleHandleW(ptr::null()) };
        // SAFETY: STATIC is a predefined system class; no WS_VISIBLE style is set.
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_DISABLED,
                0,
                0,
                1,
                1,
                ptr::null_mut(),
                ptr::null_mut(),
                instance,
                ptr::null_mut(),
            )
        };
        (!window.is_null()).then_some(Self(window))
    }

    pub fn hwnd(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for HiddenWindow {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this window was created and is destroyed on the same test thread.
            unsafe {
                DestroyWindow(self.0);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

pub const IID_IDIRECT3D9EX: Guid = Guid {
    data1: 0x0217_7241,
    data2: 0x69fc,
    data3: 0x400c,
    data4: [0x8f, 0xf1, 0x93, 0xa4, 0x4d, 0xf6, 0x86, 0x1d],
};
pub const IID_IDIRECT3DDEVICE9: Guid = Guid {
    data1: 0xd022_3b96,
    data2: 0xbf7a,
    data3: 0x43fd,
    data4: [0x92, 0xbd, 0xa4, 0x3b, 0x0d, 0x82, 0xb9, 0xeb],
};
pub const IID_IDIRECT3DTEXTURE9: Guid = Guid {
    data1: 0x85c3_1227,
    data2: 0x3de5,
    data3: 0x4f00,
    data4: [0x9b, 0x3a, 0xf1, 0x1a, 0xc3, 0x8c, 0x18, 0xb5],
};
pub const IID_IDIRECT3DVOLUMETEXTURE9: Guid = Guid {
    data1: 0x2518_526c,
    data2: 0xe789,
    data3: 0x4111,
    data4: [0xa7, 0xb9, 0x47, 0xef, 0x32, 0x8d, 0x13, 0xe6],
};
pub const IID_IDIRECT3DSWAPCHAIN9EX: Guid = Guid {
    data1: 0x9188_6caf,
    data2: 0x1c3d,
    data3: 0x4d2e,
    data4: [0xa0, 0xab, 0x3e, 0x4c, 0x7d, 0x8d, 0x33, 0x03],
};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Box3d {
    pub left: u32,
    pub top: u32,
    pub front: u32,
    pub right: u32,
    pub bottom: u32,
    pub back: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct PresentParameters {
    pub back_buffer_width: u32,
    pub back_buffer_height: u32,
    pub back_buffer_format: u32,
    pub back_buffer_count: u32,
    pub multi_sample_type: u32,
    pub multi_sample_quality: u32,
    pub swap_effect: u32,
    pub device_window: *mut c_void,
    pub windowed: i32,
    pub enable_auto_depth_stencil: i32,
    pub auto_depth_stencil_format: u32,
    pub flags: u32,
    pub fullscreen_refresh_rate: u32,
    pub presentation_interval: u32,
}

impl PresentParameters {
    pub fn windowed(window: *mut c_void, width: u32, height: u32) -> Self {
        Self {
            back_buffer_width: width,
            back_buffer_height: height,
            back_buffer_format: D3DFMT_UNKNOWN,
            back_buffer_count: 1,
            multi_sample_type: 0,
            multi_sample_quality: 0,
            swap_effect: D3DSWAPEFFECT_DISCARD,
            device_window: window,
            windowed: 1,
            enable_auto_depth_stencil: 0,
            auto_depth_stencil_format: D3DFMT_UNKNOWN,
            flags: 0,
            fullscreen_refresh_rate: 0,
            presentation_interval: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayMode {
    pub width: u32,
    pub height: u32,
    pub refresh_rate: u32,
    pub format: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayModeEx {
    pub size: u32,
    pub width: u32,
    pub height: u32,
    pub refresh_rate: u32,
    pub format: u32,
    pub scan_line_ordering: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayModeFilter {
    pub size: u32,
    pub format: u32,
    pub scan_line_ordering: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Luid {
    pub low_part: u32,
    pub high_part: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RasterStatus {
    pub in_vblank: u32,
    pub scan_line: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GammaRamp {
    pub red: [u16; 256],
    pub green: [u16; 256],
    pub blue: [u16; 256],
}

impl Default for GammaRamp {
    fn default() -> Self {
        let mut ramp = Self {
            red: [0; 256],
            green: [0; 256],
            blue: [0; 256],
        };
        for index in 0..256 {
            let value = (index * 257) as u16;
            ramp.red[index] = value;
            ramp.green[index] = value;
            ramp.blue[index] = value;
        }
        ramp
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Matrix {
    pub m: [[f32; 4]; 4],
}

impl Matrix {
    pub fn identity() -> Self {
        Self {
            m: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Viewport {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub min_z: f32,
    pub max_z: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorValue {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Material {
    pub diffuse: ColorValue,
    pub ambient: ColorValue,
    pub specular: ColorValue,
    pub emissive: ColorValue,
    pub power: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Light {
    pub light_type: u32,
    pub diffuse: ColorValue,
    pub specular: ColorValue,
    pub ambient: ColorValue,
    pub position: Vector,
    pub direction: Vector,
    pub range: f32,
    pub falloff: f32,
    pub attenuation0: f32,
    pub attenuation1: f32,
    pub attenuation2: f32,
    pub theta: f32,
    pub phi: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClipStatus {
    pub clip_union: u32,
    pub clip_intersection: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertexElement {
    pub stream: u16,
    pub offset: u16,
    pub element_type: u8,
    pub method: u8,
    pub usage: u8,
    pub usage_index: u8,
}

impl VertexElement {
    pub const END: Self = Self {
        stream: 0xff,
        offset: 0,
        element_type: D3DDECLTYPE_UNUSED,
        method: 0,
        usage: 0,
        usage_index: 0,
    };
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct SurfaceDesc {
    pub format: u32,
    pub resource_type: u32,
    pub usage: u32,
    pub pool: u32,
    pub multi_sample_type: u32,
    pub multi_sample_quality: u32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct VolumeDesc {
    pub format: u32,
    pub resource_type: u32,
    pub usage: u32,
    pub pool: u32,
    pub width: u32,
    pub height: u32,
    pub depth: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct VertexBufferDesc {
    pub format: u32,
    pub resource_type: u32,
    pub usage: u32,
    pub pool: u32,
    pub size: u32,
    pub fvf: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct IndexBufferDesc {
    pub format: u32,
    pub resource_type: u32,
    pub usage: u32,
    pub pool: u32,
    pub size: u32,
}

#[repr(C)]
#[derive(Default)]
pub struct LockedRect {
    pub pitch: i32,
    pub bits: *mut c_void,
}

#[repr(C)]
#[derive(Default)]
pub struct LockedBox {
    pub row_pitch: i32,
    pub slice_pitch: i32,
    pub bits: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PresentStats {
    pub present_count: u32,
    pub present_refresh_count: u32,
    pub sync_refresh_count: u32,
    pub sync_qpc_time: i64,
    pub sync_gpu_time: i64,
}

/// D3DCAPS9 is 304 bytes in the pinned SDK. Only the first fields are used by
/// these smoke tests, but the output allocation must have the full size.
#[repr(C, align(4))]
#[derive(Clone, Copy, Debug)]
pub struct Caps9 {
    pub words: [u32; 76],
}

impl Default for Caps9 {
    fn default() -> Self {
        Self { words: [0; 76] }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectPatchInfo {
    pub start_vertex_offset_width: u32,
    pub start_vertex_offset_height: u32,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub basis: u32,
    pub degree: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriPatchInfo {
    pub start_vertex_offset: u32,
    pub num_vertices: u32,
    pub basis: u32,
    pub degree: u32,
}

type QueryInterface =
    unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
type CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    *mut c_void,
    u32,
    *mut PresentParameters,
    *mut *mut c_void,
) -> HResult;
type CreateDeviceEx = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    *mut c_void,
    u32,
    *mut PresentParameters,
    *mut DisplayModeEx,
    *mut *mut c_void,
) -> HResult;
type Direct3DCreate9 = unsafe extern "system" fn(u32) -> *mut c_void;
type Direct3DCreate9Ex = unsafe extern "system" fn(u32, *mut *mut c_void) -> HResult;

pub type CreateTexture = unsafe extern "system" fn(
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
pub type CreateVolumeTexture = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;
pub type CreateCubeTexture = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;
pub type CreateVertexBuffer = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;
pub type CreateIndexBuffer = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;
pub type CreateRenderTarget = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
    i32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;
pub type CreateDepthStencilSurface = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    u32,
    i32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;
pub type CreateOffscreenPlainSurface = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;
pub type CreateAdditionalSwapChain =
    unsafe extern "system" fn(*mut c_void, *mut PresentParameters, *mut *mut c_void) -> HResult;
pub type CreateVertexDeclaration =
    unsafe extern "system" fn(*mut c_void, *const VertexElement, *mut *mut c_void) -> HResult;
pub type CreateStateBlock =
    unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult;
pub type CreateShader =
    unsafe extern "system" fn(*mut c_void, *const u32, *mut *mut c_void) -> HResult;
pub type CreateQuery = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult;
pub type GetSwapChain = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureError {
    RuntimeUnavailable,
    EntryPointUnavailable,
    InterfaceUnavailable,
    WindowUnavailable,
    CreateDeviceFailed(HResult),
    DeviceUnavailable,
}

/// Field order is significant: COM references drop before the window and DLL.
pub struct ClassicFixture {
    pub device: ComPtr,
    pub d3d9: ComPtr,
    pub window: HiddenWindow,
    pub runtime: Runtime,
    pub present: PresentParameters,
}

/// Field order is significant: COM references drop before the window and DLL.
pub struct ExFixture {
    pub device: ComPtr,
    pub d3d9ex: ComPtr,
    pub window: HiddenWindow,
    pub runtime: Runtime,
    pub present: PresentParameters,
}

pub fn classic_fixture() -> Result<ClassicFixture, FixtureError> {
    let runtime = Runtime::load().ok_or(FixtureError::RuntimeUnavailable)?;
    // SAFETY: runtime owns a live d3d9.dll and the export name is NUL-terminated.
    let create9: Direct3DCreate9 = unsafe { runtime.export(b"Direct3DCreate9\0") }
        .ok_or(FixtureError::EntryPointUnavailable)?;
    // SAFETY: D3D_SDK_VERSION is Direct3DCreate9's documented SDK version.
    let d3d9 = ComPtr::new(unsafe { create9(D3D_SDK_VERSION) });
    if d3d9.is_null() {
        return Err(FixtureError::InterfaceUnavailable);
    }
    let window = HiddenWindow::create().ok_or(FixtureError::WindowUnavailable)?;
    let mut present = PresentParameters::windowed(window.hwnd(), 1, 1);
    // SAFETY: d3d9 is live and CreateDevice is slot 16 in IDirect3D9's vtable.
    let create_device: CreateDevice = unsafe { vtable_method(d3d9.as_ptr(), 16) };
    let mut device = ComPtr::null();
    // SAFETY: present is writable, window is live, and device receives the COM output.
    let hr = unsafe {
        create_device(
            d3d9.as_ptr(),
            D3DADAPTER_DEFAULT,
            D3DDEVTYPE_HAL,
            window.hwnd(),
            D3DCREATE_SOFTWARE_VERTEXPROCESSING,
            &mut present,
            device.as_mut_ptr(),
        )
    };
    if hr < 0 {
        return Err(FixtureError::CreateDeviceFailed(hr));
    }
    if device.is_null() {
        return Err(FixtureError::DeviceUnavailable);
    }
    Ok(ClassicFixture {
        device,
        d3d9,
        window,
        runtime,
        present,
    })
}

pub fn ex_fixture() -> Result<ExFixture, FixtureError> {
    let runtime = Runtime::load().ok_or(FixtureError::RuntimeUnavailable)?;
    // SAFETY: runtime owns a live d3d9.dll and the export name is NUL-terminated.
    let create9ex: Direct3DCreate9Ex = unsafe { runtime.export(b"Direct3DCreate9Ex\0") }
        .ok_or(FixtureError::EntryPointUnavailable)?;
    let mut d3d9ex = ComPtr::null();
    // SAFETY: d3d9ex receives the documented output interface pointer.
    let hr = unsafe { create9ex(D3D_SDK_VERSION, d3d9ex.as_mut_ptr()) };
    if hr < 0 {
        return Err(FixtureError::CreateDeviceFailed(hr));
    }
    if d3d9ex.is_null() {
        return Err(FixtureError::InterfaceUnavailable);
    }
    let window = HiddenWindow::create().ok_or(FixtureError::WindowUnavailable)?;
    let mut present = PresentParameters::windowed(window.hwnd(), 1, 1);
    // FLIPEX is the swap effect for which the runtime maintains frame statistics.
    present.swap_effect = D3DSWAPEFFECT_FLIPEX;
    // SAFETY: d3d9ex is live and CreateDeviceEx is slot 20 in IDirect3D9Ex.
    let create_device_ex: CreateDeviceEx = unsafe { vtable_method(d3d9ex.as_ptr(), 20) };
    let mut device = ComPtr::null();
    // SAFETY: null fullscreen display parameters select the documented windowed path.
    let hr = unsafe {
        create_device_ex(
            d3d9ex.as_ptr(),
            D3DADAPTER_DEFAULT,
            D3DDEVTYPE_HAL,
            window.hwnd(),
            D3DCREATE_SOFTWARE_VERTEXPROCESSING | D3DCREATE_ENABLE_PRESENTSTATS,
            &mut present,
            ptr::null_mut(),
            device.as_mut_ptr(),
        )
    };
    if hr < 0 {
        return Err(FixtureError::CreateDeviceFailed(hr));
    }
    if device.is_null() {
        return Err(FixtureError::DeviceUnavailable);
    }
    Ok(ExFixture {
        device,
        d3d9ex,
        window,
        runtime,
        present,
    })
}

pub unsafe fn query_interface(object: *mut c_void, iid: &Guid) -> (HResult, ComPtr) {
    // SAFETY: QueryInterface is IUnknown slot 0 on every live COM object.
    let query: QueryInterface = unsafe { vtable_method(object, 0) };
    let mut output = ComPtr::null();
    // SAFETY: iid is a valid GUID and output receives the documented interface pointer.
    let hr = unsafe { query(object, iid, output.as_mut_ptr()) };
    (hr, output)
}

macro_rules! create_wrapper {
    ($name:ident, $slot:expr, $ty:ty, ($($arg:ident : $argty:ty),*)) => {
        pub unsafe fn $name(device: *mut c_void, $($arg: $argty),*) -> (HResult, ComPtr) {
            // SAFETY: the caller supplies a live IDirect3DDevice9-compatible interface.
            let method: $ty = unsafe { vtable_method(device, $slot) };
            let mut output = ComPtr::null();
            // SAFETY: arguments are forwarded to the documented creation method;
            // output receives the created interface or remains null on failure.
            let hr = unsafe { method(device, $($arg),*, output.as_mut_ptr(), ptr::null_mut()) };
            (hr, output)
        }
    };
}

create_wrapper!(create_texture, 23, CreateTexture, (width: u32, height: u32, levels: u32, usage: u32, format: u32, pool: u32));
create_wrapper!(create_volume_texture, 24, CreateVolumeTexture, (width: u32, height: u32, depth: u32, levels: u32, usage: u32, format: u32, pool: u32));
create_wrapper!(create_cube_texture, 25, CreateCubeTexture, (edge_length: u32, levels: u32, usage: u32, format: u32, pool: u32));
create_wrapper!(create_vertex_buffer, 26, CreateVertexBuffer, (length: u32, usage: u32, fvf: u32, pool: u32));
create_wrapper!(create_index_buffer, 27, CreateIndexBuffer, (length: u32, usage: u32, format: u32, pool: u32));
create_wrapper!(create_render_target, 28, CreateRenderTarget, (width: u32, height: u32, format: u32, multi_sample_type: u32, multi_sample_quality: u32, lockable: i32));
create_wrapper!(create_depth_stencil_surface, 29, CreateDepthStencilSurface, (width: u32, height: u32, format: u32, multi_sample_type: u32, multi_sample_quality: u32, discard: i32));
create_wrapper!(create_offscreen_plain_surface, 36, CreateOffscreenPlainSurface, (width: u32, height: u32, format: u32, pool: u32));

pub unsafe fn create_additional_swap_chain(
    device: *mut c_void,
    parameters: *mut PresentParameters,
) -> (HResult, ComPtr) {
    // SAFETY: the caller supplies a live IDirect3DDevice9-compatible interface.
    let method: CreateAdditionalSwapChain = unsafe { vtable_method(device, 13) };
    let mut output = ComPtr::null();
    // SAFETY: parameters is a valid presentation-parameters object and output receives the chain.
    let hr = unsafe { method(device, parameters, output.as_mut_ptr()) };
    (hr, output)
}

pub unsafe fn create_vertex_declaration(
    device: *mut c_void,
    elements: *const VertexElement,
) -> (HResult, ComPtr) {
    // SAFETY: the caller supplies a live IDirect3DDevice9-compatible interface.
    let method: CreateVertexDeclaration = unsafe { vtable_method(device, 86) };
    let mut output = ComPtr::null();
    // SAFETY: elements is a D3DVERTEXELEMENT9 array terminated by D3DDECL_END.
    let hr = unsafe { method(device, elements, output.as_mut_ptr()) };
    (hr, output)
}

pub unsafe fn create_state_block(device: *mut c_void, block_type: u32) -> (HResult, ComPtr) {
    // SAFETY: the caller supplies a live IDirect3DDevice9-compatible interface.
    let method: CreateStateBlock = unsafe { vtable_method(device, 59) };
    let mut output = ComPtr::null();
    // SAFETY: block_type is a D3DSTATEBLOCKTYPE value and output receives the state block.
    let hr = unsafe { method(device, block_type, output.as_mut_ptr()) };
    (hr, output)
}

pub unsafe fn create_vertex_shader(device: *mut c_void, bytecode: *const u32) -> (HResult, ComPtr) {
    // SAFETY: the caller supplies a live IDirect3DDevice9-compatible interface.
    let method: CreateShader = unsafe { vtable_method(device, 91) };
    let mut output = ComPtr::null();
    // SAFETY: bytecode is a NUL-free DWORD token stream ending in D3DVSD_END.
    let hr = unsafe { method(device, bytecode, output.as_mut_ptr()) };
    (hr, output)
}

pub unsafe fn create_pixel_shader(device: *mut c_void, bytecode: *const u32) -> (HResult, ComPtr) {
    // SAFETY: the caller supplies a live IDirect3DDevice9-compatible interface.
    let method: CreateShader = unsafe { vtable_method(device, 106) };
    let mut output = ComPtr::null();
    // SAFETY: bytecode is a DWORD token stream ending in D3DPS_END.
    let hr = unsafe { method(device, bytecode, output.as_mut_ptr()) };
    (hr, output)
}

pub unsafe fn create_query(device: *mut c_void, query_type: u32) -> (HResult, ComPtr) {
    // SAFETY: the caller supplies a live IDirect3DDevice9-compatible interface.
    let method: CreateQuery = unsafe { vtable_method(device, 118) };
    let mut output = ComPtr::null();
    // SAFETY: query_type is a D3DQUERYTYPE value and output receives the query.
    let hr = unsafe { method(device, query_type, output.as_mut_ptr()) };
    (hr, output)
}

pub unsafe fn get_swap_chain(device: *mut c_void, index: u32) -> (HResult, ComPtr) {
    // SAFETY: the caller supplies a live IDirect3DDevice9-compatible interface.
    let method: GetSwapChain = unsafe { vtable_method(device, 14) };
    let mut output = ComPtr::null();
    // SAFETY: output receives the documented swap-chain interface reference.
    let hr = unsafe { method(device, index, output.as_mut_ptr()) };
    (hr, output)
}
