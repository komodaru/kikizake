#![cfg(windows)]

mod native {
    pub mod opengl;
}

use windows_sys::Win32::Graphics::OpenGL as gl;

use native::opengl::GlDibContext;

#[test]
fn opengl_matrices_attributes_evaluators_selection_and_feedback_execute() {
    unsafe {
        let Some(_context) = GlDibContext::new(32, 32) else {
            panic!("OpenGL DIB context failed")
        };

        gl::glViewport(0, 0, 32, 32);
        gl::glScissor(0, 0, 32, 32);
        let clip = [1.0f64, 0.0, 0.0, 8.0];
        gl::glClipPlane(gl::GL_CLIP_PLANE0, clip.as_ptr());
        let mut clip_out = [0.0f64; 4];
        gl::glGetClipPlane(gl::GL_CLIP_PLANE0, clip_out.as_mut_ptr());

        let identity_f = [
            1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        let identity_d = [
            1.0f64, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        gl::glMatrixMode(gl::GL_PROJECTION);
        gl::glLoadMatrixf(identity_f.as_ptr());
        gl::glMultMatrixf(identity_f.as_ptr());
        gl::glLoadMatrixd(identity_d.as_ptr());
        gl::glMultMatrixd(identity_d.as_ptr());
        gl::glFrustum(-1.0, 1.0, -1.0, 1.0, 1.0, 32.0);
        gl::glMatrixMode(gl::GL_MODELVIEW);
        gl::glPushMatrix();
        gl::glTranslated(1.0, 2.0, 3.0);
        gl::glTranslatef(0.5, 0.5, 0.5);
        gl::glRotated(15.0, 0.0, 0.0, 1.0);
        gl::glRotatef(15.0, 0.0, 1.0, 0.0);
        gl::glScaled(0.5, 0.5, 0.5);
        gl::glScalef(2.0, 2.0, 2.0);
        gl::glPopMatrix();
        gl::glPushAttrib(gl::GL_ALL_ATTRIB_BITS);
        gl::glPopAttrib();
        gl::glPushClientAttrib(gl::GL_CLIENT_ALL_ATTRIB_BITS);
        gl::glPopClientAttrib();

        let map1_f = [0.0f32, 0.0, 0.0, 1.0, 1.0, 0.0];
        let map1_d = [0.0f64, 0.0, 0.0, 1.0, 1.0, 0.0];
        gl::glMap1f(gl::GL_MAP1_VERTEX_3, 0.0, 1.0, 3, 2, map1_f.as_ptr());
        gl::glMap1d(gl::GL_MAP1_VERTEX_3, 0.0, 1.0, 3, 2, map1_d.as_ptr());
        let map2_f = [
            0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0,
        ];
        let map2_d = [
            0.0f64, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0,
        ];
        gl::glMap2f(
            gl::GL_MAP2_VERTEX_3,
            0.0,
            1.0,
            3,
            2,
            0.0,
            1.0,
            6,
            2,
            map2_f.as_ptr(),
        );
        gl::glMap2d(
            gl::GL_MAP2_VERTEX_3,
            0.0,
            1.0,
            3,
            2,
            0.0,
            1.0,
            6,
            2,
            map2_d.as_ptr(),
        );
        gl::glEnable(gl::GL_MAP1_VERTEX_3);
        gl::glEnable(gl::GL_MAP2_VERTEX_3);
        gl::glMapGrid1f(2, 0.0, 1.0);
        gl::glMapGrid1d(2, 0.0, 1.0);
        gl::glMapGrid2f(2, 0.0, 1.0, 2, 0.0, 1.0);
        gl::glMapGrid2d(2, 0.0, 1.0, 2, 0.0, 1.0);
        gl::glEvalPoint1(1);
        gl::glEvalPoint2(1, 1);
        gl::glEvalMesh1(gl::GL_LINE, 0, 2);
        gl::glEvalMesh2(gl::GL_LINE, 0, 2, 0, 2);
        let mut map_out_f = [0.0f32; 16];
        let mut map_out_d = [0.0f64; 16];
        let mut map_out_i = [0i32; 16];
        gl::glGetMapfv(gl::GL_MAP1_VERTEX_3, gl::GL_COEFF, map_out_f.as_mut_ptr());
        gl::glGetMapdv(gl::GL_MAP1_VERTEX_3, gl::GL_COEFF, map_out_d.as_mut_ptr());
        gl::glGetMapiv(gl::GL_MAP1_VERTEX_3, gl::GL_ORDER, map_out_i.as_mut_ptr());

        let mut select_buffer = [0u32; 64];
        gl::glSelectBuffer(64, select_buffer.as_mut_ptr());
        gl::glRenderMode(gl::GL_SELECT);
        gl::glInitNames();
        gl::glPushName(1);
        gl::glBegin(gl::GL_POINTS);
        gl::glVertex3f(0.0, 0.0, -2.0);
        gl::glEnd();
        gl::glPopName();
        gl::glLoadName(2);
        gl::glBegin(gl::GL_POINTS);
        gl::glVertex3f(0.1, 0.1, -2.0);
        gl::glEnd();
        let hits = gl::glRenderMode(gl::GL_RENDER);
        println!("selection hits={hits}");

        let mut feedback_buffer = [0.0f32; 128];
        gl::glFeedbackBuffer(128, gl::GL_3D, feedback_buffer.as_mut_ptr());
        gl::glRenderMode(gl::GL_FEEDBACK);
        gl::glPassThrough(7.0);
        gl::glBegin(gl::GL_POINTS);
        gl::glVertex3f(0.0, 0.0, -2.0);
        gl::glEnd();
        let feedback_count = gl::glRenderMode(gl::GL_RENDER);
        println!("feedback values={feedback_count}");
        gl::glFinish();
    }
}
