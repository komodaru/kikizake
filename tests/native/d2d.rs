//! Shared Direct2D native-test setup.
//!
//! The tests exercise the operating system's COM objects. Factory/device creation is
//! centralized here so each integration test can spend its bulk on the API surface it covers.

#![cfg(windows)]
#![allow(dead_code)]

use winapi::ctypes::c_void;
use std::ptr;

use winapi::shared::dxgi::{IDXGIDevice, IDXGISurface};
use winapi::shared::dxgiformat::DXGI_FORMAT_B8G8R8A8_UNORM;
use winapi::shared::guiddef::GUID;
use winapi::shared::minwindef::FLOAT;
use winapi::shared::ntdef::LARGE_INTEGER;
use winapi::shared::winerror::{HRESULT, S_OK};
use winapi::um::combaseapi::{CoCreateInstance, CoInitializeEx};
use winapi::um::d3d11::{
    D3D11_BIND_RENDER_TARGET, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, ID3D11Device,
    ID3D11Texture2D,
};
use winapi::um::d2d1::{
    D2D1_FACTORY_TYPE_MULTI_THREADED,
    D2D1_FEATURE_LEVEL_DEFAULT, D2D1_MATRIX_3X2_F, D2D1_POINT_2F,
    D2D1_RECT_F, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
    D2D1_RENDER_TARGET_USAGE_NONE, D2D1_SIZE_U, ID2D1RenderTarget,
};
use winapi::um::d2d1_1::{
    D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1, ID2D1Bitmap1, ID2D1Device,
    ID2D1DeviceContext, ID2D1Factory1, ID2D1GdiMetafile,
};
use winapi::um::dcommon::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT};
use winapi::um::dwrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_NORMAL, IDWriteFactory, IDWriteFont, IDWriteFontCollection,
    IDWriteFontFace, IDWriteFontFamily, IDWriteRenderingParams, IDWriteTextFormat, IDWriteTextLayout,
};
use winapi::um::objbase::COINIT_MULTITHREADED;
use winapi::um::objidlbase::{IStream, STREAM_SEEK_SET};
use winapi::um::unknwnbase::IUnknown;
use winapi::um::wingdi::{
    CloseEnhMetaFile, CreateEnhMetaFileW, DeleteEnhMetaFile, GetEnhMetaFileBits, Rectangle,
};
use winapi::um::wincodec::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmap, IWICImagingFactory,
    WICBitmapCacheOnLoad,
};
use winapi::Interface;

use super::dxgi_util::{create_d3d11_device_flags, create_warp_device, resolve, wide, ComPtr as RawComPtr, Module};

pub fn succeeded(hr: HRESULT) -> bool {
    hr >= 0
}

/// A small owning COM pointer for the strongly typed winapi interfaces.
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
            (*(self.0 as *mut IUnknown)).QueryInterface(
                &U::uuidof(),
                &mut result as *mut *mut U as *mut *mut c_void,
            )
        };
        (succeeded(hr) && !result.is_null()).then_some(Com(result))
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

pub unsafe fn create_factory<T: Interface>() -> Option<Com<T>> {
    let module = Module::load("d2d1.dll")?;
    let address = module.proc(b"D2D1CreateFactory\0")?;
    type CreateFactory = unsafe extern "system" fn(
        u32,
        *const GUID,
        *const c_void,
        *mut *mut c_void,
    ) -> HRESULT;
    let create: CreateFactory = resolve(address);
    let mut factory = ptr::null_mut();
    let hr = unsafe {
        create(
            D2D1_FACTORY_TYPE_MULTI_THREADED,
            &T::uuidof(),
            ptr::null(),
            &mut factory,
        )
    };
    (succeeded(hr) && !factory.is_null()).then_some(Com(factory.cast()))
}

pub fn factory1() -> Option<Com<ID2D1Factory1>> {
    unsafe { create_factory() }
}

pub fn wic_factory() -> Option<Com<IWICImagingFactory>> {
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
        (succeeded(hr) && !factory.is_null()).then_some(Com(factory.cast()))
    }
}

pub unsafe fn wic_bitmap(
    factory: *mut IWICImagingFactory,
    width: u32,
    height: u32,
) -> Option<Com<IWICBitmap>> {
    let mut bitmap = ptr::null_mut();
    let hr = unsafe {
        (*factory).CreateBitmap(
            width,
            height,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapCacheOnLoad,
            &mut bitmap,
        )
    };
    (succeeded(hr) && !bitmap.is_null()).then_some(Com(bitmap))
}

pub fn pixel_format() -> D2D1_PIXEL_FORMAT {
    D2D1_PIXEL_FORMAT {
        format: DXGI_FORMAT_B8G8R8A8_UNORM,
        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
    }
}

pub fn render_target_properties() -> D2D1_RENDER_TARGET_PROPERTIES {
    D2D1_RENDER_TARGET_PROPERTIES {
        _type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
        pixelFormat: pixel_format(),
        dpiX: 96.0,
        dpiY: 96.0,
        usage: D2D1_RENDER_TARGET_USAGE_NONE,
        minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
    }
}

pub fn bitmap_properties1(options: u32) -> D2D1_BITMAP_PROPERTIES1 {
    D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: pixel_format(),
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: options,
        colorContext: ptr::null(),
    }
}

pub fn identity() -> D2D1_MATRIX_3X2_F {
    D2D1_MATRIX_3X2_F {
        matrix: [[1.0, 0.0], [0.0, 1.0], [0.0, 0.0]],
    }
}

pub fn point(x: FLOAT, y: FLOAT) -> D2D1_POINT_2F {
    D2D1_POINT_2F { x, y }
}

pub fn rect(left: FLOAT, top: FLOAT, right: FLOAT, bottom: FLOAT) -> D2D1_RECT_F {
    D2D1_RECT_F {
        left,
        top,
        right,
        bottom,
    }
}

pub struct WicTarget {
    pub target: Com<ID2D1RenderTarget>,
    pub bitmap: Com<IWICBitmap>,
    pub wic: Com<IWICImagingFactory>,
    pub factory: Com<ID2D1Factory1>,
}

pub fn wic_target(width: u32, height: u32) -> Option<WicTarget> {
    let factory = factory1()?;
    let wic = wic_factory()?;
    let bitmap = unsafe { wic_bitmap(wic.0, width, height)? };
    let props = render_target_properties();
    let mut target = Com::null();
    let hr = unsafe {
        (*factory.0).CreateWicBitmapRenderTarget(bitmap.0, &props, target.as_mut_ptr())
    };
    if !succeeded(hr) || target.is_null() {
        return None;
    }
    Some(WicTarget {
        target,
        bitmap,
        wic,
        factory,
    })
}



pub struct FontFace {
    pub face: Com<IDWriteFontFace>,
    pub font: Com<IDWriteFont>,
    pub family: Com<IDWriteFontFamily>,
    pub collection: Com<IDWriteFontCollection>,
}

pub fn font_face(factory: *mut IDWriteFactory) -> Option<FontFace> {
    let mut collection = Com::null();
    let hr = unsafe { (*factory).GetSystemFontCollection(collection.as_mut_ptr(), 0) };
    if !succeeded(hr) || collection.is_null() {
        return None;
    }
    let mut family = Com::null();
    let hr = unsafe { (*collection.0).GetFontFamily(0, family.as_mut_ptr()) };
    if !succeeded(hr) || family.is_null() {
        return None;
    }
    let mut font = Com::null();
    let hr = unsafe {
        (*family.0).GetFirstMatchingFont(
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            DWRITE_FONT_STYLE_NORMAL,
            font.as_mut_ptr(),
        )
    };
    if !succeeded(hr) || font.is_null() {
        return None;
    }
    let mut face = Com::null();
    let hr = unsafe { (*font.0).CreateFontFace(face.as_mut_ptr()) };
    if !succeeded(hr) || face.is_null() {
        return None;
    }
    Some(FontFace {
        face,
        font,
        family,
        collection,
    })
}

pub struct DxgiSurface {
    pub surface: Com<IDXGISurface>,
    pub texture: Com<ID3D11Texture2D>,
    pub d3d_context: RawComPtr,
    pub d3d: RawComPtr,
}

pub fn dxgi_surface(width: u32, height: u32) -> Option<DxgiSurface> {
    // Direct2D rejects device children created without BGRA support.
    let (d3d, d3d_context) = create_d3d11_device_flags(5, 0x20)?;
    let desc = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: winapi::shared::dxgitype::DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: D3D11_BIND_RENDER_TARGET,
        CPUAccessFlags: 0,
        MiscFlags: 0,
    };
    let mut texture = Com::null();
    let hr = unsafe {
        (*(d3d.0 as *mut ID3D11Device)).CreateTexture2D(
            &desc,
            ptr::null(),
            texture.as_mut_ptr(),
        )
    };
    if !succeeded(hr) || texture.is_null() {
        return None;
    }
    let surface = unsafe { texture.query::<IDXGISurface>()? };
    Some(DxgiSurface {
        surface,
        texture,
        d3d_context,
        d3d,
    })
}

pub struct Device {
    pub context: Com<ID2D1DeviceContext>,
    pub device: Com<ID2D1Device>,
    pub dxgi: Com<IDXGIDevice>,
    pub d3d_context: RawComPtr,
    pub d3d: RawComPtr,
    pub factory: Com<ID2D1Factory1>,
}

pub fn device() -> Option<Device> {
    let factory = factory1()?;
    // Direct2D rejects devices created without BGRA support with E_INVALIDARG.
    let (d3d, d3d_context) = create_d3d11_device_flags(5, 0x20)?;
    let aliased = Com(d3d.0 as *mut IUnknown);
    let dxgi = unsafe { aliased.query::<IDXGIDevice>()? };
    // `aliased` borrows the reference owned by d3d rather than owning a new one; forget it.
    std::mem::forget(aliased);
    let mut device = Com::null();
    let hr = unsafe { (*factory.0).CreateDevice(dxgi.0, device.as_mut_ptr()) };
    if !succeeded(hr) || device.is_null() {
        return None;
    }
    let mut context = Com::null();
    let hr = unsafe { (*device.0).CreateDeviceContext(0, context.as_mut_ptr()) };
    if !succeeded(hr) || context.is_null() {
        return None;
    }
    Some(Device {
        context,
        device,
        dxgi,
        d3d_context,
        d3d,
        factory,
    })
}

pub unsafe fn device_target_bitmap(
    context: *mut ID2D1DeviceContext,
    width: u32,
    height: u32,
) -> Option<Com<ID2D1Bitmap1>> {
    let props = bitmap_properties1(D2D1_BITMAP_OPTIONS_TARGET);
    let mut bitmap = Com::null();
    let hr = unsafe {
        (*context).CreateBitmap(
            D2D1_SIZE_U { width, height },
            ptr::null(),
            0,
            &props,
            bitmap.as_mut_ptr(),
        )
    };
    if !succeeded(hr) || bitmap.is_null() {
        return None;
    }
    unsafe { (*context).SetTarget(bitmap.0.cast()) };
    Some(bitmap)
}


#[link(name = "gdi32")]
unsafe extern "system" {}
#[link(name = "ole32")]
unsafe extern "system" {}

pub fn memory_stream(bytes: &[u8]) -> Option<Com<IStream>> {
    let mut stream = ptr::null_mut();
    let hr = unsafe { winapi::um::combaseapi::CreateStreamOnHGlobal(ptr::null_mut(), 1, &mut stream) };
    if !succeeded(hr) || stream.is_null() {
        return None;
    }
    let stream = Com(stream);
    let mut written = 0;
    let hr = unsafe { (*stream.0).Write(bytes.as_ptr().cast(), bytes.len() as u32, &mut written) };
    if !succeeded(hr) || written != bytes.len() as u32 {
        return None;
    }
    let mut zero = unsafe { std::mem::zeroed::<LARGE_INTEGER>() };
    unsafe { *zero.QuadPart_mut() = 0 };
    let hr = unsafe { (*stream.0).Seek(zero, STREAM_SEEK_SET, ptr::null_mut()) };
    succeeded(hr).then_some(stream)
}

pub fn empty_emf() -> Vec<u8> {
    unsafe {
        let dc = CreateEnhMetaFileW(ptr::null_mut(), ptr::null(), ptr::null(), ptr::null());
        if dc.is_null() {
            return Vec::new();
        }
        Rectangle(dc, 0, 0, 8, 8);
        let metafile = CloseEnhMetaFile(dc);
        if metafile.is_null() {
            return Vec::new();
        }
        let size = GetEnhMetaFileBits(metafile, 0, ptr::null_mut());
        let mut bytes = vec![0u8; size as usize];
        let copied = GetEnhMetaFileBits(metafile, size, bytes.as_mut_ptr());
        DeleteEnhMetaFile(metafile);
        bytes.truncate(copied as usize);
        bytes
    }
}

pub fn gdi_metafile(factory: *mut ID2D1Factory1) -> Option<(Com<ID2D1GdiMetafile>, Com<IStream>)> {
    let bytes = empty_emf();
    if bytes.is_empty() {
        return None;
    }
    let stream = memory_stream(&bytes)?;
    let mut metafile = Com::null();
    let hr = unsafe { (*factory).CreateGdiMetafile(stream.0, metafile.as_mut_ptr()) };
    (succeeded(hr) && !metafile.is_null()).then_some((metafile, stream))
}

pub struct Dwrite {
    pub layout: Com<IDWriteTextLayout>,
    pub format: Com<IDWriteTextFormat>,
    pub rendering: Com<IDWriteRenderingParams>,
    pub factory: Com<IDWriteFactory>,
}

pub fn dwrite() -> Option<Dwrite> {
    let module = Module::load("dwrite.dll")?;
    let address = module.proc(b"DWriteCreateFactory\x00")?;
    type CreateFactory =
        unsafe extern "system" fn(u32, *const GUID, *mut *mut IUnknown) -> HRESULT;
    let create: CreateFactory = resolve(address);
    let mut factory = ptr::null_mut();
    let hr = unsafe { create(DWRITE_FACTORY_TYPE_SHARED, &IDWriteFactory::uuidof(), &mut factory) };
    if !succeeded(hr) || factory.is_null() {
        return None;
    }
    let factory = Com(factory.cast::<IDWriteFactory>());
    let family = wide("Segoe UI");
    let locale = wide("en-us");
    let mut format = Com::null();
    let hr = unsafe {
        (*factory.0).CreateTextFormat(
            family.as_ptr(),
            ptr::null_mut(),
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            12.0,
            locale.as_ptr(),
            format.as_mut_ptr(),
        )
    };
    if !succeeded(hr) || format.is_null() {
        return None;
    }
    let text = wide("D2D");
    let mut layout = Com::null();
    let hr = unsafe {
        (*factory.0).CreateTextLayout(
            text.as_ptr(),
            3,
            format.0,
            200.0,
            100.0,
            layout.as_mut_ptr(),
        )
    };
    if !succeeded(hr) || layout.is_null() {
        return None;
    }
    let mut rendering = Com::null();
    let hr = unsafe { (*factory.0).CreateRenderingParams(rendering.as_mut_ptr()) };
    if !succeeded(hr) || rendering.is_null() {
        return None;
    }
    Some(Dwrite {
        layout,
        format,
        rendering,
        factory,
    })
}

// ---------------------------------------------------------------------------
// Minimal COM object support for the callback interfaces the tests implement.

use std::cell::Cell;

/// Header shared by every implemented COM object: the vtable pointer comes first
/// so the object pointer is the interface pointer, and the reference count follows.
#[repr(C)]
pub struct ObjectHeader {
    pub vtbl: *const c_void,
    pub refcount: Cell<u32>,
}

pub unsafe fn object_add_ref(this: *mut c_void) -> u32 {
    let header = this.cast::<ObjectHeader>();
    let count = (*header).refcount.get() + 1;
    (*header).refcount.set(count);
    count
}

/// Returns the new count; the object itself is never freed because the tests
/// leak their implementations deliberately (statically allocated or leaked boxes).
pub unsafe fn object_release(this: *mut c_void) -> u32 {
    let header = this.cast::<ObjectHeader>();
    let count = (*header).refcount.get().saturating_sub(1);
    (*header).refcount.set(count);
    count
}

pub fn new_object<T>(object: T) -> *mut T {
    Box::leak(Box::new(object))
}

/// ID2D1GdiMetafileSink1 implements both ProcessRecord variants: the vtable order is
/// IUnknown, then the base three-argument ProcessRecord, then the flags-taking one.
pub const IID_ID2D1_GDI_METAFILE_SINK: super::dxgi_util::Guid = super::dxgi_util::guid(
    0x82237326, 0x8111, 0x4f7c, [0xbc, 0xf4, 0xb5, 0xc1, 0x17, 0x55, 0x64, 0xfe],
);
pub const IID_ID2D1_GDI_METAFILE_SINK1: super::dxgi_util::Guid = super::dxgi_util::guid(
    0xfd0ecb6b, 0x91e6, 0x411e, [0x86, 0x55, 0x39, 0x5e, 0x76, 0x0f, 0x91, 0xb4],
);
pub const IID_ID2D1_GDI_METAFILE1: super::dxgi_util::Guid = super::dxgi_util::guid(
    0x2e69f9e8, 0xdd3f, 0x4bf9, [0x95, 0xba, 0xc0, 0x4f, 0x49, 0xd7, 0x88, 0xdf],
);

#[repr(C)]
pub struct MetafileSinkVtbl {
    pub query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    pub add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    pub release: unsafe extern "system" fn(*mut c_void) -> u32,
    pub process_record: unsafe extern "system" fn(*mut c_void, u32, *const c_void, u32) -> HRESULT,
    pub process_record1: unsafe extern "system" fn(*mut c_void, u32, *const c_void, u32, u32) -> HRESULT,
}

#[repr(C)]
pub struct MetafileSink {
    pub vtbl: &'static MetafileSinkVtbl,
    pub refcount: Cell<u32>,
    pub records: Cell<u32>,
    pub flagged: Cell<u32>,
}

unsafe extern "system" fn sink_query_interface(
    this: *mut c_void,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<super::dxgi_util::Guid>();
    let unknown = super::dxgi_util::guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_ID2D1_GDI_METAFILE_SINK || *iid == IID_ID2D1_GDI_METAFILE_SINK1 {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn sink_process_record(
    this: *mut c_void,
    _record_type: u32,
    _data: *const c_void,
    _size: u32,
) -> HRESULT {
    let sink = this.cast::<MetafileSink>();
    (*sink).records.set((*sink).records.get() + 1);
    S_OK
}

unsafe extern "system" fn sink_process_record1(
    this: *mut c_void,
    record_type: u32,
    data: *const c_void,
    size: u32,
    _flags: u32,
) -> HRESULT {
    let sink = this.cast::<MetafileSink>();
    (*sink).flagged.set((*sink).flagged.get() + 1);
    sink_process_record(this, record_type, data, size)
}

unsafe extern "system" fn object_add_ref_fn(this: *mut c_void) -> u32 {
    object_add_ref(this)
}

unsafe extern "system" fn object_release_fn(this: *mut c_void) -> u32 {
    object_release(this)
}

pub static METAFILE_SINK_VTBL: MetafileSinkVtbl = MetafileSinkVtbl {
    query_interface: sink_query_interface,
    add_ref: object_add_ref_fn,
    release: object_release_fn,
    process_record: sink_process_record,
    process_record1: sink_process_record1,
};

pub fn metafile_sink() -> *mut MetafileSink {
    new_object(MetafileSink {
        vtbl: &METAFILE_SINK_VTBL,
        refcount: Cell::new(1),
        records: Cell::new(0),
        flagged: Cell::new(0),
    })
}
