//! Shared Direct3D 11 native-test setup.
//!
//! Runtime DLLs are loaded dynamically and deliberately stay loaded: COM objects created
//! through them can outlive a local module handle, and unloading the implementation DLL
//! before the final Release would be unsafe.

#![cfg(windows)]
#![allow(dead_code)]

use std::mem::transmute_copy;
use std::ptr;
use winapi::ctypes::c_void;

use winapi::Interface;
use winapi::shared::dxgiformat::DXGI_FORMAT_R8G8B8A8_UNORM;
use winapi::shared::dxgitype::DXGI_SAMPLE_DESC;
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::{HRESULT, S_OK};
use winapi::um::d3d11::{
    D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_BUFFER_DESC, D3D11_CPU_ACCESS_READ,
    D3D11_CPU_ACCESS_WRITE, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, D3D11_USAGE_DYNAMIC, D3D11_USAGE_STAGING,
    ID3D11Buffer, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
};
use winapi::um::unknwnbase::IUnknown;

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

/// Read a function pointer from a live COM interface's vtable.
///
/// # Safety
/// The caller must use the exact method slot and documented function-pointer type.
pub unsafe fn vtable<T: Copy>(object: *mut c_void, slot: usize) -> T {
    assert!(!object.is_null());
    let table = unsafe { *(object as *mut *const *const c_void) };
    resolve(unsafe { *table.add(slot) } as *mut c_void)
}

/// A small owning COM pointer for strongly typed winapi interfaces.
pub struct Com<T>(pub *mut T);

impl<T> Com<T> {
    pub fn null() -> Self {
        Self(ptr::null_mut())
    }

    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }

    pub fn as_mut_ptr(&mut self) -> *mut *mut T {
        &mut self.0
    }

    pub unsafe fn query<U: Interface>(&self) -> Option<Com<U>> {
        if self.is_null() {
            return None;
        }
        let mut result: *mut U = ptr::null_mut();
        let hr = unsafe {
            (*(self.0 as *mut IUnknown))
                .QueryInterface(&U::uuidof(), &raw mut result as *mut *mut c_void)
        };
        (hr >= 0 && !result.is_null()).then_some(Com(result))
    }

    pub unsafe fn query_guid(&self, iid: &GUID) -> Option<Com<c_void>> {
        if self.is_null() {
            return None;
        }
        let mut result: *mut c_void = ptr::null_mut();
        let hr = unsafe { (*(self.0 as *mut IUnknown)).QueryInterface(iid, &mut result) };
        (hr >= 0 && !result.is_null()).then_some(Com(result))
    }

    /// Cast to another interface type without taking a reference. This is only for
    /// statically known base interfaces of the same COM object.
    pub fn cast<U>(&self) -> *mut U {
        self.0 as *mut U
    }
}

pub unsafe fn release_unknown(object: *mut c_void) {
    if !object.is_null() {
        unsafe {
            (*(object as *mut IUnknown)).Release();
        }
    }
}

impl<T> Drop for Com<T> {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                (*(self.0 as *mut IUnknown)).Release();
            }
        }
    }
}

pub type D3D11CreateDeviceFn = unsafe extern "system" fn(
    *mut c_void,
    i32,
    *mut c_void,
    u32,
    *const u32,
    u32,
    u32,
    *mut *mut ID3D11Device,
    *mut u32,
    *mut *mut ID3D11DeviceContext,
) -> HRESULT;

pub fn create_device_type_flags(
    driver_type: i32,
    flags: u32,
) -> Option<(Com<ID3D11Device>, Com<ID3D11DeviceContext>)> {
    let d3d11 = Module::load("d3d11.dll")?;
    let address = d3d11.proc(b"D3D11CreateDevice\0")?;
    let create: D3D11CreateDeviceFn = resolve(address);
    let mut device = Com::null();
    let mut context = Com::null();
    let mut feature_level = 0;
    let hr = unsafe {
        create(
            ptr::null_mut(),
            driver_type,
            ptr::null_mut(),
            flags,
            ptr::null(),
            0,
            D3D11_SDK_VERSION,
            device.as_mut_ptr(),
            &mut feature_level,
            context.as_mut_ptr(),
        )
    };
    (hr >= 0 && !device.is_null() && !context.is_null()).then_some((device, context))
}

pub fn create_device_flags(flags: u32) -> Option<(Com<ID3D11Device>, Com<ID3D11DeviceContext>)> {
    create_device_type_flags(5, flags) // D3D_DRIVER_TYPE_WARP
}

pub fn create_device() -> Option<(Com<ID3D11Device>, Com<ID3D11DeviceContext>)> {
    create_device_flags(0)
}

pub fn create_bgra_device() -> Option<(Com<ID3D11Device>, Com<ID3D11DeviceContext>)> {
    create_device_flags(D3D11_CREATE_DEVICE_BGRA_SUPPORT)
}

pub fn texture2d_desc(width: u32, height: u32, bind: u32) -> D3D11_TEXTURE2D_DESC {
    D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: bind,
        CPUAccessFlags: 0,
        MiscFlags: 0,
    }
}

pub fn create_texture2d(
    device: *mut ID3D11Device,
    desc: &D3D11_TEXTURE2D_DESC,
) -> Option<Com<ID3D11Texture2D>> {
    let mut texture = Com::null();
    let hr = unsafe { (*device).CreateTexture2D(desc, ptr::null(), texture.as_mut_ptr()) };
    (hr == S_OK && !texture.is_null()).then_some(texture)
}

pub fn render_texture(device: *mut ID3D11Device) -> Option<Com<ID3D11Texture2D>> {
    create_texture2d(
        device,
        &texture2d_desc(4, 4, D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE),
    )
}

pub fn staging_texture(device: *mut ID3D11Device) -> Option<Com<ID3D11Texture2D>> {
    let mut desc = texture2d_desc(4, 4, 0);
    desc.Usage = D3D11_USAGE_STAGING;
    desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ | D3D11_CPU_ACCESS_WRITE;
    create_texture2d(device, &desc)
}

pub fn buffer_desc(byte_width: u32, bind: u32) -> D3D11_BUFFER_DESC {
    D3D11_BUFFER_DESC {
        ByteWidth: byte_width,
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: bind,
        CPUAccessFlags: 0,
        MiscFlags: 0,
        StructureByteStride: 0,
    }
}

pub fn dynamic_buffer_desc(byte_width: u32, bind: u32) -> D3D11_BUFFER_DESC {
    D3D11_BUFFER_DESC {
        ByteWidth: byte_width,
        Usage: D3D11_USAGE_DYNAMIC,
        BindFlags: bind,
        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE,
        MiscFlags: 0,
        StructureByteStride: 0,
    }
}

pub fn create_buffer(
    device: *mut ID3D11Device,
    desc: &D3D11_BUFFER_DESC,
) -> Option<Com<ID3D11Buffer>> {
    let mut buffer = Com::null();
    let hr = unsafe { (*device).CreateBuffer(desc, ptr::null(), buffer.as_mut_ptr()) };
    (hr == S_OK && !buffer.is_null()).then_some(buffer)
}

pub type D3DCompileFn = unsafe extern "system" fn(
    *const c_void,
    usize,
    *const u8,
    *const c_void,
    *mut c_void,
    *const u8,
    *const u8,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HRESULT;

pub fn compile(
    source: &str,
    entry: &'static [u8],
    profile: &'static [u8],
) -> Option<Com<winapi::um::d3dcommon::ID3DBlob>> {
    compile_with_entry(source, entry.as_ptr(), profile)
}

pub fn compile_library(
    source: &str,
    profile: &'static [u8],
) -> Option<Com<winapi::um::d3dcommon::ID3DBlob>> {
    compile_with_entry(source, ptr::null(), profile)
}

fn compile_with_entry(
    source: &str,
    entry: *const u8,
    profile: &'static [u8],
) -> Option<Com<winapi::um::d3dcommon::ID3DBlob>> {
    let compiler =
        Module::load("d3dcompiler_47.dll").or_else(|| Module::load("d3dcompiler_43.dll"))?;
    let address = compiler.proc(b"D3DCompile\0")?;
    let compile: D3DCompileFn = resolve(address);
    let mut blob = Com::null();
    let mut errors = Com::null();
    let hr = unsafe {
        compile(
            source.as_ptr().cast(),
            source.len(),
            c"memory.hlsl".as_ptr().cast(),
            ptr::null(),
            ptr::null_mut(),
            entry,
            profile.as_ptr(),
            0,
            0,
            blob.as_mut_ptr() as *mut *mut c_void,
            errors.as_mut_ptr() as *mut *mut c_void,
        )
    };
    (hr >= 0 && !blob.is_null()).then_some(blob)
}

pub fn blob_pointer(blob: *mut winapi::um::d3dcommon::ID3DBlob) -> *const c_void {
    unsafe { (*blob).GetBufferPointer() }
}

pub fn blob_size(blob: *mut winapi::um::d3dcommon::ID3DBlob) -> usize {
    unsafe { (*blob).GetBufferSize() }
}

pub fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

pub fn test_guid() -> GUID {
    GUID {
        Data1: 0x6b21d311,
        Data2: 0x5a11,
        Data3: 0x4d11,
        Data4: [0x80, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11],
    }
}
