//! Native Direct2D coverage for the miscellanous surface: bitmap memory mapping,
//! device state, metafile streaming, geometry measurement, versioned creation
//! chains and the exported helper functions.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::ptr;

use native::d2d::*;
use native::dxgi_util::{resolve, vtable, Module};
use winapi::shared::winerror::S_OK;
use winapi::um::d2d1::*;
use winapi::um::d2d1_1::*;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

#[test]
fn d2d_bitmap1_color_context_options_surface_and_mapping() {
    let Some(dev) = device() else {
        skip("device creation failed");
        return;
    };
    unsafe {
        // A CPU-readable bitmap supports Map/Unmap; a target bitmap answers the queries.
        let mut props = bitmap_properties1(D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW);
        let mut bitmap = Com::<ID2D1Bitmap1>::null();
        let hr = (*dev.context.0).CreateBitmap(
            D2D1_SIZE_U { width: 8, height: 8 },
            ptr::null(),
            0,
            &props,
            bitmap.as_mut_ptr(),
        );
        assert_eq!(hr, S_OK);
        let mut color_context = ptr::null_mut();
        (*bitmap.0).GetColorContext(&mut color_context);
        if !color_context.is_null() {
            (*(color_context as *mut winapi::um::unknwnbase::IUnknown)).Release();
        }
        assert_eq!(
            (*bitmap.0).GetOptions(),
            D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW
        );
        let mut surface = ptr::null_mut();
        let hr = (*bitmap.0).GetSurface(&mut surface);
        assert!(hr == S_OK || hr == winapi::shared::winerror::E_INVALIDARG || hr == winapi::shared::winerror::WINCODEC_ERR_UNSUPPORTEDOPERATION as i32);
        if !surface.is_null() {
            (*(surface as *mut winapi::um::unknwnbase::IUnknown)).Release();
        }
        let mut mapped = D2D1_MAPPED_RECT { pitch: 0, bits: ptr::null_mut() };
        if (*bitmap.0).Map(D2D1_MAP_OPTIONS_READ, &mut mapped) == S_OK {
            assert!(!mapped.bits.is_null());
            assert_eq!((*bitmap.0).Unmap(), S_OK);
        }
        let _ = props;

        // GetSurface on a bitmap backed by a DXGI surface succeeds.
        if let Some(dxgi) = dxgi_surface(8, 8) {
            let props2 = bitmap_properties1(0);
            let mut surface_bitmap = Com::<ID2D1Bitmap1>::null();
            let hr = (*dev.context.0).CreateBitmapFromDxgiSurface(
                dxgi.surface.0,
                &props2,
                surface_bitmap.as_mut_ptr(),
            );
            if hr == S_OK && !surface_bitmap.is_null() {
                let mut out = ptr::null_mut();
                assert_eq!((*surface_bitmap.0).GetSurface(&mut out), S_OK);
                if !out.is_null() {
                    (*(out as *mut winapi::um::unknwnbase::IUnknown)).Release();
                }
            }
        }
    }
}

#[test]
fn d2d_device_texture_memory_limits_and_clear_resources() {
    let Some(dev) = device() else {
        skip("device creation failed");
        return;
    };
    unsafe {
        let before = (*dev.device.0).GetMaximumTextureMemory();
        (*dev.device.0).SetMaximumTextureMemory(before);
        (*dev.device.0).SetMaximumTextureMemory(1 << 20);
        assert_eq!((*dev.device.0).GetMaximumTextureMemory(), 1 << 20);
        (*dev.device.0).SetMaximumTextureMemory(before);
        (*dev.device.0).ClearResources(0);
        (*dev.device.0).ClearResources(1000);
    }
}

#[test]
fn d2d_exported_functions_compute_scale_create_device_and_mesh_points() {
    let Some(module) = Module::load("d2d1.dll") else {
        skip("d2d1.dll is unavailable");
        return;
    };
    unsafe {
        type ComputeMaximumScaleFactor = unsafe extern "system" fn(*const D2D1_MATRIX_3X2_F) -> f32;
        if let Some(address) = module.proc(b"D2D1ComputeMaximumScaleFactor\0") {
            let fun: ComputeMaximumScaleFactor = resolve(address);
            let mut matrix = identity();
            matrix.matrix[0][0] = 2.0;
            let scale = fun(&matrix);
            assert!(scale >= 0.0);
        }
        type GetMeshPoints = unsafe extern "system" fn(
            *const D2D1_POINT_2F, *const D2D1_POINT_2F, *const D2D1_POINT_2F, *const D2D1_POINT_2F,
            *const D2D1_POINT_2F, *const D2D1_POINT_2F, *const D2D1_POINT_2F, *const D2D1_POINT_2F,
            *const D2D1_POINT_2F, *const D2D1_POINT_2F, *const D2D1_POINT_2F, *const D2D1_POINT_2F,
            *mut D2D1_POINT_2F, *mut D2D1_POINT_2F, *mut D2D1_POINT_2F, *mut D2D1_POINT_2F,
        );
        if let Some(address) = module.proc(b"D2D1GetGradientMeshInteriorPointsFromCoonsPatch\0") {
            let fun: GetMeshPoints = resolve(address);
            let corners = [point(0.0, 0.0); 12];
            let (mut t11, mut t12, mut t21, mut t22) = (point(0.0, 0.0), point(0.0, 0.0), point(0.0, 0.0), point(0.0, 0.0));
            fun(
                &corners[0], &corners[1], &corners[2], &corners[3],
                &corners[4], &corners[5], &corners[6], &corners[7],
                &corners[8], &corners[9], &corners[10], &corners[11],
                &mut t11, &mut t12, &mut t21, &mut t22,
            );
        }
        // D2D1CreateDevice / D2D1CreateDeviceContext construct objects without a factory.
        type CreateDevice = unsafe extern "system" fn(
            *mut winapi::shared::dxgi::IDXGIDevice,
            *const D2D1_CREATION_PROPERTIES,
            *mut *mut ID2D1Device,
        ) -> i32;
        let Some(dev) = device() else {
            skip("device creation failed");
            return;
        };
        if let Some(address) = module.proc(b"D2D1CreateDevice\0") {
            let fun: CreateDevice = resolve(address);
            let mut out = Com::<ID2D1Device>::null();
            let hr = fun(dev.dxgi.0, ptr::null(), out.as_mut_ptr());
            assert_eq!(hr, S_OK);
            assert!(!out.is_null());
        }
        type CreateDeviceContext = unsafe extern "system" fn(
            *mut winapi::shared::dxgi::IDXGISurface,
            *const D2D1_CREATION_PROPERTIES,
            *mut *mut ID2D1DeviceContext,
        ) -> i32;
        if let Some(address) = module.proc(b"D2D1CreateDeviceContext\0") {
            let fun: CreateDeviceContext = resolve(address);
            if let Some(dxgi) = dxgi_surface(8, 8) {
                let mut out = Com::<ID2D1DeviceContext>::null();
                let hr = fun(dxgi.surface.0, ptr::null(), out.as_mut_ptr());
                assert_eq!(hr, S_OK);
                assert!(!out.is_null());
            }
        }
    }
}

// The versioned creation chains redeclare their creation method on every interface
// version. Each catalog entry is a distinct vtable slot, so every version must be
// queried and called separately; Factory8/Device7 predate winapi 0.3.9 and are
// resolved manually one slot past the last winapi-modelled version.

use native::dxgi_util::guid;
use winapi::shared::guiddef::GUID;
use winapi::um::d2d1_2::{ID2D1Device1, ID2D1DeviceContext1, ID2D1Factory2};
use winapi::um::d2d1_3::{
    ID2D1Device2, ID2D1Device3, ID2D1Device4, ID2D1Device5, ID2D1Device6, ID2D1DeviceContext2,
    ID2D1DeviceContext3, ID2D1DeviceContext4, ID2D1DeviceContext5, ID2D1Factory3, ID2D1Factory4,
    ID2D1Factory5, ID2D1Factory6, ID2D1Factory7,
};

const IID_ID2D1_FACTORY8: native::dxgi_util::Guid =
    guid(0x677c9311, 0xf36d, 0x4b1f, [0xae, 0x86, 0x86, 0xd1, 0x22, 0x3f, 0xfd, 0x3a]);
const IID_ID2D1_DEVICE7: native::dxgi_util::Guid =
    guid(0xf07c8968, 0xdd4e, 0x4ba6, [0x9c, 0xbd, 0xeb, 0x6d, 0x37, 0x52, 0xdc, 0xbb]);
const IID_ID2D1_DEVICECONTEXT7: native::dxgi_util::Guid =
    guid(0xec891cf7, 0x9b69, 0x4851, [0x9d, 0xef, 0x4e, 0x09, 0x15, 0x77, 0x1e, 0x62]);

#[test]
fn d2d_factory_version_chain_creates_devices() {
    use winapi::um::d2d1_1::ID2D1Factory1;
    let Some(dxgi_dev) = device().map(|d| d.dxgi) else {
        skip("device creation failed");
        return;
    };
    unsafe {
        macro_rules! versioned {
            ($ty:ty, $out:ty) => {{
                let Some(factory) = create_factory::<$ty>() else {
                    skip(concat!(stringify!($ty), " is unavailable"));
                    return;
                };
                let mut out: *mut $out = ptr::null_mut();
                let hr = (*factory.0).CreateDevice(dxgi_dev.0, &mut out);
                assert_eq!(hr, S_OK);
                assert!(!out.is_null());
                (*(out as *mut winapi::um::unknwnbase::IUnknown)).Release();
            }};
        }
        versioned!(ID2D1Factory1, ID2D1Device);
        versioned!(ID2D1Factory2, ID2D1Device1);
        versioned!(ID2D1Factory3, ID2D1Device2);
        versioned!(ID2D1Factory4, ID2D1Device3);
        versioned!(ID2D1Factory5, ID2D1Device4);
        versioned!(ID2D1Factory6, ID2D1Device5);
        versioned!(ID2D1Factory7, ID2D1Device6);

        // ID2D1Factory8: the interface extends Factory7 by exactly one redeclared
        // CreateDevice slot, which sits one past the end of the Factory7 vtable.
        let module = Module::load("d2d1.dll").expect("d2d1.dll");
        let address = module.proc(b"D2D1CreateFactory\0").expect("D2D1CreateFactory");
        type CreateFactory = unsafe extern "system" fn(
            u32,
            *const GUID,
            *const winapi::ctypes::c_void,
            *mut *mut winapi::ctypes::c_void,
        ) -> i32;
        let create: CreateFactory = resolve(address);
        let mut factory8: *mut winapi::ctypes::c_void = ptr::null_mut();
        let iid = IID_ID2D1_FACTORY8;
        let hr = create(
            D2D1_FACTORY_TYPE_MULTI_THREADED,
            &iid as *const _ as *const GUID,
            ptr::null(),
            &mut factory8,
        );
        if hr != S_OK || factory8.is_null() {
            skip("ID2D1Factory8 is unavailable");
            return;
        }
        type CreateDevice8 = unsafe extern "system" fn(
            *mut winapi::ctypes::c_void,
            *mut winapi::shared::dxgi::IDXGIDevice,
            *mut *mut winapi::ctypes::c_void,
        ) -> i32;
        let slot = std::mem::size_of::<winapi::um::d2d1_3::ID2D1Factory7Vtbl>()
            / std::mem::size_of::<usize>();
        let create_device: CreateDevice8 = vtable(factory8.cast(), slot);
        let mut device7: *mut winapi::ctypes::c_void = ptr::null_mut();
        let hr = create_device(factory8, dxgi_dev.0, &mut device7);
        assert_eq!(hr, S_OK);
        assert!(!device7.is_null());

        // ID2D1Device7::CreateDeviceContext likewise extends the Device6 vtable.
        type CreateContext7 = unsafe extern "system" fn(
            *mut winapi::ctypes::c_void,
            u32,
            *mut *mut winapi::ctypes::c_void,
        ) -> i32;
        let slot = std::mem::size_of::<winapi::um::d2d1_3::ID2D1Device6Vtbl>()
            / std::mem::size_of::<usize>();
        let create_context: CreateContext7 = vtable(device7.cast(), slot);
        let mut context7: *mut winapi::ctypes::c_void = ptr::null_mut();
        let hr = create_context(device7, 0, &mut context7);
        assert_eq!(hr, S_OK);
        assert!(!context7.is_null());

        // ID2D1DeviceContext7 glyph paint methods: GetPaintFeatureLevel,
        // DrawPaintGlyphRun and DrawGlyphRunWithColorSupport extend the
        // DeviceContext6 vtable in that order.
        let base = std::mem::size_of::<winapi::um::d2d1_3::ID2D1DeviceContext6Vtbl>()
            / std::mem::size_of::<usize>();
        type GetPaintFeatureLevel = unsafe extern "system" fn(*mut winapi::ctypes::c_void) -> u32;
        let get_paint_feature_level: GetPaintFeatureLevel = vtable(context7.cast(), base);
        let _level = get_paint_feature_level(context7);
        type DrawPaintGlyphRun = unsafe extern "system" fn(
            *mut winapi::ctypes::c_void,
            D2D1_POINT_2F,
            *const winapi::um::dwrite::DWRITE_GLYPH_RUN,
            *mut winapi::ctypes::c_void,
            u32,
            u32,
        );
        type DrawGlyphRunWithColorSupport = unsafe extern "system" fn(
            *mut winapi::ctypes::c_void,
            D2D1_POINT_2F,
            *const winapi::um::dwrite::DWRITE_GLYPH_RUN,
            *const winapi::um::dwrite::DWRITE_GLYPH_RUN_DESCRIPTION,
            *mut winapi::ctypes::c_void,
            *mut winapi::ctypes::c_void,
            u32,
            u32,
            u32,
        );
        let draw_paint: DrawPaintGlyphRun = vtable(context7.cast(), base + 1);
        let draw_color: DrawGlyphRunWithColorSupport = vtable(context7.cast(), base + 2);
        // Both draw methods accept null brushes and an empty glyph run; they are
        // rendering-time no-ops outside BeginDraw/EndDraw but the entries are live.
        let mut glyph_run: winapi::um::dwrite::DWRITE_GLYPH_RUN = std::mem::zeroed();
        draw_paint(context7, point(0.0, 0.0), &glyph_run, ptr::null_mut(), 0, 0);
        draw_color(
            context7,
            point(0.0, 0.0),
            &glyph_run,
            ptr::null(),
            ptr::null_mut(),
            ptr::null_mut(),
            0,
            0,
            0,
        );
        (*(context7 as *mut winapi::um::unknwnbase::IUnknown)).Release();
        (*(device7 as *mut winapi::um::unknwnbase::IUnknown)).Release();
        (*(factory8 as *mut winapi::um::unknwnbase::IUnknown)).Release();
        glyph_run.glyphCount = 0;
    }
}

#[test]
fn d2d_device_version_chain_creates_contexts() {
    let Some(dev) = device() else {
        skip("device creation failed");
        return;
    };
    unsafe {
        macro_rules! versioned {
            ($ty:ty, $out:ty) => {{
                let Some(versioned) = dev.device.query::<$ty>() else {
                    skip(concat!(stringify!($ty), " is unavailable"));
                    return;
                };
                let mut out: *mut $out = ptr::null_mut();
                let hr = (*versioned.0).CreateDeviceContext(0, &mut out);
                assert_eq!(hr, S_OK);
                assert!(!out.is_null());
                (*(out as *mut winapi::um::unknwnbase::IUnknown)).Release();
            }};
        }
        // ID2D1Device::CreateDeviceContext is already exercised by the shared setup.
        versioned!(ID2D1Device1, ID2D1DeviceContext1);
        versioned!(ID2D1Device2, ID2D1DeviceContext2);
        versioned!(ID2D1Device3, ID2D1DeviceContext3);
        versioned!(ID2D1Device4, ID2D1DeviceContext4);
        versioned!(ID2D1Device5, ID2D1DeviceContext5);
        versioned!(ID2D1Device6, winapi::um::d2d1_3::ID2D1DeviceContext6);
    }
}

#[test]
fn d2d_gdi_metafile_bounds_stream_sink_and_dpi() {
    let Some(dev) = device() else {
        skip("device creation failed");
        return;
    };
    unsafe {
        let Some((metafile, _stream)) = gdi_metafile(dev.factory.0) else {
            skip("gdi metafile creation failed");
            return;
        };
        let mut bounds = D2D1_RECT_F {
            left: 0.0,
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
        };
        assert_eq!((*metafile.0).GetBounds(&mut bounds), S_OK);

        // Stream into the custom sink: the operating system decodes the metafile
        // records and invokes ProcessRecord (base or flags variant) for each.
        let sink = metafile_sink();
        assert!(!sink.is_null());
        let hr = (*metafile.0).Stream(sink as *const ID2D1GdiMetafileSink);
        assert_eq!(hr, S_OK);
        let total = (*sink).records.get() + (*sink).flagged.get();
        assert!(total > 0, "the metafile contains at least one record");

        // ID2D1GdiMetafile1: query manually (winapi 0.3.9 stops at the base interface).
        let mut metafile1: *mut winapi::ctypes::c_void = ptr::null_mut();
        let iid = IID_ID2D1_GDI_METAFILE1;
        let hr = (*(metafile.0 as *mut winapi::um::unknwnbase::IUnknown)).QueryInterface(
            &iid as *const _ as *const GUID,
            &mut metafile1 as *mut _ as *mut _,
        );
        if hr == S_OK && !metafile1.is_null() {
            // vtable: IUnknown(3) + ID2D1Resource::GetFactory(1) + Stream + GetBounds,
            // then GetDpi and GetSourceBounds.
            type GetDpi = unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32, *mut f32);
            type GetSourceBounds = unsafe extern "system" fn(*mut core::ffi::c_void, *mut D2D1_RECT_F);
            let base = std::mem::size_of::<ID2D1GdiMetafileVtbl>() / std::mem::size_of::<usize>();
            let get_dpi: GetDpi = vtable(metafile1.cast(), base);
            let get_source_bounds: GetSourceBounds = vtable(metafile1.cast(), base + 1);
            let (mut dpi_x, mut dpi_y) = (0.0f32, 0.0f32);
            get_dpi(metafile1.cast(), &mut dpi_x, &mut dpi_y);
            let mut source_bounds = D2D1_RECT_F {
                left: 0.0,
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
            };
            get_source_bounds(metafile1.cast(), &mut source_bounds);
            (*(metafile1 as *mut winapi::um::unknwnbase::IUnknown)).Release();
        } else {
            skip("ID2D1GdiMetafile1 is unavailable");
        }
    }
}

#[test]
fn d2d_path_geometry1_compute_point_and_segment_at_length() {
    let Some(factory) = factory1() else {
        skip("ID2D1Factory1 is unavailable");
        return;
    };
    unsafe {
        let mut path = Com::<ID2D1PathGeometry1>::null();
        assert_eq!((*factory.0).CreatePathGeometry(path.as_mut_ptr()), S_OK);
        let mut sink = Com::<ID2D1GeometrySink>::null();
        assert_eq!((*path.0).Open(sink.as_mut_ptr() as *mut *mut _), S_OK);
        (*sink.0).BeginFigure(point(0.0, 0.0), D2D1_FIGURE_BEGIN_FILLED);
        (*sink.0).AddLines([point(10.0, 0.0), point(10.0, 10.0)].as_ptr(), 2);
        (*sink.0).EndFigure(D2D1_FIGURE_END_OPEN);
        assert_eq!((*sink.0).Close(), S_OK);

        let mut x = 0.0f32;
        let mut y = 0.0f32;
        let mut seg = 0u32;
        let mut t = 0.0f32;
        // Signature per d2d1_1.h: ComputePointAndSegmentAtLength(length, segmentIndex, worldTransform, flatteningTolerance, point, tangent)
        // winapi models it; call through the typed interface.
        let mut description: winapi::um::d2d1_1::D2D1_POINT_DESCRIPTION = std::mem::zeroed();
        let matrix = identity();
        assert_eq!(
            (*path.0).ComputePointAndSegmentAtLength(5.0, 0, &matrix, 0.25, &mut description),
            S_OK
        );
        assert_eq!(description.point.y, 0.0);
        let _ = (x, y, seg, t);
    }
}

#[test]
fn d2d_drawing_state_block_description_and_text_state() {
    let Some(factory) = factory1() else {
        skip("ID2D1Factory1 is unavailable");
        return;
    };
    unsafe {
        let mut block1 = Com::<winapi::um::d2d1_1::ID2D1DrawingStateBlock1>::null();
        assert_eq!(
            (*factory.0).CreateDrawingStateBlock(ptr::null(), ptr::null(), block1.as_mut_ptr()),
            S_OK
        );
        let block = Com(block1.0 as *mut ID2D1DrawingStateBlock);
        std::mem::forget(block1);
        let desc = D2D1_DRAWING_STATE_DESCRIPTION {
            antialiasMode: D2D1_ANTIALIAS_MODE_ALIASED,
            textAntialiasMode: D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE,
            tag1: 11,
            tag2: 22,
            transform: identity(),
        };
        (*block.0).SetDescription(&desc);
        let mut actual: D2D1_DRAWING_STATE_DESCRIPTION = std::mem::zeroed();
        (*block.0).GetDescription(&mut actual);
        assert_eq!((actual.tag1, actual.tag2), (11, 22));
        assert_eq!(actual.antialiasMode, D2D1_ANTIALIAS_MODE_ALIASED);
        let mut params = ptr::null_mut();
        (*block.0).GetTextRenderingParams(&mut params);
        if !params.is_null() {
            (*(params as *mut winapi::um::unknwnbase::IUnknown)).Release();
        }
    }
}
