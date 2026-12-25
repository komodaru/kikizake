#![cfg(windows)]

mod native {
    pub mod opengl;
}

use std::ffi::c_void;
use std::ptr;
use windows_sys::Win32::Graphics::OpenGL as gl;

use native::opengl::GlDibContext;

unsafe extern "system" fn glu_error_callback(error: u32) {
    eprintln!("GLU error callback {error}");
}

unsafe extern "system" fn tess_begin_callback(kind: u32) {
    let _ = kind;
}

unsafe extern "system" fn tess_vertex_callback(data: *mut c_void) {
    let _ = data;
}

unsafe extern "system" fn tess_end_callback() {}

#[test]
fn glu_strings_matrices_projection_image_scaling_and_mipmaps_execute() {
    unsafe {
        let Some(_context) = GlDibContext::new(32, 32) else {
            panic!("OpenGL DIB context failed")
        };

        let error = gl::gluErrorString(0);
        assert!(!error.is_null(), "gluErrorString");
        let error_unicode = gl::gluErrorUnicodeStringEXT(0);
        println!("gluErrorUnicodeStringEXT null={}", error_unicode.is_null());
        let version = gl::gluGetString(gl::GLU_VERSION);
        assert!(!version.is_null(), "gluGetString GLU_VERSION");

        gl::glMatrixMode(gl::GL_PROJECTION);
        gl::glLoadIdentity();
        gl::gluOrtho2D(0.0, 32.0, 0.0, 32.0);
        gl::gluPerspective(45.0, 1.0, 0.1, 100.0);
        let mut pick_viewport = [0i32, 0, 32, 32];
        gl::gluPickMatrix(16.0, 16.0, 4.0, 4.0, pick_viewport.as_mut_ptr());
        gl::glMatrixMode(gl::GL_MODELVIEW);
        gl::glLoadIdentity();
        gl::gluLookAt(0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0);

        let identity = [
            1.0f64, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        let viewport = [0i32, 0, 32, 32];
        let mut win = [0.0f64; 3];
        assert_ne!(
            gl::gluProject(
                0.0,
                0.0,
                0.0,
                identity.as_ptr(),
                identity.as_ptr(),
                viewport.as_ptr(),
                win.as_mut_ptr(),
                win.as_mut_ptr().add(1),
                win.as_mut_ptr().add(2),
            ),
            0,
            "gluProject"
        );
        let mut object = [0.0f64; 3];
        assert_ne!(
            gl::gluUnProject(
                win[0],
                win[1],
                win[2],
                identity.as_ptr(),
                identity.as_ptr(),
                viewport.as_ptr(),
                object.as_mut_ptr(),
                object.as_mut_ptr().add(1),
                object.as_mut_ptr().add(2),
            ),
            0,
            "gluUnProject"
        );

        let source = [255u8, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255];
        let mut scaled = [0u8; 3];
        assert_eq!(
            gl::gluScaleImage(
                gl::GL_RGB,
                2,
                2,
                gl::GL_UNSIGNED_BYTE,
                source.as_ptr().cast(),
                1,
                1,
                gl::GL_UNSIGNED_BYTE,
                scaled.as_mut_ptr().cast(),
            ),
            0,
            "gluScaleImage"
        );

        let tex1 = [255u8, 0, 0, 0, 255, 0];
        assert_eq!(
            gl::gluBuild1DMipmaps(
                gl::GL_TEXTURE_1D,
                3,
                2,
                gl::GL_RGB,
                gl::GL_UNSIGNED_BYTE,
                tex1.as_ptr().cast(),
            ),
            0,
            "gluBuild1DMipmaps"
        );
        let tex2 = [255u8, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255];
        assert_eq!(
            gl::gluBuild2DMipmaps(
                gl::GL_TEXTURE_2D,
                3,
                2,
                2,
                gl::GL_RGB,
                gl::GL_UNSIGNED_BYTE,
                tex2.as_ptr().cast(),
            ),
            0,
            "gluBuild2DMipmaps"
        );
    }
}

#[test]
fn glu_quadric_configuration_drawing_callback_and_delete_execute() {
    unsafe {
        let Some(_context) = GlDibContext::new(32, 32) else {
            panic!("OpenGL DIB context failed")
        };
        let quadric = gl::gluNewQuadric();
        assert!(!quadric.is_null(), "gluNewQuadric");
        gl::gluQuadricDrawStyle(quadric, gl::GLU_FILL);
        gl::gluQuadricNormals(quadric, gl::GLU_SMOOTH);
        gl::gluQuadricOrientation(quadric, gl::GLU_OUTSIDE);
        gl::gluQuadricTexture(quadric, 1);
        gl::gluQuadricCallback(
            quadric,
            gl::GLU_ERROR,
            glu_error_callback as unsafe extern "system" fn(u32) as usize as isize,
        );
        gl::gluSphere(quadric, 0.5, 4, 2);
        gl::gluCylinder(quadric, 0.25, 0.4, 0.5, 4, 2);
        gl::gluDisk(quadric, 0.1, 0.5, 4, 2);
        gl::gluPartialDisk(quadric, 0.1, 0.5, 4, 2, 0.0, 180.0);
        gl::gluDeleteQuadric(quadric);
    }
}

#[test]
fn glu_tessellation_properties_callbacks_contours_and_delete_execute() {
    unsafe {
        let Some(_context) = GlDibContext::new(32, 32) else {
            panic!("OpenGL DIB context failed")
        };
        let tess = gl::gluNewTess();
        assert!(!tess.is_null(), "gluNewTess");
        gl::gluTessCallback(
            tess,
            gl::GLU_TESS_BEGIN,
            tess_begin_callback as unsafe extern "system" fn(u32) as usize as isize,
        );
        gl::gluTessCallback(
            tess,
            gl::GLU_TESS_VERTEX,
            tess_vertex_callback as unsafe extern "system" fn(*mut c_void) as usize as isize,
        );
        gl::gluTessCallback(
            tess,
            gl::GLU_TESS_END,
            tess_end_callback as unsafe extern "system" fn() as usize as isize,
        );
        gl::gluTessProperty(
            tess,
            gl::GLU_TESS_WINDING_RULE,
            gl::GLU_TESS_WINDING_ODD as f64,
        );
        gl::gluTessProperty(tess, gl::GLU_TESS_TOLERANCE, 0.0);
        let mut winding = 0.0f64;
        gl::gluGetTessProperty(tess, gl::GLU_TESS_WINDING_RULE, &raw mut winding);
        gl::gluTessNormal(tess, 0.0, 0.0, 1.0);

        let mut first = [
            [0.0f64, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        gl::gluTessBeginPolygon(tess, ptr::null_mut());
        gl::gluTessBeginContour(tess);
        for vertex in first.iter_mut() {
            gl::gluTessVertex(tess, vertex.as_mut_ptr(), vertex.as_mut_ptr().cast());
        }
        gl::gluTessEndContour(tess);
        gl::gluTessEndPolygon(tess);

        let mut outer = [
            [0.0f64, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
        ];
        let mut inner = [
            [0.5f64, 0.5, 0.0],
            [1.0, 0.5, 0.0],
            [1.0, 1.0, 0.0],
            [0.5, 1.0, 0.0],
        ];
        gl::gluBeginPolygon(tess);
        for vertex in outer.iter_mut() {
            gl::gluTessVertex(tess, vertex.as_mut_ptr(), vertex.as_mut_ptr().cast());
        }
        gl::gluNextContour(tess, gl::GLU_INTERIOR);
        for vertex in inner.iter_mut() {
            gl::gluTessVertex(tess, vertex.as_mut_ptr(), vertex.as_mut_ptr().cast());
        }
        gl::gluEndPolygon(tess);
        gl::gluDeleteTess(tess);
    }
}

#[test]
fn glu_nurbs_curves_surfaces_trims_properties_callbacks_and_delete_execute() {
    unsafe {
        let Some(_context) = GlDibContext::new(32, 32) else {
            panic!("OpenGL DIB context failed")
        };
        let nurbs = gl::gluNewNurbsRenderer();
        assert!(!nurbs.is_null(), "gluNewNurbsRenderer");
        gl::gluNurbsCallback(
            nurbs,
            gl::GLU_ERROR,
            glu_error_callback as unsafe extern "system" fn(u32) as usize as isize,
        );
        gl::gluNurbsProperty(nurbs, gl::GLU_SAMPLING_TOLERANCE, 10.0);
        gl::gluNurbsProperty(nurbs, gl::GLU_DISPLAY_MODE, gl::GLU_FILL as f32);
        let mut property = 0.0f32;
        gl::gluGetNurbsProperty(nurbs, gl::GLU_SAMPLING_TOLERANCE, &raw mut property);
        let identity_f = [
            1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        let viewport = [0i32, 0, 32, 32];
        gl::gluLoadSamplingMatrices(
            nurbs,
            identity_f.as_ptr(),
            identity_f.as_ptr(),
            viewport.as_ptr(),
        );

        let mut curve_knots = [0.0f32, 0.0, 0.5, 1.0, 1.0];
        let mut curve_control = [0.0f32, 0.0, 0.0, 0.5, 1.0, 0.0, 1.0, 0.0, 0.0];
        gl::gluBeginCurve(nurbs);
        gl::gluNurbsCurve(
            nurbs,
            5,
            curve_knots.as_mut_ptr(),
            3,
            curve_control.as_mut_ptr(),
            2,
            gl::GL_MAP1_VERTEX_3,
        );
        gl::gluEndCurve(nurbs);

        let mut knots = [0.0f32, 0.0, 1.0, 1.0];
        let mut surface_control = [
            0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0,
        ];
        let mut trim = [0.0f32, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0];
        gl::gluBeginSurface(nurbs);
        gl::gluNurbsSurface(
            nurbs,
            4,
            knots.as_mut_ptr(),
            4,
            knots.as_mut_ptr(),
            3,
            6,
            surface_control.as_mut_ptr(),
            2,
            2,
            gl::GL_MAP2_VERTEX_3,
        );
        gl::gluBeginTrim(nurbs);
        gl::gluPwlCurve(nurbs, 5, trim.as_mut_ptr(), 2, gl::GLU_MAP1_TRIM_2);
        gl::gluEndTrim(nurbs);
        gl::gluEndSurface(nurbs);
        gl::gluDeleteNurbsRenderer(nurbs);
        gl::glFlush();
    }
}
