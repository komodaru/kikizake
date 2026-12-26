#![cfg(windows)]

use std::ptr;

use winapi::shared::guiddef::GUID;
use winapi::shared::minwindef::TRUE;
use winapi::shared::winerror::{HRESULT, S_OK};
use winapi::um::combaseapi::{CoCreateInstance, CoInitializeEx, CreateStreamOnHGlobal};
use winapi::um::objbase::COINIT_MULTITHREADED;
use winapi::shared::ntdef::LARGE_INTEGER;
use winapi::um::objidlbase::{IEnumUnknown, IStream, STREAM_SEEK_SET};
use winapi::um::unknwnbase::IUnknown;
use winapi::Interface;
use winapi::um::wincodec::{
    CLSID_WICImagingFactory, GUID_ContainerFormatBmp, GUID_ContainerFormatJpeg,
    GUID_ContainerFormatPng, GUID_WICPixelFormat32bppBGRA,
    IWICBitmap, IWICBitmapDecoder, IWICBitmapEncoder, IWICBitmapFrameDecode,
    IWICBitmapFrameEncode, IWICBitmapSource, IWICImagingFactory, WICBitmapCacheOnLoad,
    WICBitmapEncoderNoCache, WICDecodeMetadataCacheOnLoad,
};

#[link(name = "ole32")]
unsafe extern "system" {}
#[link(name = "windowscodecs")]
unsafe extern "system" {}
#[link(name = "gdi32")]
unsafe extern "system" {}
#[link(name = "user32")]
unsafe extern "system" {}

pub fn succeeded(hr: HRESULT) -> bool {
    hr >= 0
}

pub unsafe fn release(object: *mut IUnknown) {
    if !object.is_null() {
        unsafe { (*object).Release() };
    }
}

pub unsafe fn query<T>(object: *mut IUnknown, iid: &GUID) -> *mut T {
    if object.is_null() {
        return ptr::null_mut();
    }
    let mut answer = ptr::null_mut();
    let hr = unsafe { (*object).QueryInterface(iid, &mut answer) };
    if succeeded(hr) {
        answer.cast()
    } else {
        ptr::null_mut()
    }
}

pub struct Com<'a> {
    pub factory: *mut IWICImagingFactory,
    marker: std::marker::PhantomData<&'a mut IWICImagingFactory>,
}

impl Com<'_> {
    pub fn new() -> Option<Self> {
        unsafe {
            let hr = CoInitializeEx(ptr::null_mut(), COINIT_MULTITHREADED);
            if !succeeded(hr) {
                return None;
            }
            let mut factory = ptr::null_mut();
            let hr = CoCreateInstance(
                &CLSID_WICImagingFactory,
                ptr::null_mut(),
                1,
                &IWICImagingFactory::uuidof(),
                &mut factory,
            );
            if !succeeded(hr) {
                return None;
            }
            Some(Self {
                factory: factory.cast(),
                marker: std::marker::PhantomData,
            })
        }
    }
}

impl Drop for Com<'_> {
    fn drop(&mut self) {
        unsafe { release(self.factory.cast()) };
    }
}

pub unsafe fn memory_stream() -> *mut IStream {
    let mut stream = ptr::null_mut();
    let hr = unsafe { CreateStreamOnHGlobal(ptr::null_mut(), TRUE, &mut stream) };
    if succeeded(hr) {
        stream
    } else {
        ptr::null_mut()
    }
}

pub unsafe fn create_bitmap(
    factory: *mut IWICImagingFactory,
    width: u32,
    height: u32,
) -> *mut IWICBitmap {
    let mut bitmap = ptr::null_mut();
    let hr = unsafe {
        (*factory).CreateBitmap(
            width,
            height,
            &GUID_WICPixelFormat32bppBGRA,
            WICBitmapCacheOnLoad,
            &mut bitmap,
        )
    };
    if succeeded(hr) {
        bitmap
    } else {
        ptr::null_mut()
    }
}

pub fn bmp_2x2() -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"BM");
    bytes.extend_from_slice(&(70u32).to_le_bytes());
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    bytes.extend_from_slice(&(54u32).to_le_bytes());
    bytes.extend_from_slice(&(40u32).to_le_bytes());
    bytes.extend_from_slice(&(2i32).to_le_bytes());
    bytes.extend_from_slice(&(2i32).to_le_bytes());
    bytes.extend_from_slice(&(1u16).to_le_bytes());
    bytes.extend_from_slice(&(24u16).to_le_bytes());
    bytes.extend_from_slice(&(0u32).to_le_bytes());
    bytes.extend_from_slice(&(16u32).to_le_bytes());
    bytes.extend_from_slice(&(2835i32).to_le_bytes());
    bytes.extend_from_slice(&(2835i32).to_le_bytes());
    bytes.extend_from_slice(&(0u32).to_le_bytes());
    bytes.extend_from_slice(&(0u32).to_le_bytes());
    bytes.extend_from_slice(&[
        255, 0, 0, 0, 255, 0, 0, 0, 0, 255, 255, 0, 255, 255, 255, 0,
    ]);
    bytes
}

pub unsafe fn decoder(
    factory: *mut IWICImagingFactory,
    bytes: &[u8],
    container: &GUID,
) -> (*mut IStream, *mut IWICBitmapDecoder) {
    let stream = unsafe { memory_stream() };
    if stream.is_null() {
        return (ptr::null_mut(), ptr::null_mut());
    }
    let mut written_count = 0;
    let hr = unsafe {
        (*stream).Write(
            bytes.as_ptr().cast(),
            bytes.len() as u32,
            &mut written_count,
        )
    };
    if !succeeded(hr) {
        unsafe { release(stream.cast()) };
        return (ptr::null_mut(), ptr::null_mut());
    }
    let mut decoder = ptr::null_mut();
    let hr = unsafe {
        (*factory).CreateDecoderFromStream(
            stream,
            ptr::null(),
            WICDecodeMetadataCacheOnLoad,
            &mut decoder,
        )
    };
    if !succeeded(hr) {
        unsafe { release(stream.cast()) };
        return (ptr::null_mut(), ptr::null_mut());
    }
    let mut actual = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    unsafe { (*decoder).GetContainerFormat(&mut actual) };
    if actual.Data1 != container.Data1 {
        unsafe {
            release(decoder.cast());
            release(stream.cast());
        }
        return (ptr::null_mut(), ptr::null_mut());
    }
    (stream, decoder)
}

pub unsafe fn bmp_decoder(factory: *mut IWICImagingFactory) -> (*mut IStream, *mut IWICBitmapDecoder) {
    unsafe { decoder(factory, &bmp_2x2(), &GUID_ContainerFormatBmp) }
}

pub unsafe fn first_frame(decoder: *mut IWICBitmapDecoder) -> *mut IWICBitmapFrameDecode {
    let mut frame = ptr::null_mut();
    let hr = unsafe { (*decoder).GetFrame(0, &mut frame) };
    if succeeded(hr) {
        frame
    } else {
        ptr::null_mut()
    }
}

pub unsafe fn encoder(
    factory: *mut IWICImagingFactory,
    container: &GUID,
) -> (*mut IStream, *mut IWICBitmapEncoder, *mut IWICBitmapFrameEncode) {
    let stream = unsafe { memory_stream() };
    if stream.is_null() {
        return (ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
    }
    let mut encoder = ptr::null_mut();
    let hr = unsafe { (*factory).CreateEncoder(container, ptr::null(), &mut encoder) };
    if succeeded(hr) {
        let hr = unsafe { (*encoder).Initialize(stream, WICBitmapEncoderNoCache) };
        if succeeded(hr) {
            let mut frame = ptr::null_mut();
            let mut bag = ptr::null_mut();
            let hr = unsafe { (*encoder).CreateNewFrame(&mut frame, &mut bag) };
            if succeeded(hr) {
                if !bag.is_null() {
                    unsafe { release(bag.cast()) };
                }
                return (stream, encoder, frame);
            }
        }
        unsafe { release(encoder.cast()) };
    }
    unsafe { release(stream.cast()) };
    (ptr::null_mut(), ptr::null_mut(), ptr::null_mut())
}

pub unsafe fn png_encoder(
    factory: *mut IWICImagingFactory,
) -> (*mut IStream, *mut IWICBitmapEncoder, *mut IWICBitmapFrameEncode) {
    unsafe { encoder(factory, &GUID_ContainerFormatPng) }
}

pub unsafe fn jpeg_encoder(
    factory: *mut IWICImagingFactory,
) -> (*mut IStream, *mut IWICBitmapEncoder, *mut IWICBitmapFrameEncode) {
    unsafe { encoder(factory, &GUID_ContainerFormatJpeg) }
}

pub unsafe fn finish_frame(frame: *mut IWICBitmapFrameEncode) -> HRESULT {
    let hr = unsafe { (*frame).Initialize(ptr::null_mut()) };
    if !succeeded(hr) {
        return hr;
    }
    let hr = unsafe { (*frame).SetSize(2, 2) };
    if !succeeded(hr) {
        return hr;
    }
    let mut format = GUID_WICPixelFormat32bppBGRA;
    let hr = unsafe { (*frame).SetPixelFormat(&mut format) };
    if !succeeded(hr) {
        return hr;
    }
    let pixels = [0u8; 16];
    let hr = unsafe { (*frame).WritePixels(2, 8, 16, pixels.as_ptr().cast_mut()) };
    if !succeeded(hr) {
        return hr;
    }
    unsafe { (*frame).Commit() }
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub unsafe fn first_component<T>(
    factory: *mut IWICImagingFactory,
    component_types: u32,
    iid: &GUID,
) -> *mut T {
    let mut enumerator = ptr::null_mut();
    let hr = unsafe { (*factory).CreateComponentEnumerator(component_types, 0, &mut enumerator) };
    if !succeeded(hr) {
        return ptr::null_mut();
    }
    let mut answer = ptr::null_mut();
    loop {
        let mut item = ptr::null_mut();
        let mut fetched = 0;
        let hr = unsafe { (*enumerator).Next(1, &mut item, &mut fetched) };
        if hr != S_OK || fetched == 0 || item.is_null() {
            break;
        }
        let candidate: *mut T = unsafe { query(item.cast(), iid) };
        unsafe { release(item.cast()) };
        if !candidate.is_null() {
            answer = candidate;
            break;
        }
    }
    unsafe { release(enumerator.cast::<IEnumUnknown>().cast()) };
    answer
}

pub unsafe fn encoded_decoder(
    factory: *mut IWICImagingFactory,
    container: &GUID,
) -> (*mut IStream, *mut IWICBitmapDecoder) {
    let (stream, encoder, frame) = unsafe { encoder(factory, container) };
    if stream.is_null() {
        return (ptr::null_mut(), ptr::null_mut());
    }
    let bitmap = unsafe { create_bitmap(factory, 2, 2) };
    let mut hr = unsafe { (*frame).Initialize(ptr::null_mut()) };
    if succeeded(hr) {
        hr = unsafe { (*frame).SetSize(2, 2) };
    }
    let mut format = GUID_WICPixelFormat32bppBGRA;
    if succeeded(hr) {
        hr = unsafe { (*frame).SetPixelFormat(&mut format) };
    }
    if succeeded(hr) {
        hr = unsafe { (*frame).WriteSource(bitmap.cast::<IWICBitmapSource>(), ptr::null()) };
    }
    if succeeded(hr) {
        hr = unsafe { (*frame).Commit() };
    }
    if succeeded(hr) {
        hr = unsafe { (*encoder).Commit() };
    }
    unsafe {
        release(frame.cast());
        release(encoder.cast());
        release(bitmap.cast());
    }
    if !succeeded(hr) {
        unsafe { release(stream.cast()) };
        return (ptr::null_mut(), ptr::null_mut());
    }
    let mut zero = unsafe { std::mem::zeroed::<LARGE_INTEGER>() };
    unsafe { *zero.QuadPart_mut() = 0 };
    hr = unsafe { (*stream).Seek(zero, STREAM_SEEK_SET, ptr::null_mut()) };
    if !succeeded(hr) {
        unsafe { release(stream.cast()) };
        return (ptr::null_mut(), ptr::null_mut());
    }
    let mut decoder = ptr::null_mut();
    hr = unsafe {
        (*factory).CreateDecoderFromStream(
            stream,
            ptr::null(),
            WICDecodeMetadataCacheOnLoad,
            &mut decoder,
        )
    };
    if !succeeded(hr) {
        unsafe { release(stream.cast()) };
        return (ptr::null_mut(), ptr::null_mut());
    }
    (stream, decoder)
}

pub fn guid_eq(a: &GUID, b: &GUID) -> bool {
    a.Data1 == b.Data1 && a.Data2 == b.Data2 && a.Data3 == b.Data3 && a.Data4 == b.Data4
}


pub const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> GUID {
    GUID {
        Data1: data1,
        Data2: data2,
        Data3: data3,
        Data4: data4,
    }
}

pub const GUID_CONTAINERFORMATHEIF_VALUE: GUID =
    guid(0xe1e62521, 0x6787, 0x405b, [0xa3, 0x39, 0x50, 0x07, 0x15, 0xb5, 0x76, 0x3f]);
pub const GUID_CONTAINERFORMATRAW_VALUE: GUID =
    guid(0xfe99ce60, 0xf19c, 0x433c, [0xa3, 0xae, 0x00, 0xac, 0xef, 0xa9, 0xca, 0x21]);

pub const IID_IWICBitmapFrameChainReader_VALUE: GUID =
    guid(0x0c599495, 0xa120, 0x4222, [0x91, 0x30, 0xa8, 0xc2, 0x94, 0x10, 0xbd, 0x0b]);
pub const IID_IWICBitmapFrameChainWriter_VALUE: GUID =
    guid(0x40d9ea28, 0x4768, 0x47b3, [0x8c, 0x12, 0x55, 0x8a, 0x48, 0xe9, 0x8e, 0x38]);
pub const IID_IWICBitmapSourceTransform2_VALUE: GUID =
    guid(0xc3373fdf, 0x6d39, 0x4e5f, [0x8e, 0x79, 0xbf, 0x40, 0xc0, 0xb7, 0xed, 0x77]);
pub const IID_IWICBitmapToneMapper_VALUE: GUID =
    guid(0x44728ded, 0x1edf, 0x4fe9, [0xb5, 0x0b, 0xc8, 0x9a, 0x26, 0x4c, 0x94, 0x39]);
pub const IID_IWICDisplayAdaptationControl_VALUE: GUID =
    guid(0xde9d91d2, 0x70b4, 0x4f41, [0x83, 0x6c, 0x25, 0xfc, 0xd3, 0x96, 0x26, 0xd3]);
pub const IID_IWICDisplayAdaptationControl2_VALUE: GUID =
    guid(0xd7508d29, 0x3ab7, 0x447e, [0xa6, 0x76, 0x4d, 0x80, 0xd7, 0xde, 0x72, 0x6b]);
pub const IID_IWICD3DTextureSource_VALUE: GUID =
    guid(0xcaf65cc4, 0x8ebe, 0x4718, [0xa2, 0x1f, 0x8d, 0xbf, 0x40, 0xbb, 0x7e, 0x25]);

pub const S_FALSE: HRESULT = 1;
pub const WINCODEC_ERR_UNSUPPORTEDOPERATION: HRESULT = 0x88982f81_u32 as HRESULT;
pub const WINCODEC_ERR_CODECNOTHUMBNAIL: HRESULT = 0x88982f44_u32 as HRESULT;
pub const WINCODEC_ERR_NOCOMPONENT: HRESULT = 0x88982f8b_u32 as HRESULT;
pub const E_NOINTERFACE: HRESULT = 0x80004002_u32 as HRESULT;
pub const WINCODEC_OK: HRESULT = S_OK;
