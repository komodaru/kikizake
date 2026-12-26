#![cfg(windows)]
#![allow(dead_code)]

use std::ffi::{c_char, c_void};
use std::mem::{transmute_copy, zeroed};
use std::ptr;

use winapi::shared::minwindef::TRUE;
use winapi::shared::ntdef::LARGE_INTEGER;
use winapi::shared::winerror::{HRESULT, S_OK};
use winapi::shared::wtypes::{BSTR, STATFLAG_NONAME};
use winapi::um::combaseapi::CreateStreamOnHGlobal;
use winapi::um::objidlbase::{IStream, STATSTG, STREAM_SEEK_SET};
use winapi::um::unknwnbase::IUnknown;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
}

#[link(name = "ole32")]
unsafe extern "system" {}

#[link(name = "oleaut32")]
unsafe extern "system" {
    fn SysFreeString(value: BSTR);
}

pub type HPTPROVIDER = *mut c_void;

pub type PTQuerySchemaVersionSupportFn = unsafe extern "system" fn(*const u16, *mut u32) -> HRESULT;
pub type PTOpenProviderFn = unsafe extern "system" fn(*const u16, u32, *mut HPTPROVIDER) -> HRESULT;
pub type PTOpenProviderExFn =
    unsafe extern "system" fn(*const u16, u32, u32, *mut HPTPROVIDER, *mut u32) -> HRESULT;
pub type PTCloseProviderFn = unsafe extern "system" fn(HPTPROVIDER) -> HRESULT;
pub type PTReleaseMemoryFn = unsafe extern "system" fn(*mut c_void) -> HRESULT;
pub type PTGetPrintCapabilitiesFn =
    unsafe extern "system" fn(HPTPROVIDER, *mut IStream, *mut IStream, *mut BSTR) -> HRESULT;
pub type PTGetPrintDeviceCapabilitiesFn =
    unsafe extern "system" fn(HPTPROVIDER, *mut IStream, *mut IStream, *mut BSTR) -> HRESULT;
pub type PTGetPrintDeviceResourcesFn = unsafe extern "system" fn(
    HPTPROVIDER,
    *const u16,
    *mut IStream,
    *mut IStream,
    *mut BSTR,
) -> HRESULT;
pub type PTMergeAndValidatePrintTicketFn = unsafe extern "system" fn(
    HPTPROVIDER,
    *mut IStream,
    *mut IStream,
    u32,
    *mut IStream,
    *mut BSTR,
) -> HRESULT;
pub type PTConvertPrintTicketToDevModeFn = unsafe extern "system" fn(
    HPTPROVIDER,
    *mut IStream,
    u32,
    u32,
    *mut u32,
    *mut *mut c_void,
    *mut BSTR,
) -> HRESULT;
pub type PTConvertDevModeToPrintTicketFn =
    unsafe extern "system" fn(HPTPROVIDER, u32, *mut c_void, u32, *mut IStream) -> HRESULT;

pub const K_USER_DEFAULT_DEVMODE: u32 = 0;
pub const K_PRINTER_DEFAULT_DEVMODE: u32 = 1;
pub const PT_PAGE_SCOPE: u32 = 0;
pub const PT_DOCUMENT_SCOPE: u32 = 1;
pub const PT_JOB_SCOPE: u32 = 2;
pub const S_PT_NO_CONFLICT: HRESULT = 0x00040001;
pub const S_PT_CONFLICT_RESOLVED: HRESULT = 0x00040002;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn resolve<T: Copy>(address: *mut c_void) -> T {
    assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&address));
    unsafe { transmute_copy(&address) }
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &str) -> Option<Self> {
        let wide = wide(name);
        let module = unsafe { LoadLibraryW(wide.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        let address = unsafe { GetProcAddress(self.0, name.as_ptr().cast()) };
        (!address.is_null()).then_some(address)
    }
}

#[derive(Clone, Copy)]
pub struct PrintTicketApi {
    pub query_schema_version_support: PTQuerySchemaVersionSupportFn,
    pub open_provider: PTOpenProviderFn,
    pub open_provider_ex: PTOpenProviderExFn,
    pub close_provider: PTCloseProviderFn,
    pub release_memory: PTReleaseMemoryFn,
    pub get_print_capabilities: PTGetPrintCapabilitiesFn,
    pub get_print_device_capabilities: PTGetPrintDeviceCapabilitiesFn,
    pub get_print_device_resources: PTGetPrintDeviceResourcesFn,
    pub merge_and_validate_print_ticket: PTMergeAndValidatePrintTicketFn,
    pub convert_print_ticket_to_devmode: PTConvertPrintTicketToDevModeFn,
    pub convert_devmode_to_print_ticket: PTConvertDevModeToPrintTicketFn,
}

impl PrintTicketApi {
    pub fn load() -> Option<Self> {
        let module = Module::load("prntvpt.dll")?;
        Some(Self {
            query_schema_version_support: resolve(module.proc(b"PTQuerySchemaVersionSupport\0")?),
            open_provider: resolve(module.proc(b"PTOpenProvider\0")?),
            open_provider_ex: resolve(module.proc(b"PTOpenProviderEx\0")?),
            close_provider: resolve(module.proc(b"PTCloseProvider\0")?),
            release_memory: resolve(module.proc(b"PTReleaseMemory\0")?),
            get_print_capabilities: resolve(module.proc(b"PTGetPrintCapabilities\0")?),
            get_print_device_capabilities: resolve(module.proc(b"PTGetPrintDeviceCapabilities\0")?),
            get_print_device_resources: resolve(module.proc(b"PTGetPrintDeviceResources\0")?),
            merge_and_validate_print_ticket: resolve(
                module.proc(b"PTMergeAndValidatePrintTicket\0")?,
            ),
            convert_print_ticket_to_devmode: resolve(
                module.proc(b"PTConvertPrintTicketToDevMode\0")?,
            ),
            convert_devmode_to_print_ticket: resolve(
                module.proc(b"PTConvertDevModeToPrintTicket\0")?,
            ),
        })
    }
}

pub struct Stream(pub *mut IStream);

impl Drop for Stream {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { (*(self.0 as *mut IUnknown)).Release() };
        }
    }
}

pub fn memory_stream() -> Option<Stream> {
    let mut stream = ptr::null_mut();
    let hr = unsafe { CreateStreamOnHGlobal(ptr::null_mut(), TRUE, &mut stream) };
    (hr == S_OK && !stream.is_null()).then_some(Stream(stream))
}

pub unsafe fn rewind(stream: *mut IStream) -> HRESULT {
    let mut zero: LARGE_INTEGER = unsafe { zeroed() };
    unsafe { *zero.QuadPart_mut() = 0 };
    unsafe { (*stream).Seek(zero, STREAM_SEEK_SET, ptr::null_mut()) }
}

pub fn stream_from_bytes(bytes: &[u8]) -> Option<Stream> {
    let stream = memory_stream()?;
    let mut written = 0;
    let hr = unsafe {
        (*stream.0).Write(
            bytes.as_ptr().cast(),
            u32::try_from(bytes.len()).ok()?,
            &mut written,
        )
    };
    if hr != S_OK || usize::try_from(written).ok()? != bytes.len() {
        return None;
    }
    (unsafe { rewind(stream.0) } == S_OK).then_some(stream)
}

pub unsafe fn stream_size(stream: *mut IStream) -> u64 {
    let mut stat: STATSTG = unsafe { zeroed() };
    if unsafe { (*stream).Stat(&mut stat, STATFLAG_NONAME) } != S_OK {
        return 0;
    }
    unsafe { *stat.cbSize.QuadPart() }
}

pub unsafe fn stream_bytes(stream: *mut IStream) -> Vec<u8> {
    let size = unsafe { stream_size(stream) };
    if size == 0 || size > usize::MAX as u64 {
        return Vec::new();
    }
    if unsafe { rewind(stream) } != S_OK {
        return Vec::new();
    }
    let mut bytes = vec![0; size as usize];
    let mut read = 0;
    let hr = unsafe {
        (*stream).Read(
            bytes.as_mut_ptr().cast(),
            u32::try_from(bytes.len()).unwrap_or(u32::MAX),
            &mut read,
        )
    };
    if hr != S_OK || usize::try_from(read).unwrap_or(0) != bytes.len() {
        return Vec::new();
    }
    bytes
}

pub unsafe fn free_bstr(value: BSTR) {
    if !value.is_null() {
        unsafe { SysFreeString(value) };
    }
}
