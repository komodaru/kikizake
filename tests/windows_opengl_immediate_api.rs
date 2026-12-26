#![cfg(windows)]

mod native {
    pub mod opengl;
}

use windows_sys::Win32::Graphics::OpenGL as gl;

use native::opengl::GlDibContext;

#[test]
fn opengl_immediate_mode_variants_edges_bitmaps_and_display_lists_execute() {
    unsafe {
        let Some(_context) = GlDibContext::new(32, 32) else {
            panic!("OpenGL DIB context failed")
        };
        let vb = [1i8; 8];
        let vs = [1i16; 8];
        let vi = [1i32; 8];
        let vub = [1u8; 8];
        let vus = [1u16; 8];
        let vui = [1u32; 8];
        let vf = [0.25f32; 8];
        let vd = [0.25f64; 8];

        gl::glMatrixMode(gl::GL_MODELVIEW);
        gl::glLoadIdentity();
        gl::glOrtho(0.0, 32.0, 0.0, 32.0, -1.0, 1.0);

        gl::glRasterPos2d(0.25, 0.25);
        gl::glRasterPos2dv(vd.as_ptr());
        gl::glRasterPos2f(0.25, 0.25);
        gl::glRasterPos2fv(vf.as_ptr());
        gl::glRasterPos2i(1, 1);
        gl::glRasterPos2iv(vi.as_ptr());
        gl::glRasterPos2s(1, 1);
        gl::glRasterPos2sv(vs.as_ptr());
        gl::glRasterPos3d(0.25, 0.25, 0.25);
        gl::glRasterPos3dv(vd.as_ptr());
        gl::glRasterPos3f(0.25, 0.25, 0.25);
        gl::glRasterPos3fv(vf.as_ptr());
        gl::glRasterPos3i(1, 1, 1);
        gl::glRasterPos3iv(vi.as_ptr());
        gl::glRasterPos3s(1, 1, 1);
        gl::glRasterPos3sv(vs.as_ptr());
        gl::glRasterPos4d(0.25, 0.25, 0.25, 0.25);
        gl::glRasterPos4dv(vd.as_ptr());
        gl::glRasterPos4f(0.25, 0.25, 0.25, 0.25);
        gl::glRasterPos4fv(vf.as_ptr());
        gl::glRasterPos4i(1, 1, 1, 1);
        gl::glRasterPos4iv(vi.as_ptr());
        gl::glRasterPos4s(1, 1, 1, 1);
        gl::glRasterPos4sv(vs.as_ptr());

        gl::glBegin(gl::GL_TRIANGLES);

        gl::glColor3b(1, 1, 1);
        gl::glColor3bv(vb.as_ptr());
        gl::glColor3d(0.25, 0.25, 0.25);
        gl::glColor3dv(vd.as_ptr());
        gl::glColor3f(0.25, 0.25, 0.25);
        gl::glColor3fv(vf.as_ptr());
        gl::glColor3i(1, 1, 1);
        gl::glColor3iv(vi.as_ptr());
        gl::glColor3s(1, 1, 1);
        gl::glColor3sv(vs.as_ptr());
        gl::glColor3ub(1, 1, 1);
        gl::glColor3ubv(vub.as_ptr());
        gl::glColor3ui(1, 1, 1);
        gl::glColor3uiv(vui.as_ptr());
        gl::glColor3us(1, 1, 1);
        gl::glColor3usv(vus.as_ptr());
        gl::glColor4b(1, 1, 1, 1);
        gl::glColor4bv(vb.as_ptr());
        gl::glColor4d(0.25, 0.25, 0.25, 0.25);
        gl::glColor4dv(vd.as_ptr());
        gl::glColor4f(0.25, 0.25, 0.25, 0.25);
        gl::glColor4fv(vf.as_ptr());
        gl::glColor4i(1, 1, 1, 1);
        gl::glColor4iv(vi.as_ptr());
        gl::glColor4s(1, 1, 1, 1);
        gl::glColor4sv(vs.as_ptr());
        gl::glColor4ub(1, 1, 1, 1);
        gl::glColor4ubv(vub.as_ptr());
        gl::glColor4ui(1, 1, 1, 1);
        gl::glColor4uiv(vui.as_ptr());
        gl::glColor4us(1, 1, 1, 1);
        gl::glColor4usv(vus.as_ptr());

        gl::glNormal3b(1, 1, 1);
        gl::glNormal3bv(vb.as_ptr());
        gl::glNormal3d(0.25, 0.25, 0.25);
        gl::glNormal3dv(vd.as_ptr());
        gl::glNormal3f(0.25, 0.25, 0.25);
        gl::glNormal3fv(vf.as_ptr());
        gl::glNormal3i(1, 1, 1);
        gl::glNormal3iv(vi.as_ptr());
        gl::glNormal3s(1, 1, 1);
        gl::glNormal3sv(vs.as_ptr());

        gl::glTexCoord1d(0.25);
        gl::glTexCoord1dv(vd.as_ptr());
        gl::glTexCoord1f(0.25);
        gl::glTexCoord1fv(vf.as_ptr());
        gl::glTexCoord1i(1);
        gl::glTexCoord1iv(vi.as_ptr());
        gl::glTexCoord1s(1);
        gl::glTexCoord1sv(vs.as_ptr());
        gl::glTexCoord2d(0.25, 0.25);
        gl::glTexCoord2dv(vd.as_ptr());
        gl::glTexCoord2f(0.25, 0.25);
        gl::glTexCoord2fv(vf.as_ptr());
        gl::glTexCoord2i(1, 1);
        gl::glTexCoord2iv(vi.as_ptr());
        gl::glTexCoord2s(1, 1);
        gl::glTexCoord2sv(vs.as_ptr());
        gl::glTexCoord3d(0.25, 0.25, 0.25);
        gl::glTexCoord3dv(vd.as_ptr());
        gl::glTexCoord3f(0.25, 0.25, 0.25);
        gl::glTexCoord3fv(vf.as_ptr());
        gl::glTexCoord3i(1, 1, 1);
        gl::glTexCoord3iv(vi.as_ptr());
        gl::glTexCoord3s(1, 1, 1);
        gl::glTexCoord3sv(vs.as_ptr());
        gl::glTexCoord4d(0.25, 0.25, 0.25, 0.25);
        gl::glTexCoord4dv(vd.as_ptr());
        gl::glTexCoord4f(0.25, 0.25, 0.25, 0.25);
        gl::glTexCoord4fv(vf.as_ptr());
        gl::glTexCoord4i(1, 1, 1, 1);
        gl::glTexCoord4iv(vi.as_ptr());
        gl::glTexCoord4s(1, 1, 1, 1);
        gl::glTexCoord4sv(vs.as_ptr());

        gl::glVertex2d(0.25, 0.25);
        gl::glVertex2dv(vd.as_ptr());
        gl::glVertex2f(0.25, 0.25);
        gl::glVertex2fv(vf.as_ptr());
        gl::glVertex2i(1, 1);
        gl::glVertex2iv(vi.as_ptr());
        gl::glVertex2s(1, 1);
        gl::glVertex2sv(vs.as_ptr());
        gl::glVertex3d(0.25, 0.25, 0.25);
        gl::glVertex3dv(vd.as_ptr());
        gl::glVertex3f(0.25, 0.25, 0.25);
        gl::glVertex3fv(vf.as_ptr());
        gl::glVertex3i(1, 1, 1);
        gl::glVertex3iv(vi.as_ptr());
        gl::glVertex3s(1, 1, 1);
        gl::glVertex3sv(vs.as_ptr());
        gl::glVertex4d(0.25, 0.25, 0.25, 0.25);
        gl::glVertex4dv(vd.as_ptr());
        gl::glVertex4f(0.25, 0.25, 0.25, 0.25);
        gl::glVertex4fv(vf.as_ptr());
        gl::glVertex4i(1, 1, 1, 1);
        gl::glVertex4iv(vi.as_ptr());
        gl::glVertex4s(1, 1, 1, 1);
        gl::glVertex4sv(vs.as_ptr());

        gl::glIndexd(0.25);
        gl::glIndexdv(vd.as_ptr());
        gl::glIndexf(0.25);
        gl::glIndexfv(vf.as_ptr());
        gl::glIndexi(1);
        gl::glIndexiv(vi.as_ptr());
        gl::glIndexs(1);
        gl::glIndexsv(vs.as_ptr());
        gl::glIndexub(1);
        gl::glIndexubv(vub.as_ptr());

        gl::glEvalCoord1d(0.25);
        gl::glEvalCoord1dv(vd.as_ptr());
        gl::glEvalCoord1f(0.25);
        gl::glEvalCoord1fv(vf.as_ptr());
        gl::glEvalCoord2d(0.25, 0.25);
        gl::glEvalCoord2dv(vd.as_ptr());
        gl::glEvalCoord2f(0.25, 0.25);
        gl::glEvalCoord2fv(vf.as_ptr());
        gl::glEnd();

        gl::glEdgeFlag(1);
        let edge = [1u8];
        gl::glEdgeFlagv(edge.as_ptr());
        gl::glRasterPos2i(1, 1);
        let bitmap_bits = [0xaau8, 0x55, 0xaa, 0x55];
        gl::glBitmap(4, 4, 0.0, 0.0, 1.0, 1.0, bitmap_bits.as_ptr());
        gl::glRectd(0.25, 0.25, 0.25, 0.25);
        gl::glRectdv(vd.as_ptr(), vd.as_ptr());
        gl::glRectf(0.25, 0.25, 0.25, 0.25);
        gl::glRectfv(vf.as_ptr(), vf.as_ptr());
        gl::glRecti(1, 1, 1, 1);
        gl::glRectiv(vi.as_ptr(), vi.as_ptr());
        gl::glRects(1, 1, 1, 1);
        gl::glRectsv(vs.as_ptr(), vs.as_ptr());
        let first_list = gl::glGenLists(2);
        assert_ne!(first_list, 0, "glGenLists");
        gl::glNewList(first_list, gl::GL_COMPILE);
        gl::glColor3f(1.0, 0.0, 0.0);
        gl::glBegin(gl::GL_POINTS);
        gl::glVertex2f(1.0, 1.0);
        gl::glEnd();
        gl::glEndList();
        gl::glNewList(first_list + 1, gl::GL_COMPILE);
        gl::glColor3f(0.0, 1.0, 0.0);
        gl::glEndList();
        assert_ne!(gl::glIsList(first_list), 0);
        gl::glCallList(first_list);
        gl::glListBase(first_list);
        let indices = [0u8, 1];
        gl::glCallLists(2, gl::GL_UNSIGNED_BYTE, indices.as_ptr().cast());
        gl::glDeleteLists(first_list, 2);
        assert_eq!(gl::glIsList(first_list), 0);
        gl::glFlush();
    }
}
