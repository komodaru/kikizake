
#![cfg(windows)]
#![allow(dead_code)]

use std::ptr;
use windows_sys::Win32::Graphics::Gdi as gdi;
use windows_sys::Win32::Graphics::OpenGL as gl;

pub fn ansi(text: &str) -> Vec<u8> {
    text.bytes().chain(Some(0)).collect()
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

pub fn pixel_descriptor() -> gl::PIXELFORMATDESCRIPTOR {
    gl::PIXELFORMATDESCRIPTOR {
        nSize: std::mem::size_of::<gl::PIXELFORMATDESCRIPTOR>() as u16,
        nVersion: 1,
        dwFlags: gl::PFD_DRAW_TO_BITMAP | gl::PFD_SUPPORT_OPENGL,
        iPixelType: gl::PFD_TYPE_RGBA,
        cColorBits: 32,
        cAlphaBits: 8,
        cAccumBits: 16,
        cDepthBits: 24,
        cStencilBits: 8,
        iLayerType: gl::PFD_MAIN_PLANE as u8,
        ..Default::default()
    }
}

pub struct GlDibContext {
    pub dc: gdi::HDC,
    pub context: gl::HGLRC,
    pub width: i32,
    pub height: i32,
    bitmap: gdi::HBITMAP,
    old_bitmap: gdi::HGDIOBJ,
}

impl GlDibContext {
    pub fn new(width: i32, height: i32) -> Option<Self> {
        unsafe {
            let dc = gdi::CreateCompatibleDC(ptr::null_mut());
            if dc.is_null() {
                return None;
            }
            let mut info = gdi::BITMAPINFO::default();
            info.bmiHeader.biSize = std::mem::size_of::<gdi::BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width;
            info.bmiHeader.biHeight = height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = gdi::BI_RGB;
            info.bmiHeader.biSizeImage = (width * height * 4) as u32;
            let mut bits = ptr::null_mut();
            let bitmap = gdi::CreateDIBSection(
                dc,
                &raw const info,
                gdi::DIB_RGB_COLORS,
                &raw mut bits,
                ptr::null_mut(),
                0,
            );
            if bitmap.is_null() || bits.is_null() {
                gdi::DeleteDC(dc);
                return None;
            }
            let old_bitmap = gdi::SelectObject(dc, bitmap.cast());
            if old_bitmap.is_null() {
                gdi::DeleteObject(bitmap.cast());
                gdi::DeleteDC(dc);
                return None;
            }

            let wanted = pixel_descriptor();
            let format = gl::ChoosePixelFormat(dc, &raw const wanted);
            if format == 0 {
                gdi::SelectObject(dc, old_bitmap);
                gdi::DeleteObject(bitmap.cast());
                gdi::DeleteDC(dc);
                return None;
            }
            let mut actual = gl::PIXELFORMATDESCRIPTOR::default();
            gl::DescribePixelFormat(
                dc,
                format,
                std::mem::size_of::<gl::PIXELFORMATDESCRIPTOR>() as u32,
                &raw mut actual,
            );
            if gl::SetPixelFormat(dc, format, &raw const actual) == 0 {
                gdi::SelectObject(dc, old_bitmap);
                gdi::DeleteObject(bitmap.cast());
                gdi::DeleteDC(dc);
                return None;
            }
            let context = gl::wglCreateContext(dc);
            if context.is_null() || gl::wglMakeCurrent(dc, context) == 0 {
                if !context.is_null() {
                    gl::wglDeleteContext(context);
                }
                gdi::SelectObject(dc, old_bitmap);
                gdi::DeleteObject(bitmap.cast());
                gdi::DeleteDC(dc);
                return None;
            }
            Some(Self {
                dc,
                context,
                width,
                height,
                bitmap,
                old_bitmap,
            })
        }
    }

    pub fn make_current(&self) {
        unsafe {
            assert_ne!(gl::wglMakeCurrent(self.dc, self.context), 0);
        }
    }
}

impl Drop for GlDibContext {
    fn drop(&mut self) {
        unsafe {
            if gl::wglGetCurrentContext() == self.context {
                gl::wglMakeCurrent(ptr::null_mut(), ptr::null_mut());
            }
            gl::wglDeleteContext(self.context);
            gdi::SelectObject(self.dc, self.old_bitmap);
            gdi::DeleteObject(self.bitmap.cast());
            gdi::DeleteDC(self.dc);
        }
    }
}
