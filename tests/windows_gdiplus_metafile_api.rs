#![cfg(windows)]

mod native {
    pub mod gdiplus;
    pub mod printticket;
}

use std::ffi::c_void;
use std::ptr;

use native::gdiplus::{POINTS_F, POINTS_I, RECTS_F, RECTS_I, fixture, ok, wide};
use native::printticket::{memory_stream, rewind, stream_size};
use windows_sys::Win32::Graphics::Gdi as gdi;
use windows_sys::Win32::Graphics::GdiPlus as gp;

fn invoked(status: gp::Status, what: &str) {
    assert!(
        (0..=21).contains(&status),
        "{what} impossible status {status}"
    );
}

struct EnumContext {
    calls: u32,
    metafile: *mut gp::GpMetafile,
    play_status: gp::Status,
}

unsafe extern "system" fn enumerate_metafile_proc(
    record_type: gp::EmfPlusRecordType,
    flags: u32,
    data_size: u32,
    data: *const u8,
    callback_data: *mut c_void,
) -> i32 {
    let context = unsafe { &mut *callback_data.cast::<EnumContext>() };
    context.calls += 1;
    if context.calls == 1 && !context.metafile.is_null() {
        context.play_status = unsafe {
            gp::GdipPlayMetafileRecord(context.metafile, record_type, flags, data_size, data)
        };
    }
    1
}

fn enumerate_callback() -> isize {
    let callback = enumerate_metafile_proc
        as unsafe extern "system" fn(
            gp::EmfPlusRecordType,
            u32,
            u32,
            *const u8,
            *mut c_void,
        ) -> i32;
    callback as usize as isize
}

unsafe fn draw_into_metafile(metafile: *mut gp::GpMetafile, pen: *mut gp::GpPen) {
    let mut graphics = ptr::null_mut();
    ok(
        gp::GdipGetImageGraphicsContext(metafile.cast(), &mut graphics),
        "GdipGetImageGraphicsContext metafile",
    );
    ok(
        gp::GdipDrawLineI(graphics, pen, 1, 1, 20, 12),
        "draw into metafile",
    );
    ok(
        gp::GdipDrawRectangleI(graphics, pen, 2, 2, 15, 9),
        "draw rectangle into metafile",
    );
    gp::GdipDeleteGraphics(graphics);
}

unsafe fn open_emf_only_recording(
    dc: gdi::HDC,
    pen: *mut gp::GpPen,
    description: windows_sys::core::PCWSTR,
) -> (*mut gp::GpMetafile, *mut gp::GpGraphics) {
    let mut metafile = ptr::null_mut();
    ok(
        gp::GdipRecordMetafile(
            dc,
            gp::EmfTypeEmfOnly,
            &RECTS_F[0],
            gp::MetafileFrameUnitPixel,
            description,
            &mut metafile,
        ),
        "record EMF-only conversion input",
    );
    let mut graphics = ptr::null_mut();
    ok(
        gp::GdipGetImageGraphicsContext(metafile.cast(), &mut graphics),
        "open EMF-only conversion graphics",
    );
    ok(
        gp::GdipDrawLineI(graphics, pen, 1, 1, 20, 12),
        "draw into EMF-only conversion input",
    );
    (metafile, graphics)
}

fn placeable_header() -> gp::WmfPlaceableFileHeader {
    let mut header = gp::WmfPlaceableFileHeader {
        Key: 0x9ac6cdd7,
        Hmf: 0,
        BoundingBox: gp::PWMFRect16 {
            Left: 0,
            Top: 0,
            Right: 24,
            Bottom: 16,
        },
        Inch: 96,
        Reserved: 0,
        Checksum: 0,
    };
    let words = [
        (header.Key & 0xffff) as u16,
        (header.Key >> 16) as u16,
        header.Hmf as u16,
        header.BoundingBox.Left as u16,
        header.BoundingBox.Top as u16,
        header.BoundingBox.Right as u16,
        header.BoundingBox.Bottom as u16,
        header.Inch as u16,
        (header.Reserved & 0xffff) as u16,
        (header.Reserved >> 16) as u16,
    ];
    header.Checksum = words.into_iter().fold(0u16, |a, b| a ^ b) as i16;
    header
}

unsafe fn reference_dc() -> gdi::HDC {
    let dc = gdi::CreateCompatibleDC(ptr::null_mut());
    assert!(!dc.is_null());
    dc
}

fn temp_path(extension: &str, name: &str) -> String {
    std::env::temp_dir()
        .join(format!(
            "kikizake-gdiplus-{name}-{}.{extension}",
            std::process::id()
        ))
        .to_string_lossy()
        .into_owned()
}

#[test]
fn gdiplus_metafile_recording_surface_executes() {
    let f = fixture();
    unsafe {
        let description = wide("kikizake metafile");
        let dc = reference_dc();
        let mut metafile = ptr::null_mut();
        ok(
            gp::GdipRecordMetafile(
                dc,
                gp::EmfTypeEmfPlusDual,
                &RECTS_F[0],
                gp::MetafileFrameUnitPixel,
                description.as_ptr(),
                &mut metafile,
            ),
            "GdipRecordMetafile",
        );
        let raster_status = gp::GdipSetMetafileDownLevelRasterizationLimit(metafile, 96);
        assert!(
            raster_status == gp::Ok || raster_status == gp::WrongState,
            "GdipSetMetafileDownLevelRasterizationLimit status {raster_status}"
        );
        draw_into_metafile(metafile, f.pen.0);
        let mut metafile_i = ptr::null_mut();
        ok(
            gp::GdipRecordMetafileI(
                dc,
                gp::EmfTypeEmfPlusDual,
                &RECTS_I[0],
                gp::MetafileFrameUnitPixel,
                description.as_ptr(),
                &mut metafile_i,
            ),
            "GdipRecordMetafileI",
        );
        draw_into_metafile(metafile_i, f.pen.0);

        let file_path = temp_path("emf", "record-file");
        let file_wide = wide(&file_path);
        let mut file_metafile = ptr::null_mut();
        ok(
            gp::GdipRecordMetafileFileName(
                file_wide.as_ptr(),
                dc,
                gp::EmfTypeEmfPlusDual,
                &RECTS_F[0],
                gp::MetafileFrameUnitPixel,
                description.as_ptr(),
                &mut file_metafile,
            ),
            "GdipRecordMetafileFileName",
        );
        draw_into_metafile(file_metafile, f.pen.0);
        gp::GdipDisposeImage(file_metafile.cast());
        assert!(std::path::Path::new(&file_path).is_file());

        let file_i_path = temp_path("emf", "record-file-i");
        let file_i_wide = wide(&file_i_path);
        file_metafile = ptr::null_mut();
        ok(
            gp::GdipRecordMetafileFileNameI(
                file_i_wide.as_ptr(),
                dc,
                gp::EmfTypeEmfPlusDual,
                &RECTS_I[0],
                gp::MetafileFrameUnitPixel,
                description.as_ptr(),
                &mut file_metafile,
            ),
            "GdipRecordMetafileFileNameI",
        );
        draw_into_metafile(file_metafile, f.pen.0);
        gp::GdipDisposeImage(file_metafile.cast());
        assert!(std::path::Path::new(&file_i_path).is_file());

        let stream = memory_stream().expect("metafile output stream");
        let mut stream_metafile = ptr::null_mut();
        ok(
            gp::GdipRecordMetafileStream(
                stream.0.cast(),
                dc,
                gp::EmfTypeEmfPlusDual,
                &RECTS_F[0],
                gp::MetafileFrameUnitPixel,
                description.as_ptr(),
                &mut stream_metafile,
            ),
            "GdipRecordMetafileStream",
        );
        draw_into_metafile(stream_metafile, f.pen.0);
        gp::GdipDisposeImage(stream_metafile.cast());
        assert!(stream_size(stream.0) > 0);

        let stream_i = memory_stream().expect("metafile output stream I");
        stream_metafile = ptr::null_mut();
        ok(
            gp::GdipRecordMetafileStreamI(
                stream_i.0.cast(),
                dc,
                gp::EmfTypeEmfPlusDual,
                &RECTS_I[0],
                gp::MetafileFrameUnitPixel,
                description.as_ptr(),
                &mut stream_metafile,
            ),
            "GdipRecordMetafileStreamI",
        );
        draw_into_metafile(stream_metafile, f.pen.0);
        gp::GdipDisposeImage(stream_metafile.cast());
        assert!(stream_size(stream_i.0) > 0);

        let mut dpi = 0;
        let get_raster_status = gp::GdipGetMetafileDownLevelRasterizationLimit(metafile, &mut dpi);
        assert!(
            get_raster_status == gp::Ok || get_raster_status == gp::WrongState,
            "GdipGetMetafileDownLevelRasterizationLimit status {get_raster_status}"
        );

        let mut header = gp::MetafileHeader::default();
        ok(
            gp::GdipGetMetafileHeaderFromMetafile(metafile, &mut header),
            "GdipGetMetafileHeaderFromMetafile",
        );
        assert_ne!(header.Size, 0);
        let mut file_header = gp::MetafileHeader::default();
        ok(
            gp::GdipGetMetafileHeaderFromFile(file_wide.as_ptr(), &mut file_header),
            "GdipGetMetafileHeaderFromFile",
        );
        assert_ne!(file_header.Size, 0);

        let mut file_loaded = ptr::null_mut();
        ok(
            gp::GdipCreateMetafileFromFile(file_wide.as_ptr(), &mut file_loaded),
            "GdipCreateMetafileFromFile",
        );
        gp::GdipDisposeImage(file_loaded.cast());

        assert_eq!(rewind(stream.0), 0, "rewind metafile stream");
        let mut stream_header = gp::MetafileHeader::default();
        ok(
            gp::GdipGetMetafileHeaderFromStream(stream.0.cast(), &mut stream_header),
            "GdipGetMetafileHeaderFromStream",
        );
        assert_eq!(rewind(stream.0), 0, "rewind before create metafile");
        let mut stream_loaded = ptr::null_mut();
        ok(
            gp::GdipCreateMetafileFromStream(stream.0.cast(), &mut stream_loaded),
            "GdipCreateMetafileFromStream",
        );
        gp::GdipDisposeImage(stream_loaded.cast());

        gp::GdipDisposeImage(metafile.cast());
        gp::GdipDisposeImage(metafile_i.cast());
        gdi::DeleteDC(dc);
        let _ = std::fs::remove_file(file_path);
        let _ = std::fs::remove_file(file_i_path);
    }
}

#[test]
fn gdiplus_metafile_handles_conversion_and_wmf_surface_executes() {
    let f = fixture();
    unsafe {
        let description = wide("kikizake conversion metafile");
        let dc = reference_dc();
        let mut metafile = ptr::null_mut();
        ok(
            gp::GdipRecordMetafile(
                dc,
                gp::EmfTypeEmfPlusDual,
                &RECTS_F[0],
                gp::MetafileFrameUnitPixel,
                description.as_ptr(),
                &mut metafile,
            ),
            "record conversion source",
        );
        draw_into_metafile(metafile, f.pen.0);

        let mut hemf = ptr::null_mut();
        ok(
            gp::GdipGetHemfFromMetafile(metafile, &mut hemf),
            "GdipGetHemfFromMetafile",
        );
        assert!(!hemf.is_null());
        gp::GdipDisposeImage(metafile.cast());
        let mut header = gp::MetafileHeader::default();
        ok(
            gp::GdipGetMetafileHeaderFromEmf(hemf, &mut header),
            "GdipGetMetafileHeaderFromEmf",
        );
        assert_ne!(header.Size, 0);

        let mut from_emf = ptr::null_mut();
        ok(
            gp::GdipCreateMetafileFromEmf(hemf, 0, &mut from_emf),
            "GdipCreateMetafileFromEmf",
        );

        let copy_path = temp_path("emf", "copy");
        let copy_path_wide = wide(&copy_path);
        let copy = gdi::CopyEnhMetaFileW(hemf, copy_path_wide.as_ptr());
        assert!(!copy.is_null());
        gdi::DeleteEnhMetaFile(copy);
        assert!(std::path::Path::new(&copy_path).is_file());

        let mut failure = 0;
        let (conversion_input, conversion_graphics) =
            open_emf_only_recording(dc, f.pen.0, description.as_ptr());
        let mut converted = ptr::null_mut();
        ok(
            gp::GdipConvertToEmfPlus(
                conversion_graphics,
                conversion_input,
                &mut failure,
                gp::EmfTypeEmfPlusOnly,
                description.as_ptr(),
                &mut converted,
            ),
            "GdipConvertToEmfPlus",
        );
        if !converted.is_null() {
            gp::GdipDisposeImage(converted.cast());
        }
        gp::GdipDeleteGraphics(conversion_graphics);
        gp::GdipDisposeImage(conversion_input.cast());

        let convert_path = temp_path("emf", "converted");
        let convert_wide = wide(&convert_path);
        let (conversion_input, conversion_graphics) =
            open_emf_only_recording(dc, f.pen.0, description.as_ptr());
        converted = ptr::null_mut();
        ok(
            gp::GdipConvertToEmfPlusToFile(
                conversion_graphics,
                conversion_input,
                &mut failure,
                convert_wide.as_ptr(),
                gp::EmfTypeEmfPlusOnly,
                description.as_ptr(),
                &mut converted,
            ),
            "GdipConvertToEmfPlusToFile",
        );
        if !converted.is_null() {
            gp::GdipDisposeImage(converted.cast());
        }
        gp::GdipDeleteGraphics(conversion_graphics);
        gp::GdipDisposeImage(conversion_input.cast());

        let convert_stream = memory_stream().expect("conversion output stream");
        let (conversion_input, conversion_graphics) =
            open_emf_only_recording(dc, f.pen.0, description.as_ptr());
        converted = ptr::null_mut();
        ok(
            gp::GdipConvertToEmfPlusToStream(
                conversion_graphics,
                conversion_input,
                &mut failure,
                convert_stream.0.cast(),
                gp::EmfTypeEmfPlusOnly,
                description.as_ptr(),
                &mut converted,
            ),
            "GdipConvertToEmfPlusToStream",
        );
        if !converted.is_null() {
            gp::GdipDisposeImage(converted.cast());
        }
        gp::GdipDeleteGraphics(conversion_graphics);
        gp::GdipDisposeImage(conversion_input.cast());

        let needed = gp::GdipEmfToWmfBits(
            hemf,
            0,
            ptr::null_mut(),
            gdi::MM_ANISOTROPIC as i32,
            gp::EmfToWmfBitsFlagsDefault,
        );
        assert!(needed > 0, "GdipEmfToWmfBits size query");
        let mut wmf_bits = vec![0u8; needed as usize];
        let written = gp::GdipEmfToWmfBits(
            hemf,
            needed,
            wmf_bits.as_mut_ptr(),
            gdi::MM_ANISOTROPIC as i32,
            gp::EmfToWmfBitsFlagsDefault,
        );
        assert!(written > 0, "GdipEmfToWmfBits conversion");
        wmf_bits.truncate(written as usize);
        let wmf = gdi::SetMetaFileBitsEx(written, wmf_bits.as_ptr());
        assert!(!wmf.is_null());
        let mut wmf_header = gp::MetafileHeader::default();
        invoked(
            gp::GdipGetMetafileHeaderFromWmf(wmf, &placeable_header(), &mut wmf_header),
            "GdipGetMetafileHeaderFromWmf",
        );
        let mut from_wmf = ptr::null_mut();
        invoked(
            gp::GdipCreateMetafileFromWmf(wmf, 0, &placeable_header(), &mut from_wmf),
            "GdipCreateMetafileFromWmf",
        );
        if !from_wmf.is_null() {
            gp::GdipDisposeImage(from_wmf.cast());
        }

        let wmf_path = temp_path("wmf", "converted");
        std::fs::write(&wmf_path, &wmf_bits).expect("write WMF fixture");
        let wmf_path_wide = wide(&wmf_path);
        from_wmf = ptr::null_mut();
        invoked(
            gp::GdipCreateMetafileFromWmfFile(
                wmf_path_wide.as_ptr(),
                &placeable_header(),
                &mut from_wmf,
            ),
            "GdipCreateMetafileFromWmfFile",
        );
        if !from_wmf.is_null() {
            gp::GdipDisposeImage(from_wmf.cast());
        }
        gdi::DeleteMetaFile(wmf);

        gp::GdipDisposeImage(from_emf.cast());
        gdi::DeleteEnhMetaFile(hemf);
        gdi::DeleteDC(dc);
        let _ = std::fs::remove_file(copy_path);
        let _ = std::fs::remove_file(convert_path);
        let _ = std::fs::remove_file(wmf_path);
    }
}

#[test]
fn gdiplus_metafile_enumeration_surface_executes() {
    let f = fixture();
    unsafe {
        let dc = reference_dc();
        let mut metafile = ptr::null_mut();
        ok(
            gp::GdipRecordMetafile(
                dc,
                gp::EmfTypeEmfPlusDual,
                &RECTS_F[0],
                gp::MetafileFrameUnitPixel,
                ptr::null(),
                &mut metafile,
            ),
            "record enumeration source",
        );
        draw_into_metafile(metafile, f.pen.0);
        let mut context = EnumContext {
            calls: 0,
            metafile,
            play_status: gp::Ok,
        };
        let callback_data = (&mut context as *mut EnumContext).cast();
        let callback = enumerate_callback();
        let point = gp::PointF { X: 1.0, Y: 1.0 };
        let point_i = gp::Point { X: 1, Y: 1 };

        ok(
            gp::GdipEnumerateMetafileDestPoint(
                f.graphics.0,
                metafile,
                &point,
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileDestPoint",
        );
        ok(
            gp::GdipEnumerateMetafileDestPointI(
                f.graphics.0,
                metafile,
                &point_i,
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileDestPointI",
        );
        ok(
            gp::GdipEnumerateMetafileDestPoints(
                f.graphics.0,
                metafile,
                POINTS_F.as_ptr(),
                3,
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileDestPoints",
        );
        ok(
            gp::GdipEnumerateMetafileDestPointsI(
                f.graphics.0,
                metafile,
                POINTS_I.as_ptr(),
                3,
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileDestPointsI",
        );
        ok(
            gp::GdipEnumerateMetafileDestRect(
                f.graphics.0,
                metafile,
                &RECTS_F[0],
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileDestRect",
        );
        ok(
            gp::GdipEnumerateMetafileDestRectI(
                f.graphics.0,
                metafile,
                &RECTS_I[0],
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileDestRectI",
        );
        ok(
            gp::GdipEnumerateMetafileSrcRectDestPoint(
                f.graphics.0,
                metafile,
                &point,
                &RECTS_F[0],
                gp::UnitPixel,
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileSrcRectDestPoint",
        );
        ok(
            gp::GdipEnumerateMetafileSrcRectDestPointI(
                f.graphics.0,
                metafile,
                &point_i,
                &RECTS_I[0],
                gp::UnitPixel,
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileSrcRectDestPointI",
        );
        ok(
            gp::GdipEnumerateMetafileSrcRectDestPoints(
                f.graphics.0,
                metafile,
                POINTS_F.as_ptr(),
                3,
                &RECTS_F[0],
                gp::UnitPixel,
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileSrcRectDestPoints",
        );
        ok(
            gp::GdipEnumerateMetafileSrcRectDestPointsI(
                f.graphics.0,
                metafile,
                POINTS_I.as_ptr(),
                3,
                &RECTS_I[0],
                gp::UnitPixel,
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileSrcRectDestPointsI",
        );
        ok(
            gp::GdipEnumerateMetafileSrcRectDestRect(
                f.graphics.0,
                metafile,
                &RECTS_F[0],
                &RECTS_F[0],
                gp::UnitPixel,
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileSrcRectDestRect",
        );
        ok(
            gp::GdipEnumerateMetafileSrcRectDestRectI(
                f.graphics.0,
                metafile,
                &RECTS_I[0],
                &RECTS_I[0],
                gp::UnitPixel,
                callback,
                callback_data,
                ptr::null(),
            ),
            "GdipEnumerateMetafileSrcRectDestRectI",
        );

        assert!(
            context.calls > 0,
            "OS did not invoke the metafile enumeration callback"
        );
        assert!(
            (0..=21).contains(&context.play_status),
            "GdipPlayMetafileRecord impossible status"
        );
        gp::GdipDisposeImage(metafile.cast());
        gdi::DeleteDC(dc);
    }
}
