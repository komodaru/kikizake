//! DirectDraw native-test helpers: dynamic loading, COM vtable entry points,
//! interface IDs and the small C layouts needed by the DirectDraw smoke tests.
//!
//! Each `tests/*.rs` integration test is its own crate, so this module is
//! compiled into the crate that includes it.

#![allow(dead_code)]

use std::{
    ffi::c_void,
    mem::{size_of, transmute_copy},
    ptr,
};

pub type HResult = i32;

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

pub type DirectDrawCreate =
    unsafe extern "system" fn(*mut c_void, *mut *mut c_void, *mut c_void) -> HResult;
pub type DirectDrawCreateClipper =
    unsafe extern "system" fn(u32, *mut *mut c_void, *mut c_void) -> HResult;
pub type DirectDrawCreateEx =
    unsafe extern "system" fn(*mut c_void, *mut *mut c_void, *const u8, *mut c_void) -> HResult;
pub type DeviceEnumCallback =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void) -> i32;
pub type DeviceEnumExCallback = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *mut c_void,
) -> i32;
pub type DirectDrawEnumerateA =
    unsafe extern "system" fn(DeviceEnumCallback, *mut c_void) -> HResult;
pub type DirectDrawEnumerateW =
    unsafe extern "system" fn(DeviceEnumCallback, *mut c_void) -> HResult;
pub type DirectDrawEnumerateExA =
    unsafe extern "system" fn(DeviceEnumExCallback, *mut c_void, u32) -> HResult;
pub type DirectDrawEnumerateExW =
    unsafe extern "system" fn(DeviceEnumExCallback, *mut c_void, u32) -> HResult;

pub struct Runtime(*mut c_void);

impl Runtime {
    pub fn load() -> Option<Self> {
        let name = [
            b'd' as u16,
            b'd' as u16,
            b'r' as u16,
            b'a' as u16,
            b'w' as u16,
            b'.' as u16,
            b'd' as u16,
            b'l' as u16,
            b'l' as u16,
            0,
        ];
        // SAFETY: name is a valid NUL-terminated UTF-16 library name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    pub unsafe fn symbol<T: Copy>(&self, name: &'static [u8]) -> Option<T> {
        // SAFETY: self owns a live module and name is NUL-terminated.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            // SAFETY: the caller selects the documented export signature.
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

pub struct ComPtr(pub *mut c_void);

impl ComPtr {
    pub fn null() -> Self {
        Self(ptr::null_mut())
    }

    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }

    pub fn as_usize(&self) -> usize {
        self.0 as usize
    }

    pub fn from_out(hr: i32, object: *mut c_void) -> Self {
        if hr == 0 { Self(object) } else { Self::null() }
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this is an owned COM interface; IUnknown::Release is slot 2.
            unsafe {
                vcall0(self.0, 2);
            }
        }
    }
}

unsafe fn vtable_method<T: Copy>(object: *mut c_void, slot: usize) -> T {
    // SAFETY: object is a live COM interface and slot is a declared method slot.
    let table = unsafe { *(object as *mut *const *const c_void) };
    // SAFETY: the caller selects a slot in the interface's vtable.
    let address = unsafe { *table.add(slot) };
    // SAFETY: the caller supplies the exact ABI type for the selected slot.
    unsafe { transmute_copy::<*const c_void, T>(&address) }
}

pub unsafe fn vcall0(object: *mut c_void, slot: usize) -> i32 {
    let method: unsafe extern "system" fn(*mut c_void) -> i32 =
        unsafe { vtable_method(object, slot) };
    // SAFETY: object and arguments are supplied by the caller for this method.
    unsafe { method(object) }
}

pub unsafe fn vcall1(object: *mut c_void, slot: usize, a: usize) -> i32 {
    let method: unsafe extern "system" fn(*mut c_void, usize) -> i32 =
        unsafe { vtable_method(object, slot) };
    // SAFETY: object and arguments are supplied by the caller for this method.
    unsafe { method(object, a) }
}

pub unsafe fn vcall2(object: *mut c_void, slot: usize, a: usize, b: usize) -> i32 {
    let method: unsafe extern "system" fn(*mut c_void, usize, usize) -> i32 =
        unsafe { vtable_method(object, slot) };
    // SAFETY: object and arguments are supplied by the caller for this method.
    unsafe { method(object, a, b) }
}

pub unsafe fn vcall3(object: *mut c_void, slot: usize, a: usize, b: usize, c: usize) -> i32 {
    let method: unsafe extern "system" fn(*mut c_void, usize, usize, usize) -> i32 =
        unsafe { vtable_method(object, slot) };
    // SAFETY: object and arguments are supplied by the caller for this method.
    unsafe { method(object, a, b, c) }
}

pub unsafe fn vcall4(
    object: *mut c_void,
    slot: usize,
    a: usize,
    b: usize,
    c: usize,
    d: usize,
) -> i32 {
    let method: unsafe extern "system" fn(*mut c_void, usize, usize, usize, usize) -> i32 =
        unsafe { vtable_method(object, slot) };
    // SAFETY: object and arguments are supplied by the caller for this method.
    unsafe { method(object, a, b, c, d) }
}

pub unsafe fn vcall5(
    object: *mut c_void,
    slot: usize,
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    e: usize,
) -> i32 {
    let method: unsafe extern "system" fn(*mut c_void, usize, usize, usize, usize, usize) -> i32 =
        unsafe { vtable_method(object, slot) };
    // SAFETY: object and arguments are supplied by the caller for this method.
    unsafe { method(object, a, b, c, d, e) }
}

pub const fn guid(a: u32, b: u16, c: u16, d: [u8; 8]) -> [u8; 16] {
    let a = a.to_le_bytes();
    let b = b.to_le_bytes();
    let c = c.to_le_bytes();
    [
        a[0], a[1], a[2], a[3], b[0], b[1], c[0], c[1], d[0], d[1], d[2], d[3], d[4], d[5], d[6],
        d[7],
    ]
}

pub const IID_IDIRECTDRAW: [u8; 16] = guid(
    0x6c14db80,
    0xa733,
    0x11ce,
    [0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60],
);
pub const IID_IDIRECTDRAW2: [u8; 16] = guid(
    0xb3a6f3e0,
    0x2b43,
    0x11cf,
    [0xa2, 0xde, 0x00, 0xaa, 0x00, 0xb9, 0x33, 0x56],
);
pub const IID_IDIRECTDRAW4: [u8; 16] = guid(
    0x9c59509a,
    0x39bd,
    0x11d1,
    [0x8c, 0x4a, 0x00, 0xc0, 0x4f, 0xd9, 0x30, 0xc5],
);
pub const IID_IDIRECTDRAW7: [u8; 16] = guid(
    0x15e65ec0,
    0x3b9c,
    0x11d2,
    [0xb9, 0x2f, 0x00, 0x60, 0x97, 0x97, 0xea, 0x5b],
);
pub const IID_IDIRECTDRAWSURFACE: [u8; 16] = guid(
    0x6c14db81,
    0xa733,
    0x11ce,
    [0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60],
);
pub const IID_IDIRECTDRAWSURFACE2: [u8; 16] = guid(
    0x57805885,
    0x6eec,
    0x11cf,
    [0x94, 0x41, 0xa8, 0x23, 0x03, 0xc1, 0x0e, 0x27],
);
pub const IID_IDIRECTDRAWSURFACE3: [u8; 16] = guid(
    0xda044e00,
    0x69b2,
    0x11d0,
    [0xa1, 0xd5, 0x00, 0xaa, 0x00, 0xb8, 0xdf, 0xbb],
);
pub const IID_IDIRECTDRAWSURFACE4: [u8; 16] = guid(
    0x0b2b8630,
    0xad35,
    0x11d0,
    [0x8e, 0xa6, 0x00, 0x60, 0x97, 0x97, 0xea, 0x5b],
);
pub const IID_IDIRECTDRAWSURFACE7: [u8; 16] = guid(
    0x06675a80,
    0x3b9b,
    0x11d2,
    [0xb9, 0x2f, 0x00, 0x60, 0x97, 0x97, 0xea, 0x5b],
);
pub const IID_IDIRECTDRAWPALETTE: [u8; 16] = guid(
    0x6c14db84,
    0xa733,
    0x11ce,
    [0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60],
);
pub const IID_IDIRECTDRAWCLIPPER: [u8; 16] = guid(
    0x6c14db85,
    0xa733,
    0x11ce,
    [0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60],
);
pub const IID_IDIRECTDRAWGAMMACONTROL: [u8; 16] = guid(
    0x69c11c3e,
    0xb46b,
    0x11d1,
    [0xad, 0x7a, 0x00, 0xc0, 0x4f, 0xc2, 0x9b, 0x4e],
);
pub const IID_IDIRECTDRAWCOLORCONTROL: [u8; 16] = guid(
    0x4b9f0ee0,
    0x0d7e,
    0x11d0,
    [0x9b, 0x06, 0x00, 0xa0, 0xc9, 0x03, 0xa3, 0xb8],
);
pub const IID_IDDVIDEOPORTCONTAINER: [u8; 16] = guid(
    0x6c142760,
    0xa733,
    0x11ce,
    [0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60],
);
pub const IID_IDIRECTDRAWVIDEOPORT: [u8; 16] = guid(
    0xb36d93e0,
    0x2b43,
    0x11cf,
    [0xa2, 0xde, 0x00, 0xaa, 0x00, 0xb9, 0x33, 0x56],
);
pub const IID_IDIRECTDRAWVIDEOPORTNOTIFY: [u8; 16] = guid(
    0xa655fb94,
    0x0589,
    0x4e57,
    [0xb3, 0x33, 0x56, 0x7a, 0x89, 0x46, 0x8c, 0x88],
);
pub const IID_IDIRECTDRAWKERNEL: [u8; 16] = guid(
    0x8d56c120,
    0x6a08,
    0x11d0,
    [0x9b, 0x06, 0x00, 0xa0, 0xc9, 0x03, 0xa3, 0xb8],
);
pub const IID_IDIRECTDRAWSURFACEKERNEL: [u8; 16] = guid(
    0x60755da0,
    0x6a40,
    0x11d0,
    [0x9b, 0x06, 0x00, 0xa0, 0xc9, 0x03, 0xa3, 0xb8],
);

pub unsafe fn query(object: *mut c_void, iid: &[u8; 16]) -> Option<ComPtr> {
    let mut result: *mut c_void = ptr::null_mut();
    // SAFETY: object is live, iid points to 16 bytes and result is writable.
    let hr = unsafe { vcall2(object, 0, iid.as_ptr() as usize, &raw mut result as usize) };
    (hr == 0 && !result.is_null()).then_some(ComPtr(result))
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct DDColorKey {
    pub low: u32,
    pub high: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct DDPixelFormat {
    pub size: u32,
    pub flags: u32,
    pub fourcc: u32,
    pub bit_count: u32,
    pub r_mask: u32,
    pub g_mask: u32,
    pub b_mask: u32,
    pub alpha_mask: u32,
}

impl DDPixelFormat {
    pub fn rgb32() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            flags: DDPF_RGB,
            fourcc: 0,
            bit_count: 32,
            r_mask: 0x00ff_0000,
            g_mask: 0x0000_ff00,
            b_mask: 0x0000_00ff,
            alpha_mask: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct DDSurfaceDesc {
    pub size: u32,
    pub flags: u32,
    pub height: u32,
    pub width: u32,
    pub pitch: i32,
    pub back_buffer_count: u32,
    pub mip_map_count: u32,
    pub alpha_bit_depth: u32,
    pub reserved: u32,
    pub surface: *mut c_void,
    pub dest_overlay_key: DDColorKey,
    pub dest_blt_key: DDColorKey,
    pub src_overlay_key: DDColorKey,
    pub src_blt_key: DDColorKey,
    pub pixel_format: DDPixelFormat,
    pub caps: u32,
}

impl DDSurfaceDesc {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            flags: DDSD_CAPS | DDSD_WIDTH | DDSD_HEIGHT | DDSD_PIXELFORMAT,
            height,
            width,
            pixel_format: DDPixelFormat::rgb32(),
            caps: DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY,
            ..Self::default()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct DDSurfaceDesc2 {
    pub size: u32,
    pub flags: u32,
    pub height: u32,
    pub width: u32,
    pub pitch: i32,
    pub back_buffer_count: u32,
    pub mip_map_count: u32,
    pub alpha_bit_depth: u32,
    pub reserved: u32,
    pub surface: *mut c_void,
    pub dest_overlay_key: DDColorKey,
    pub dest_blt_key: DDColorKey,
    pub src_overlay_key: DDColorKey,
    pub src_blt_key: DDColorKey,
    pub pixel_format: DDPixelFormat,
    pub caps: [u32; 4],
    pub texture_stage: u32,
}

impl DDSurfaceDesc2 {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            size: size_of::<Self>() as u32,
            flags: DDSD_CAPS | DDSD_WIDTH | DDSD_HEIGHT | DDSD_PIXELFORMAT,
            height,
            width,
            pixel_format: DDPixelFormat::rgb32(),
            caps: [DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY, 0, 0, 0],
            ..Self::default()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct DDColorControl {
    pub size: u32,
    pub flags: u32,
    pub brightness: i32,
    pub contrast: i32,
    pub hue: i32,
    pub saturation: i32,
    pub sharpness: i32,
    pub gamma: i32,
    pub color_enable: i32,
    pub reserved: u32,
}

impl DDColorControl {
    pub fn new() -> Self {
        Self {
            size: size_of::<Self>() as u32,
            ..Self::default()
        }
    }
}

pub const DDPF_RGB: u32 = 0x40;
pub const DDSD_CAPS: u32 = 0x1;
pub const DDSD_HEIGHT: u32 = 0x2;
pub const DDSD_WIDTH: u32 = 0x4;
pub const DDSD_PIXELFORMAT: u32 = 0x1000;
pub const DDSCAPS_OFFSCREENPLAIN: u32 = 0x40;
pub const DDSCAPS_SYSTEMMEMORY: u32 = 0x800;
pub const DDSCAPS_TEXTURE: u32 = 0x1000;
pub const DDSCL_NORMAL: u32 = 0x8;
pub const DDPCAPS_8BIT: u32 = 0x4;
pub const DDPCAPS_ALLOW256: u32 = 0x40;
pub const DDCKEY_SRCBLT: u32 = 0x8;
pub const DDLOCK_WAIT: u32 = 0x1;
pub const DDENUMSURFACES_ALL: u32 = 0x1;
pub const DDENUMSURFACES_DOESEXIST: u32 = 0x10;

pub unsafe extern "system" fn cancel_device_enum(
    _guid: *mut c_void,
    _description: *mut c_void,
    _name: *mut c_void,
    _context: *mut c_void,
) -> i32 {
    0
}

pub unsafe extern "system" fn cancel_device_enum_ex(
    _guid: *mut c_void,
    _description: *mut c_void,
    _name: *mut c_void,
    _context: *mut c_void,
    _monitor: *mut c_void,
) -> i32 {
    0
}

pub unsafe extern "system" fn cancel_mode_enum(_desc: *mut c_void, _context: *mut c_void) -> i32 {
    0
}

pub unsafe extern "system" fn cancel_surface_enum(
    _surface: *mut c_void,
    _desc: *mut c_void,
    _context: *mut c_void,
) -> i32 {
    0
}

pub unsafe extern "system" fn cancel_video_enum(_caps: *mut c_void, _context: *mut c_void) -> i32 {
    0
}

pub fn desktop_window() -> *mut c_void {
    // SAFETY: GetDesktopWindow has no inputs and returns a system-owned HWND.
    unsafe { GetDesktopWindow() }
}

pub unsafe fn create_directdraw(runtime: &Runtime) -> Option<ComPtr> {
    // SAFETY: the export is resolved from ddraw.dll when present.
    let create: DirectDrawCreate = unsafe { runtime.symbol(b"DirectDrawCreate\0")? };
    let mut object: *mut c_void = ptr::null_mut();
    // SAFETY: null selects the primary driver and object is a writable output.
    let hr = unsafe { create(ptr::null_mut(), &raw mut object, ptr::null_mut()) };
    (hr == 0 && !object.is_null()).then_some(ComPtr(object))
}

pub unsafe fn create_directdraw7(runtime: &Runtime) -> Option<ComPtr> {
    // SAFETY: the caller supplies a live runtime, and creation is contained here.
    unsafe { create_directdraw_ex(runtime, &IID_IDIRECTDRAW7) }
}

pub unsafe fn create_directdraw_ex(runtime: &Runtime, iid: &[u8; 16]) -> Option<ComPtr> {
    // SAFETY: the export is resolved from ddraw.dll when present.
    let create_ex: DirectDrawCreateEx = unsafe { runtime.symbol(b"DirectDrawCreateEx\0")? };
    let mut object: *mut c_void = ptr::null_mut();
    // SAFETY: null selects the primary driver; object is writable and iid is 16 bytes.
    let hr = unsafe {
        create_ex(
            ptr::null_mut(),
            &raw mut object,
            iid.as_ptr(),
            ptr::null_mut(),
        )
    };
    (hr == 0 && !object.is_null()).then_some(ComPtr(object))
}

pub unsafe fn set_normal_cooperative_level(dd: &ComPtr) -> i32 {
    // SAFETY: dd is live and the desktop window is a valid system-owned HWND.
    unsafe { vcall2(dd.0, 20, desktop_window() as usize, DDSCL_NORMAL as usize) }
}

pub unsafe fn create_surface7(dd: &ComPtr, width: u32, height: u32) -> Option<ComPtr> {
    // SAFETY: dd is live and the descriptor describes a system-memory offscreen surface.
    unsafe {
        create_surface7_caps(
            dd,
            width,
            height,
            DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY,
        )
    }
}

pub unsafe fn create_surface7_caps(
    dd: &ComPtr,
    width: u32,
    height: u32,
    caps: u32,
) -> Option<ComPtr> {
    let mut desc = DDSurfaceDesc2::new(width, height);
    desc.caps[0] = caps;
    let mut surface: *mut c_void = ptr::null_mut();
    // SAFETY: dd is live, desc is a valid DDSURFACEDESC2 and surface is writable.
    let hr = unsafe {
        vcall3(
            dd.0,
            6,
            &raw const desc as usize,
            &raw mut surface as usize,
            0,
        )
    };
    (hr == 0 && !surface.is_null()).then_some(ComPtr(surface))
}

pub fn write_size(buffer: &mut [u8], size: u32) {
    buffer[..4].copy_from_slice(&size.to_le_bytes());
}
