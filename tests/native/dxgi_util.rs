//! Standalone helpers for the DXGI native smoke tests.
//!
//! The dynamic DXGI/D3D11 modules deliberately stay loaded for the lifetime of the test
//! process: COM objects created through them can outlive any local `Module` value, and
//! unloading their implementation DLL before the final `Release` would be unsafe.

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

pub const IID_IDXGI_OBJECT: Guid = guid(
    0xaec22fb8,
    0x76f3,
    0x4639,
    [0x9b, 0xe0, 0x28, 0xeb, 0x43, 0xa6, 0x7a, 0x2e],
);
pub const IID_IDXGI_DEVICE_SUB_OBJECT: Guid = guid(
    0x3d3e0379,
    0xf9de,
    0x4d58,
    [0xbb, 0x6c, 0x18, 0xd6, 0x29, 0x92, 0xf1, 0xa6],
);
pub const IID_IDXGI_RESOURCE: Guid = guid(
    0x035f3ab4,
    0x482e,
    0x4e50,
    [0xb4, 0x1f, 0x8a, 0x7f, 0x8b, 0xd8, 0x96, 0x0b],
);
pub const IID_IDXGI_RESOURCE1: Guid = guid(
    0x30961379,
    0x4609,
    0x4a41,
    [0x99, 0x8e, 0x54, 0xfe, 0x56, 0x7e, 0xe0, 0xc1],
);
pub const IID_IDXGI_SURFACE: Guid = guid(
    0xcafcb56c,
    0x6ac3,
    0x4889,
    [0xbf, 0x47, 0x9e, 0x23, 0xbb, 0xd2, 0x60, 0xec],
);
pub const IID_IDXGI_SURFACE1: Guid = guid(
    0x4ae63092,
    0x6327,
    0x4c1b,
    [0x80, 0xae, 0xbf, 0xe1, 0x2e, 0xa3, 0x2b, 0x86],
);
pub const IID_IDXGI_SURFACE2: Guid = guid(
    0xaba496dd,
    0xb617,
    0x4cb8,
    [0xa8, 0x66, 0xbc, 0x44, 0xd7, 0xeb, 0x1f, 0xa2],
);
pub const IID_IDXGI_OUTPUT: Guid = guid(
    0xae02eedb,
    0xc735,
    0x4690,
    [0x8d, 0x52, 0x5a, 0x8d, 0xc2, 0x02, 0x13, 0xaa],
);
pub const IID_IDXGI_OUTPUT1: Guid = guid(
    0x00cddea8,
    0x939b,
    0x4b83,
    [0xa3, 0x40, 0xa6, 0x85, 0x22, 0x66, 0x66, 0xcc],
);
pub const IID_IDXGI_OUTPUT2: Guid = guid(
    0x595e39d1,
    0x2724,
    0x4663,
    [0x99, 0xb1, 0xda, 0x96, 0x9d, 0xe2, 0x83, 0x64],
);
pub const IID_IDXGI_OUTPUT3: Guid = guid(
    0x8a6bb301,
    0x7e7e,
    0x41f4,
    [0xa8, 0xe0, 0x5b, 0x32, 0xf7, 0xf9, 0x9b, 0x18],
);
pub const IID_IDXGI_OUTPUT4: Guid = guid(
    0xdc7dca35,
    0x2196,
    0x414d,
    [0x9f, 0x53, 0x61, 0x78, 0x84, 0x03, 0x2a, 0x60],
);
pub const IID_IDXGI_OUTPUT5: Guid = guid(
    0x80a07424,
    0xab52,
    0x42eb,
    [0x83, 0x3c, 0x0c, 0x42, 0xfd, 0x28, 0x2d, 0x98],
);
pub const IID_IDXGI_OUTPUT6: Guid = guid(
    0x068346e8,
    0xaaec,
    0x4b84,
    [0xad, 0xd7, 0x13, 0x7f, 0x51, 0x3f, 0x77, 0xa1],
);
pub const IID_IDXGI_OUTPUT_DUPLICATION: Guid = guid(
    0x191cfac3,
    0xa341,
    0x470d,
    [0xb2, 0x6e, 0xa8, 0x64, 0xf4, 0x28, 0x31, 0x9c],
);
pub const IID_IDXGI_ADAPTER: Guid = guid(
    0x2411e7e1,
    0x12ac,
    0x4ccf,
    [0xbd, 0x14, 0x97, 0x98, 0xe8, 0x53, 0x4d, 0xc0],
);
pub const IID_IDXGI_ADAPTER1: Guid = guid(
    0x29038f61,
    0x3839,
    0x4626,
    [0x91, 0xfd, 0x08, 0x68, 0x79, 0x01, 0x1a, 0x05],
);
pub const IID_IDXGI_ADAPTER2: Guid = guid(
    0x0aa1ae0a,
    0xfa0e,
    0x4b84,
    [0x86, 0x44, 0xe0, 0x5f, 0xf8, 0xe5, 0xac, 0xb5],
);
pub const IID_IDXGI_ADAPTER3: Guid = guid(
    0x645967a4,
    0x1392,
    0x4310,
    [0xa7, 0x98, 0x80, 0x53, 0xce, 0x3e, 0x93, 0xfd],
);
pub const IID_IDXGI_ADAPTER4: Guid = guid(
    0x3c8d99d1,
    0x4fbf,
    0x4181,
    [0xa8, 0x2c, 0xaf, 0x66, 0xbf, 0x7b, 0xd2, 0x4e],
);
pub const IID_IDXGI_ADAPTER5: Guid = guid(
    0x9464643c,
    0xc95b,
    0x4674,
    [0x8a, 0x7d, 0xee, 0x05, 0x48, 0xe8, 0xc0, 0x22],
);
pub const IID_IDXGI_FACTORY: Guid = guid(
    0x7b7166ec,
    0x21c7,
    0x44ae,
    [0xb2, 0x1a, 0xc9, 0xae, 0x32, 0x1a, 0xe3, 0x69],
);
pub const IID_IDXGI_FACTORY1: Guid = guid(
    0x770aae78,
    0xf26f,
    0x4dba,
    [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87],
);
pub const IID_IDXGI_FACTORY2: Guid = guid(
    0x50c83a1c,
    0xe072,
    0x4c48,
    [0x87, 0xb0, 0x36, 0x30, 0xfa, 0x36, 0xa6, 0xd0],
);
pub const IID_IDXGI_FACTORY3: Guid = guid(
    0x25483823,
    0xcd46,
    0x4c7d,
    [0x86, 0xca, 0x47, 0xaa, 0x95, 0xb8, 0x37, 0xbd],
);
pub const IID_IDXGI_FACTORY4: Guid = guid(
    0x1bc6ea02,
    0xef36,
    0x464f,
    [0xbf, 0x0c, 0x21, 0xca, 0x39, 0xe5, 0x16, 0x8a],
);
pub const IID_IDXGI_FACTORY5: Guid = guid(
    0x7632e1f5,
    0xee65,
    0x4dca,
    [0x87, 0xfd, 0x84, 0xcd, 0x75, 0xf8, 0x83, 0x8d],
);
pub const IID_IDXGI_FACTORY6: Guid = guid(
    0xc1b6694f,
    0xff09,
    0x44a9,
    [0xb0, 0x3c, 0x77, 0x90, 0x0a, 0x0a, 0x1d, 0x17],
);
pub const IID_IDXGI_FACTORY7: Guid = guid(
    0xa4966eed,
    0x76db,
    0x44da,
    [0x84, 0xc1, 0xee, 0x9a, 0x7a, 0xfb, 0x20, 0xa8],
);
pub const IID_IDXGI_FACTORY8: Guid = guid(
    0x693c45c1,
    0x39a7,
    0x4c1f,
    [0xbd, 0xd3, 0xd9, 0xa3, 0x22, 0x9b, 0x83, 0x21],
);
pub const IID_IDXGI_FACTORY_MEDIA: Guid = guid(
    0x41e7d1f2,
    0xa591,
    0x4f7b,
    [0xa2, 0xe5, 0xfa, 0x9c, 0x84, 0x3e, 0x1c, 0x12],
);
pub const IID_IDXGI_FACTORY_MEDIA2: Guid = guid(
    0x98ec0b90,
    0x2b18,
    0x42a6,
    [0x9f, 0xcf, 0x43, 0xb4, 0x6f, 0x65, 0x40, 0x22],
);
pub const IID_IDXGI_DEVICE: Guid = guid(
    0x54ec77fa,
    0x1377,
    0x44e6,
    [0x8c, 0x32, 0x88, 0xfd, 0x5f, 0x44, 0xc8, 0x4c],
);
pub const IID_IDXGI_DEVICE1: Guid = guid(
    0x77db970f,
    0x6276,
    0x48ba,
    [0xba, 0x28, 0x07, 0x01, 0x43, 0xb4, 0x39, 0x2c],
);
pub const IID_IDXGI_DEVICE2: Guid = guid(
    0x05008617,
    0xfbfd,
    0x4051,
    [0xa7, 0x90, 0x14, 0x48, 0x84, 0xb4, 0xf6, 0xa9],
);
pub const IID_IDXGI_DEVICE3: Guid = guid(
    0x6007896c,
    0x3244,
    0x4afd,
    [0xbf, 0x18, 0xa6, 0xd3, 0xbe, 0xda, 0x50, 0x23],
);
pub const IID_IDXGI_DEVICE4: Guid = guid(
    0x95b4f95f,
    0xd8da,
    0x4ca4,
    [0x9e, 0xe6, 0x3b, 0x76, 0xd5, 0x96, 0x8a, 0x10],
);
pub const IID_IDXGI_DEVICE_SUBOBJECT: Guid = IID_IDXGI_DEVICE_SUB_OBJECT;
pub const IID_IDXGI_SWAP_CHAIN: Guid = guid(
    0x310d36a0,
    0xd2e7,
    0x4c0a,
    [0xaa, 0x04, 0x6a, 0x9d, 0x23, 0xb8, 0x88, 0x6a],
);
pub const IID_IDXGI_SWAP_CHAIN1: Guid = guid(
    0x790a45f7,
    0x0d42,
    0x4876,
    [0x98, 0x3a, 0x0a, 0x55, 0xcf, 0xe6, 0xf4, 0xaa],
);
pub const IID_IDXGI_SWAP_CHAIN2: Guid = guid(
    0xa8be2ac4,
    0x199f,
    0x4946,
    [0xb3, 0x31, 0x79, 0x59, 0x9f, 0xb9, 0x8d, 0xe7],
);
pub const IID_IDXGI_SWAP_CHAIN3: Guid = guid(
    0x94d99bdb,
    0xf1f8,
    0x4ab0,
    [0xb2, 0x36, 0x7d, 0xa0, 0x17, 0x0e, 0xda, 0xb1],
);
pub const IID_IDXGI_SWAP_CHAIN4: Guid = guid(
    0x3d585d5a,
    0xbd4a,
    0x489e,
    [0xb1, 0xf4, 0x3d, 0xbc, 0xb6, 0x45, 0x2f, 0xfb],
);
pub const IID_IDXGI_SWAP_CHAIN5: Guid = guid(
    0x9086bf22,
    0x9338,
    0x43bb,
    [0x87, 0xce, 0x77, 0x90, 0xb6, 0x43, 0x8a, 0x7f],
);
pub const IID_IDXGI_SWAP_CHAIN_MEDIA: Guid = guid(
    0xdd95b90b,
    0xf05f,
    0x4f6a,
    [0xbd, 0x65, 0x25, 0xbf, 0xb2, 0x64, 0xbd, 0x84],
);
pub const IID_IDXGI_DECODE_SWAP_CHAIN: Guid = guid(
    0x2633066b,
    0x4514,
    0x4c7a,
    [0x8f, 0xd8, 0x12, 0xea, 0x98, 0x05, 0x9d, 0x18],
);
pub const IID_IDXGI_DISPLAY_CONTROL: Guid = guid(
    0xea9dbf1a,
    0xc88e,
    0x4486,
    [0x85, 0x4a, 0x98, 0xaa, 0x01, 0x38, 0xf3, 0x0c],
);
pub const IID_IDXGI_KEYED_MUTEX: Guid = guid(
    0x9d8e1289,
    0xd7b3,
    0x465f,
    [0x81, 0x26, 0x25, 0x0e, 0x34, 0x9a, 0xf8, 0x5d],
);
pub const IID_IDXGI_INFO_QUEUE: Guid = guid(
    0xd67441c7,
    0x672a,
    0x476f,
    [0x9e, 0x82, 0xcd, 0x55, 0xb4, 0x49, 0x49, 0xce],
);
pub const IID_IDXGI_DEBUG: Guid = guid(
    0x119e7452,
    0xde9e,
    0x40fe,
    [0x88, 0x06, 0x88, 0xf9, 0x0c, 0x12, 0xb4, 0x41],
);
pub const IID_IDXGI_DEBUG1: Guid = guid(
    0xc5a05f0c,
    0x16f2,
    0x4adf,
    [0x9f, 0x4d, 0xa8, 0xc4, 0xd5, 0x8a, 0xc5, 0x50],
);
pub const IID_IDX_GRAPHICS_ANALYSIS: Guid = guid(
    0x9f251514,
    0x9d4d,
    0x4902,
    [0x9d, 0x60, 0x18, 0x98, 0x8a, 0xb7, 0xd4, 0xb5],
);
pub const IID_ID3D11_DEVICE: Guid = guid(
    0xdb6f6ddb,
    0xac77,
    0x4e88,
    [0x82, 0x53, 0x81, 0x9d, 0xf9, 0xbb, 0xf1, 0x40],
);
pub const IID_ID3D11_TEXTURE2D: Guid = guid(
    0x6f15aaf2,
    0xd208,
    0x4e89,
    [0x9a, 0xb4, 0x48, 0x95, 0x35, 0xd3, 0x4f, 0x9c],
);

pub const DXGI_DEBUG_ALL: Guid = guid(
    0xe48ae283,
    0xda80,
    0x490b,
    [0x87, 0xe6, 0x43, 0xe9, 0xa9, 0xcf, 0xda, 0x08],
);
pub const DXGI_DEBUG_APP: Guid = guid(
    0x06cd6e01,
    0x4219,
    0x4ebd,
    [0x87, 0x09, 0x27, 0xed, 0x23, 0x36, 0x0c, 0x62],
);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn CreateEventW(
        attributes: *mut c_void,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> *mut c_void;
    fn CloseHandle(object: *mut c_void) -> i32;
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

pub struct Event(pub *mut c_void);

impl Event {
    pub fn new() -> Option<Self> {
        let event = unsafe { CreateEventW(ptr::null_mut(), 0, 0, ptr::null()) };
        (!event.is_null()).then_some(Self(event))
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub struct Window(pub *mut c_void);

impl Window {
    pub fn new() -> Option<Self> {
        let class = wide("STATIC");
        let title = wide("kikizake dxgi native smoke test");
        let instance = unsafe { GetModuleHandleW(ptr::null()) };
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                0x10000000, // WS_OVERLAPPED; the window starts invisible.
                0,
                0,
                64,
                64,
                ptr::null_mut(),
                ptr::null_mut(),
                instance,
                ptr::null_mut(),
            )
        };
        (!window.is_null()).then_some(Self(window))
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

pub fn create_factory_with_export(export: &'static [u8], flags: u32, iid: &Guid) -> (i32, ComPtr) {
    let Some(dxgi) = Module::load("dxgi.dll") else {
        return (-1, ComPtr::null());
    };
    let Some(address) = dxgi.proc(export) else {
        return (-1, ComPtr::null());
    };
    let mut factory = ComPtr::null();
    if export == b"CreateDXGIFactory2\0" {
        type Create2 = unsafe extern "system" fn(u32, *const Guid, *mut *mut c_void) -> i32;
        let create: Create2 = resolve(address);
        let hr = unsafe { create(flags, iid, factory.as_mut_ptr()) };
        (hr, factory)
    } else {
        type Create = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> i32;
        let create: Create = resolve(address);
        let hr = unsafe { create(iid, factory.as_mut_ptr()) };
        (hr, factory)
    }
}

pub fn create_factory1() -> Option<ComPtr> {
    let (hr, factory) = create_factory_with_export(b"CreateDXGIFactory1\0", 0, &IID_IDXGI_FACTORY1);
    (hr >= 0 && !factory.is_null()).then_some(factory)
}

pub fn create_factory2() -> Option<ComPtr> {
    for export in [
        b"CreateDXGIFactory2\0".as_slice(),
        b"CreateDXGIFactory1\0".as_slice(),
    ] {
        let (hr, factory) = create_factory_with_export(export, 0, &IID_IDXGI_FACTORY2);
        if hr >= 0 && !factory.is_null() {
            return Some(factory);
        }
    }
    None
}

pub fn create_warp_device() -> Option<(ComPtr, ComPtr)> {
    create_d3d11_device(5)
}

pub fn create_d3d11_device(driver_type: i32) -> Option<(ComPtr, ComPtr)> {
    create_d3d11_device_flags(driver_type, 0)
}

pub fn create_d3d11_device_flags(driver_type: i32, flags: u32) -> Option<(ComPtr, ComPtr)> {
    let d3d11 = Module::load("d3d11.dll")?;
    let address = d3d11.proc(b"D3D11CreateDevice\0")?;
    type CreateDevice = unsafe extern "system" fn(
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
    let create_device: CreateDevice = resolve(address);
    let mut device = ComPtr::null();
    let mut context = ComPtr::null();
    let mut feature_level = 0;
    let hr = unsafe {
        create_device(
            ptr::null_mut(),
            driver_type,
            ptr::null_mut(),
            flags,
            ptr::null(),
            0,
            7, // D3D11_SDK_VERSION
            device.as_mut_ptr(),
            &mut feature_level,
            context.as_mut_ptr(),
        )
    };
    (hr >= 0 && !device.is_null() && !context.is_null()).then_some((device, context))
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rational {
    pub numerator: u32,
    pub denominator: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SampleDesc {
    pub count: u32,
    pub quality: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ModeDesc {
    pub width: u32,
    pub height: u32,
    pub refresh_rate: Rational,
    pub format: i32,
    pub scanline_ordering: i32,
    pub scaling: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SwapChainDesc1 {
    pub width: u32,
    pub height: u32,
    pub format: i32,
    pub stereo: i32,
    pub sample_desc: SampleDesc,
    pub buffer_usage: u32,
    pub buffer_count: u32,
    pub scaling: i32,
    pub swap_effect: i32,
    pub alpha_mode: i32,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SwapChainDesc2 {
    pub width: u32,
    pub height: u32,
    pub format: i32,
    pub stereo: i32,
    pub sample_desc: SampleDesc,
    pub buffer_usage: u32,
    pub buffer_count: u32,
    pub scaling: i32,
    pub swap_effect: i32,
    pub alpha_mode: i32,
    pub flags: u32,
    pub color_space: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SwapChainFullscreenDesc {
    pub refresh_rate: Rational,
    pub scanline_ordering: i32,
    pub scaling: i32,
    pub windowed: i32,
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
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn swapchain_desc1(width: u32, height: u32, flags: u32) -> SwapChainDesc1 {
    SwapChainDesc1 {
        width,
        height,
        format: 87, // DXGI_FORMAT_B8G8R8A8_UNORM
        stereo: 0,
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        buffer_usage: 0x20, // DXGI_USAGE_RENDER_TARGET_OUTPUT
        buffer_count: 2,
        scaling: 0,     // DXGI_SCALING_STRETCH
        swap_effect: 4, // DXGI_SWAP_EFFECT_FLIP_DISCARD
        alpha_mode: 0,
        flags,
    }
}

pub fn swapchain_desc2(width: u32, height: u32, flags: u32) -> SwapChainDesc2 {
    let desc = swapchain_desc1(width, height, flags);
    SwapChainDesc2 {
        width: desc.width,
        height: desc.height,
        format: desc.format,
        stereo: desc.stereo,
        sample_desc: desc.sample_desc,
        buffer_usage: desc.buffer_usage,
        buffer_count: desc.buffer_count,
        scaling: desc.scaling,
        swap_effect: desc.swap_effect,
        alpha_mode: desc.alpha_mode,
        flags: desc.flags,
        color_space: 0, // DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ModeDesc1 {
    pub width: u32,
    pub height: u32,
    pub refresh_rate: Rational,
    pub format: i32,
    pub scanline_ordering: i32,
    pub scaling: i32,
    pub stereo: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SwapChainDesc {
    pub buffer_desc: ModeDesc,
    pub sample_desc: SampleDesc,
    pub buffer_usage: u32,
    pub buffer_count: u32,
    pub output_window: *mut std::ffi::c_void,
    pub windowed: i32,
    pub swap_effect: i32,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Luid {
    pub low_part: u32,
    pub high_part: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdapterDesc {
    pub description: [u16; 128],
    pub vendor_id: u32,
    pub device_id: u32,
    pub sub_sys_id: u32,
    pub revision: u32,
    pub dedicated_video_memory: usize,
    pub dedicated_system_memory: usize,
    pub shared_system_memory: usize,
    pub adapter_luid: Luid,
}

impl Default for AdapterDesc {
    fn default() -> Self {
        Self {
            description: [0; 128],
            vendor_id: 0,
            device_id: 0,
            sub_sys_id: 0,
            revision: 0,
            dedicated_video_memory: 0,
            dedicated_system_memory: 0,
            shared_system_memory: 0,
            adapter_luid: Luid::default(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdapterDesc2 {
    pub base: AdapterDesc,
    pub flags: u32,
    pub graphics_preemption_granularity: i32,
    pub compute_preemption_granularity: i32,
}

impl Default for AdapterDesc2 {
    fn default() -> Self {
        Self {
            base: AdapterDesc::default(),
            flags: 0,
            graphics_preemption_granularity: 0,
            compute_preemption_granularity: 0,
        }
    }
}

pub type AdapterDesc3 = AdapterDesc2;
pub type AdapterDesc4 = AdapterDesc2;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct QueryVideoMemoryInfo {
    pub budget: u64,
    pub current_usage: u64,
    pub available_for_reservation: u64,
    pub current_reservation: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct DecodeSwapChainDesc {
    pub flags: u32,
}

pub fn swapchain_desc(window: *mut std::ffi::c_void) -> SwapChainDesc {
    SwapChainDesc {
        buffer_desc: ModeDesc {
            width: 64,
            height: 64,
            refresh_rate: Rational::default(),
            format: 87,
            scanline_ordering: 0,
            scaling: 0,
        },
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        buffer_usage: 0x20,
        buffer_count: 1,
        output_window: window,
        windowed: 1,
        swap_effect: 0,
        flags: 0,
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Texture2DDesc {
    pub width: u32,
    pub height: u32,
    pub mip_levels: u32,
    pub array_size: u32,
    pub format: i32,
    pub sample_desc: SampleDesc,
    pub usage: i32,
    pub bind_flags: u32,
    pub cpu_access_flags: u32,
    pub misc_flags: u32,
}

pub fn create_texture2d(device: &ComPtr, width: u32, height: u32, format: i32) -> (i32, ComPtr) {
    create_texture2d_misc(device, width, height, format, 0)
}

pub fn create_texture2d_misc(
    device: &ComPtr,
    width: u32,
    height: u32,
    format: i32,
    misc_flags: u32,
) -> (i32, ComPtr) {
    create_texture2d_ex(device, width, height, format, 1, 0, misc_flags)
}

pub fn create_texture2d_ex(
    device: &ComPtr,
    width: u32,
    height: u32,
    format: i32,
    array_size: u32,
    bind_flags: u32,
    misc_flags: u32,
) -> (i32, ComPtr) {
    type CreateTexture2D = unsafe extern "system" fn(
        *mut c_void,
        *const Texture2DDesc,
        *const c_void,
        *mut *mut c_void,
    ) -> i32;
    let create: CreateTexture2D = unsafe { vtable(device.0, 5) };
    let desc = Texture2DDesc {
        width,
        height,
        mip_levels: 1,
        array_size,
        format,
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        usage: 0,
        bind_flags,
        cpu_access_flags: 0,
        misc_flags,
    };
    let mut texture = ComPtr::null();
    let hr = unsafe { create(device.0, &desc, ptr::null(), texture.as_mut_ptr()) };
    (hr, texture)
}

pub struct OwnedHandle(pub *mut c_void);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

pub fn create_composition_surface() -> Option<OwnedHandle> {
    let dcomp = Module::load("dcomp.dll")?;
    let address = dcomp.proc(b"DCompositionCreateSurfaceHandle\0")?;
    type CreateSurface = unsafe extern "system" fn(u32, *mut c_void, *mut *mut c_void) -> i32;
    let create: CreateSurface = resolve(address);
    let mut handle = ptr::null_mut();
    let hr = unsafe { create(3, ptr::null_mut(), &mut handle) };
    (hr >= 0 && !handle.is_null()).then_some(OwnedHandle(handle))
}

pub fn create_hwnd_swapchain(factory: &ComPtr, device: &ComPtr, window: &Window) -> (i32, ComPtr) {
    type CreateForHwnd = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *const SwapChainDesc1,
        *const SwapChainFullscreenDesc,
        *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let create: CreateForHwnd = unsafe { vtable(factory.0, 15) };
    let desc = swapchain_desc1(64, 64, 0);
    let fullscreen = SwapChainFullscreenDesc {
        refresh_rate: Rational {
            numerator: 0,
            denominator: 0,
        },
        scanline_ordering: 0,
        scaling: 0,
        windowed: 1,
    };
    let mut swapchain = ComPtr::null();
    let hr = unsafe {
        create(
            factory.0,
            device.0,
            window.0,
            &desc,
            &fullscreen,
            ptr::null_mut(),
            swapchain.as_mut_ptr(),
        )
    };
    (hr, swapchain)
}
