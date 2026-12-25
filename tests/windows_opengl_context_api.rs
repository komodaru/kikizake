#![cfg(windows)]

mod native {
    pub mod opengl;
}

use std::ptr;
use windows_sys::Win32::Graphics::Gdi as gdi;
use windows_sys::Win32::Graphics::OpenGL as gl;

use native::opengl::{GlDibContext, ansi, pixel_descriptor};

#[test]
fn opengl_pixel_formats_wgl_contexts_layers_and_font_display_lists_execute() {
    unsafe {
        let Some(context) = GlDibContext::new(32, 32) else {
            panic!("OpenGL DIB context failed")
        };
        let dc = context.dc;
        let wanted = pixel_descriptor();
        let chosen = gl::ChoosePixelFormat(dc, &raw const wanted);
        assert_ne!(chosen, 0, "ChoosePixelFormat");
        let mut described = gl::PIXELFORMATDESCRIPTOR::default();
        assert_ne!(
            gl::DescribePixelFormat(
                dc,
                chosen,
                std::mem::size_of::<gl::PIXELFORMATDESCRIPTOR>() as u32,
                &raw mut described,
            ),
            0,
            "DescribePixelFormat"
        );
        assert_ne!(gl::GetPixelFormat(dc), 0, "GetPixelFormat");
        let set_again = gl::SetPixelFormat(dc, gl::GetPixelFormat(dc), &raw const described);
        println!("SetPixelFormat already-configured dc={set_again}");

        let emf_dc = gdi::CreateEnhMetaFileW(dc, ptr::null(), ptr::null(), ptr::null());
        assert!(!emf_dc.is_null(), "CreateEnhMetaFileW reference dc");
        let recorded_format =
            gl::SetPixelFormat(emf_dc, gl::GetPixelFormat(dc), &raw const described);
        println!("SetPixelFormat metafile record={recorded_format}");
        let emf = gdi::CloseEnhMetaFile(emf_dc);
        assert!(!emf.is_null(), "CloseEnhMetaFile");
        let mut emf_format = gl::PIXELFORMATDESCRIPTOR::default();
        let enh_result = gl::GetEnhMetaFilePixelFormat(
            emf,
            std::mem::size_of::<gl::PIXELFORMATDESCRIPTOR>() as u32,
            &raw mut emf_format,
        );
        println!("GetEnhMetaFilePixelFormat={enh_result}");
        assert_ne!(gdi::DeleteEnhMetaFile(emf), 0);

        assert_eq!(gl::wglGetCurrentContext(), context.context);
        assert_eq!(gl::wglGetCurrentDC(), dc);
        let layer_context = gl::wglCreateLayerContext(dc, 0);
        println!("wglCreateLayerContext={layer_context:?}");
        if !layer_context.is_null() {
            gl::wglDeleteContext(layer_context);
        }
        let mut layer_plane = gl::LAYERPLANEDESCRIPTOR::default();
        layer_plane.nSize = std::mem::size_of::<gl::LAYERPLANEDESCRIPTOR>() as u16;
        layer_plane.nVersion = 1;
        let describe_layer = gl::wglDescribeLayerPlane(
            dc,
            gl::GetPixelFormat(dc),
            0,
            std::mem::size_of::<gl::LAYERPLANEDESCRIPTOR>() as u32,
            &raw mut layer_plane,
        );
        println!("wglDescribeLayerPlane={describe_layer}");
        let palette_entries = [0x00ff0000u32, 0x0000ff00, 0x000000ff, 0x00ffffff];
        let set_entries = gl::wglSetLayerPaletteEntries(dc, 0, 0, 4, palette_entries.as_ptr());
        let mut read_entries = [0u32; 4];
        let get_entries = gl::wglGetLayerPaletteEntries(dc, 0, 0, 4, read_entries.as_mut_ptr());
        let realize_palette = gl::wglRealizeLayerPalette(dc, 0, 1);
        println!("wgl layer palette set/get/realize={set_entries}/{get_entries}/{realize_palette}");
        let swap_layer = gl::wglSwapLayerBuffers(dc, 1);
        println!("wglSwapLayerBuffers={swap_layer}");

        let second = gl::wglCreateContext(dc);
        assert!(!second.is_null(), "second wglCreateContext");
        let shared = gl::wglShareLists(context.context, second);
        println!("wglShareLists={shared}");
        let copied = gl::wglCopyContext(context.context, second, gl::GL_ALL_ATTRIB_BITS);
        println!("wglCopyContext={copied}");
        assert_ne!(gl::wglDeleteContext(second), 0, "wglDeleteContext second");
        let proc_address = gl::wglGetProcAddress(ansi("glGetError").as_ptr());
        println!("wglGetProcAddress glGetError={proc_address:?}");

        let face_a = ansi("Arial");
        let font_a = gdi::CreateFontA(16, 0, 0, 0, 400, 0, 0, 0, 0, 4, 2, 1, 0, face_a.as_ptr());
        assert!(!font_a.is_null(), "CreateFontA for font bitmaps");
        let old_font = gdi::SelectObject(dc, font_a.cast());
        let bitmap_a = gl::wglUseFontBitmapsA(dc, 32, 4, 1000);
        let bitmap_w = gl::wglUseFontBitmapsW(dc, 32, 4, 1100);
        println!("wglUseFontBitmapsA={bitmap_a} W={bitmap_w}");
        let mut glyphs_a = [gl::GLYPHMETRICSFLOAT::default(); 4];
        let outlines_a =
            gl::wglUseFontOutlinesA(dc, 32, 4, 1200, 0.0, 0.1, 1, glyphs_a.as_mut_ptr());
        let mut glyphs_w = [gl::GLYPHMETRICSFLOAT::default(); 4];
        let outlines_w =
            gl::wglUseFontOutlinesW(dc, 32, 4, 1300, 0.0, 0.1, 1, glyphs_w.as_mut_ptr());
        println!("wglUseFontOutlinesA={outlines_a} W={outlines_w}");
        gdi::SelectObject(dc, old_font);
        gdi::DeleteObject(font_a.cast());

        let swapped = gl::SwapBuffers(dc);
        println!("SwapBuffers={swapped}");
        assert_ne!(
            gl::wglMakeCurrent(dc, context.context),
            0,
            "wglMakeCurrent restore"
        );
    }
}
