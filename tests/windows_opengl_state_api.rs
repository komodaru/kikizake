#![cfg(windows)]

mod native {
    pub mod opengl;
}

use windows_sys::Win32::Graphics::OpenGL as gl;

use native::opengl::GlDibContext;

#[test]
fn opengl_fixed_pipeline_state_lighting_stipple_and_queries_execute() {
    unsafe {
        let Some(_context) = GlDibContext::new(32, 32) else {
            panic!("OpenGL DIB context failed")
        };

        gl::glDrawBuffer(gl::GL_FRONT);
        gl::glReadBuffer(gl::GL_FRONT);
        gl::glClearColor(0.1, 0.2, 0.3, 0.4);
        gl::glClearAccum(0.0, 0.0, 0.0, 0.0);
        gl::glClearDepth(0.75);
        gl::glClearIndex(0.0);
        gl::glClearStencil(0);
        gl::glClear(gl::GL_COLOR_BUFFER_BIT | gl::GL_DEPTH_BUFFER_BIT | gl::GL_STENCIL_BUFFER_BIT);
        gl::glAccum(gl::GL_LOAD, 0.5);

        gl::glEnable(gl::GL_DEPTH_TEST);
        gl::glDepthFunc(gl::GL_LEQUAL);
        gl::glDepthMask(1);
        gl::glDepthRange(0.0, 1.0);
        assert_ne!(gl::glIsEnabled(gl::GL_DEPTH_TEST), 0);
        gl::glDisable(gl::GL_DEPTH_TEST);
        gl::glEnable(gl::GL_BLEND);
        gl::glBlendFunc(gl::GL_SRC_ALPHA, gl::GL_ONE_MINUS_SRC_ALPHA);
        gl::glAlphaFunc(gl::GL_GREATER, 0.25);
        gl::glLogicOp(gl::GL_COPY);
        gl::glColorMask(1, 1, 1, 1);
        gl::glIndexMask(0xff);
        gl::glShadeModel(gl::GL_SMOOTH);
        gl::glCullFace(gl::GL_BACK);
        gl::glFrontFace(gl::GL_CCW);
        gl::glHint(gl::GL_PERSPECTIVE_CORRECTION_HINT, gl::GL_NICEST);
        gl::glLineWidth(1.5);
        gl::glLineStipple(1, 0xaaaa);
        gl::glPointSize(2.0);
        gl::glPolygonMode(gl::GL_FRONT_AND_BACK, gl::GL_FILL);
        gl::glPolygonOffset(1.0, 1.0);
        gl::glStencilFunc(gl::GL_ALWAYS, 1, 0xff);
        gl::glStencilMask(0xff);
        gl::glStencilOp(gl::GL_KEEP, gl::GL_KEEP, gl::GL_REPLACE);

        gl::glEnable(gl::GL_LIGHTING);
        gl::glEnable(gl::GL_LIGHT0);
        gl::glLightModelf(gl::GL_LIGHT_MODEL_LOCAL_VIEWER, 1.0);
        gl::glLightModeli(gl::GL_LIGHT_MODEL_TWO_SIDE, 0);
        let ambient = [0.2f32, 0.2, 0.2, 1.0];
        gl::glLightModelfv(gl::GL_LIGHT_MODEL_AMBIENT, ambient.as_ptr());
        gl::glLightModeliv(gl::GL_LIGHT_MODEL_TWO_SIDE, [0i32].as_ptr());
        let light_position = [0.0f32, 0.0, 1.0, 0.0];
        let light_color = [1.0f32, 1.0, 1.0, 1.0];
        gl::glLightf(gl::GL_LIGHT0, gl::GL_SPOT_EXPONENT, 0.0);
        gl::glLighti(gl::GL_LIGHT0, gl::GL_SPOT_CUTOFF, 180);
        gl::glLightfv(gl::GL_LIGHT0, gl::GL_POSITION, light_position.as_ptr());
        gl::glLightiv(gl::GL_LIGHT0, gl::GL_DIFFUSE, [1, 1, 1, 1].as_ptr());
        gl::glLightiv(gl::GL_LIGHT0, gl::GL_SPECULAR, [1, 1, 1, 1].as_ptr());
        gl::glLightfv(gl::GL_LIGHT0, gl::GL_AMBIENT, light_color.as_ptr());
        gl::glColorMaterial(gl::GL_FRONT_AND_BACK, gl::GL_AMBIENT_AND_DIFFUSE);
        gl::glEnable(gl::GL_COLOR_MATERIAL);
        gl::glMaterialf(gl::GL_FRONT_AND_BACK, gl::GL_SHININESS, 32.0);
        gl::glMateriali(gl::GL_FRONT_AND_BACK, gl::GL_SHININESS, 32);
        gl::glMaterialfv(gl::GL_FRONT_AND_BACK, gl::GL_AMBIENT, light_color.as_ptr());
        gl::glMaterialiv(gl::GL_FRONT_AND_BACK, gl::GL_DIFFUSE, [1, 1, 1, 1].as_ptr());

        let stipple = [0xaau8; 128];
        gl::glPolygonStipple(stipple.as_ptr());
        let mut stipple_out = [0u8; 128];
        gl::glGetPolygonStipple(stipple_out.as_mut_ptr());

        let mut bools = [0u8; 16];
        let mut ints = [0i32; 16];
        let mut floats = [0.0f32; 16];
        let mut doubles = [0.0f64; 16];
        gl::glGetBooleanv(gl::GL_DEPTH_WRITEMASK, bools.as_mut_ptr());
        gl::glGetIntegerv(gl::GL_VIEWPORT, ints.as_mut_ptr());
        gl::glGetFloatv(gl::GL_LINE_WIDTH, floats.as_mut_ptr());
        gl::glGetDoublev(gl::GL_DEPTH_RANGE, doubles.as_mut_ptr());
        gl::glGetLightfv(gl::GL_LIGHT0, gl::GL_POSITION, floats.as_mut_ptr());
        gl::glGetLightiv(gl::GL_LIGHT0, gl::GL_POSITION, ints.as_mut_ptr());
        gl::glGetMaterialfv(gl::GL_FRONT, gl::GL_AMBIENT, floats.as_mut_ptr());
        gl::glGetMaterialiv(gl::GL_FRONT, gl::GL_SHININESS, ints.as_mut_ptr());
        let version = gl::glGetString(gl::GL_VERSION);
        assert!(!version.is_null(), "GL_VERSION string");
        let error = gl::glGetError();
        println!("state query error={error}");
    }
}
