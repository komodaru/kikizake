#![cfg(windows)]
#![allow(dead_code)]

use std::ptr;
use std::sync::Once;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Graphics::GdiPlus as gp;

pub const PIXEL_FORMAT_32BPP_ARGB: i32 = 0x0026_200a;
pub const PIXEL_FORMAT_24BPP_RGB: i32 = 0x0002_1808;
pub const PIXEL_FORMAT_8BPP_INDEXED: i32 = 0x0003_0803;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

static START: Once = Once::new();
static TOKEN: AtomicUsize = AtomicUsize::new(0);

pub fn startup() -> bool {
    START.call_once(|| unsafe {
        let input = gp::GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        let mut token = 0usize;
        if gp::GdiplusStartup(&mut token, &input, ptr::null_mut()) == gp::Ok {
            TOKEN.store(token, Ordering::SeqCst);
        }
    });
    TOKEN.load(Ordering::SeqCst) != 0
}

pub fn token() -> usize {
    TOKEN.load(Ordering::SeqCst)
}

pub fn ok(status: gp::Status, what: &str) {
    assert_eq!(status, gp::Ok, "{what}");
}

pub unsafe fn bitmap(width: i32, height: i32) -> *mut gp::GpBitmap {
    let mut bitmap = ptr::null_mut();
    ok(
        gp::GdipCreateBitmapFromScan0(
            width,
            height,
            0,
            PIXEL_FORMAT_32BPP_ARGB,
            ptr::null(),
            &mut bitmap,
        ),
        "GdipCreateBitmapFromScan0",
    );
    assert!(!bitmap.is_null());
    bitmap
}

pub unsafe fn graphics(bitmap: *mut gp::GpBitmap) -> *mut gp::GpGraphics {
    let mut graphics = ptr::null_mut();
    ok(
        gp::GdipGetImageGraphicsContext(bitmap.cast(), &mut graphics),
        "GdipGetImageGraphicsContext",
    );
    assert!(!graphics.is_null());
    graphics
}

pub unsafe fn solid(color: u32) -> *mut gp::GpSolidFill {
    let mut brush = ptr::null_mut();
    ok(
        gp::GdipCreateSolidFill(color, &mut brush),
        "GdipCreateSolidFill",
    );
    assert!(!brush.is_null());
    brush
}

pub unsafe fn pen(color: u32, width: f32) -> *mut gp::GpPen {
    let mut pen = ptr::null_mut();
    ok(
        gp::GdipCreatePen1(color, width, gp::UnitWorld, &mut pen),
        "GdipCreatePen1",
    );
    assert!(!pen.is_null());
    pen
}

pub unsafe fn path() -> *mut gp::GpPath {
    let mut path = ptr::null_mut();
    ok(
        gp::GdipCreatePath(gp::FillModeAlternate, &mut path),
        "GdipCreatePath",
    );
    assert!(!path.is_null());
    path
}

pub unsafe fn matrix() -> *mut gp::Matrix {
    let mut matrix = ptr::null_mut();
    ok(gp::GdipCreateMatrix(&mut matrix), "GdipCreateMatrix");
    assert!(!matrix.is_null());
    matrix
}

pub unsafe fn font_family(name: &str) -> *mut gp::GpFontFamily {
    let name = wide(name);
    let mut family = ptr::null_mut();
    ok(
        gp::GdipCreateFontFamilyFromName(name.as_ptr(), ptr::null_mut(), &mut family),
        "GdipCreateFontFamilyFromName",
    );
    assert!(!family.is_null());
    family
}

pub unsafe fn font(family: *const gp::GpFontFamily, size: f32) -> *mut gp::GpFont {
    let mut font = ptr::null_mut();
    ok(
        gp::GdipCreateFont(family, size, 0, gp::UnitPixel, &mut font),
        "GdipCreateFont",
    );
    assert!(!font.is_null());
    font
}

pub unsafe fn string_format() -> *mut gp::GpStringFormat {
    let mut format = ptr::null_mut();
    ok(
        gp::GdipCreateStringFormat(0, 0, &mut format),
        "GdipCreateStringFormat",
    );
    assert!(!format.is_null());
    format
}

pub struct Bitmap(pub *mut gp::GpBitmap);
impl Drop for Bitmap {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { gp::GdipDisposeImage(self.0.cast()) };
        }
    }
}

pub struct Graphics(pub *mut gp::GpGraphics);
impl Drop for Graphics {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { gp::GdipDeleteGraphics(self.0) };
        }
    }
}

pub struct Brush(pub *mut gp::GpBrush);
impl Drop for Brush {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { gp::GdipDeleteBrush(self.0) };
        }
    }
}

pub struct Pen(pub *mut gp::GpPen);
impl Drop for Pen {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { gp::GdipDeletePen(self.0) };
        }
    }
}

pub struct Path(pub *mut gp::GpPath);
impl Drop for Path {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { gp::GdipDeletePath(self.0) };
        }
    }
}

pub struct Matrix(pub *mut gp::Matrix);
impl Drop for Matrix {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { gp::GdipDeleteMatrix(self.0) };
        }
    }
}

pub struct FontFamily(pub *mut gp::GpFontFamily);
impl Drop for FontFamily {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { gp::GdipDeleteFontFamily(self.0) };
        }
    }
}

pub struct Font(pub *mut gp::GpFont);
impl Drop for Font {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { gp::GdipDeleteFont(self.0) };
        }
    }
}

pub struct StringFormat(pub *mut gp::GpStringFormat);
impl Drop for StringFormat {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { gp::GdipDeleteStringFormat(self.0) };
        }
    }
}

pub struct Fixture {
    pub graphics: Graphics,
    pub bitmap: Bitmap,
    pub brush: Brush,
    pub pen: Pen,
    pub path: Path,
    pub matrix: Matrix,
    pub font: Font,
    pub family: FontFamily,
    pub format: StringFormat,
}

pub fn fixture() -> Fixture {
    assert!(startup(), "GdiplusStartup failed");
    unsafe {
        let bitmap = bitmap(40, 32);
        let graphics = graphics(bitmap);
        let brush = solid(0xffff0000);
        let pen = pen(0xff0000ff, 1.5);
        let path = path();
        let matrix = matrix();
        let family = font_family("Segoe UI");
        let font = font(family, 12.0);
        let format = string_format();
        Fixture {
            graphics: Graphics(graphics),
            bitmap: Bitmap(bitmap),
            brush: Brush(brush.cast()),
            pen: Pen(pen),
            path: Path(path),
            matrix: Matrix(matrix),
            font: Font(font),
            family: FontFamily(family),
            format: StringFormat(format),
        }
    }
}

pub const POINTS_F: [gp::PointF; 6] = [
    gp::PointF { X: 1.0, Y: 1.0 },
    gp::PointF { X: 8.0, Y: 2.0 },
    gp::PointF { X: 14.0, Y: 10.0 },
    gp::PointF { X: 22.0, Y: 7.0 },
    gp::PointF { X: 28.0, Y: 16.0 },
    gp::PointF { X: 34.0, Y: 5.0 },
];

pub const POINTS_I: [gp::Point; 6] = [
    gp::Point { X: 1, Y: 1 },
    gp::Point { X: 8, Y: 2 },
    gp::Point { X: 14, Y: 10 },
    gp::Point { X: 22, Y: 7 },
    gp::Point { X: 28, Y: 16 },
    gp::Point { X: 34, Y: 5 },
];

pub const RECTS_F: [gp::RectF; 2] = [
    gp::RectF {
        X: 1.0,
        Y: 2.0,
        Width: 8.0,
        Height: 5.0,
    },
    gp::RectF {
        X: 11.0,
        Y: 7.0,
        Width: 9.0,
        Height: 6.0,
    },
];

pub const RECTS_I: [gp::Rect; 2] = [
    gp::Rect {
        X: 1,
        Y: 2,
        Width: 8,
        Height: 5,
    },
    gp::Rect {
        X: 11,
        Y: 7,
        Width: 9,
        Height: 6,
    },
];

pub const PNG48: [u8; 81] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x01, 0x10, 0x02, 0x00, 0x00, 0x00, 0x2b, 0xd0, 0x34,
    0x9e, 0x00, 0x00, 0x00, 0x18, 0x49, 0x44, 0x41, 0x54, 0x78, 0x01, 0x01, 0x0d, 0x00, 0xf2, 0xff,
    0x00, 0xff, 0xff, 0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0x80, 0x81, 0xff, 0xff, 0x22, 0x3f, 0x05,
    0x7f, 0xb4, 0xfd, 0x06, 0x47, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60,
    0x82,
];
