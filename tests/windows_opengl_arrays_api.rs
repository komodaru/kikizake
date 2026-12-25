#![cfg(windows)]

mod native {
    pub mod opengl;
}

use std::ffi::c_void;
use std::ptr;
use windows_sys::Win32::Graphics::OpenGL as gl;

use native::opengl::GlDibContext;

#[test]
fn opengl_client_arrays_interleaved_arrays_and_element_drawing_execute() {
    unsafe {
        let Some(_context) = GlDibContext::new(32, 32) else {
            panic!("OpenGL DIB context failed")
        };

        let vertices = [
            0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0,
        ];
        let colors = [
            1.0f32, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
        ];
        let normals = [
            0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0,
        ];
        let texcoords = [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let color_indices = [0u8, 1, 2, 3];
        let edge_flags = [1u8, 1, 1, 1];
        let elements = [0u8, 1, 2, 2, 1, 3];

        gl::glVertexPointer(3, gl::GL_FLOAT, 0, vertices.as_ptr().cast());
        gl::glColorPointer(4, gl::GL_FLOAT, 0, colors.as_ptr().cast());
        gl::glNormalPointer(gl::GL_FLOAT, 0, normals.as_ptr().cast());
        gl::glTexCoordPointer(2, gl::GL_FLOAT, 0, texcoords.as_ptr().cast());
        gl::glIndexPointer(gl::GL_UNSIGNED_BYTE, 0, color_indices.as_ptr().cast());
        gl::glEdgeFlagPointer(0, edge_flags.as_ptr().cast());

        gl::glEnableClientState(gl::GL_VERTEX_ARRAY);
        gl::glEnableClientState(gl::GL_COLOR_ARRAY);
        gl::glEnableClientState(gl::GL_NORMAL_ARRAY);
        gl::glEnableClientState(gl::GL_TEXTURE_COORD_ARRAY);
        gl::glEnableClientState(gl::GL_INDEX_ARRAY);
        gl::glEnableClientState(gl::GL_EDGE_FLAG_ARRAY);

        let mut pointer: *mut c_void = ptr::null_mut();
        gl::glGetPointerv(gl::GL_VERTEX_ARRAY_POINTER, &raw mut pointer);
        assert_eq!(pointer.cast::<f32>(), vertices.as_ptr() as *mut f32);
        gl::glGetPointerv(gl::GL_COLOR_ARRAY_POINTER, &raw mut pointer);
        gl::glGetPointerv(gl::GL_NORMAL_ARRAY_POINTER, &raw mut pointer);
        gl::glGetPointerv(gl::GL_TEXTURE_COORD_ARRAY_POINTER, &raw mut pointer);
        gl::glGetPointerv(gl::GL_INDEX_ARRAY_POINTER, &raw mut pointer);
        gl::glGetPointerv(gl::GL_EDGE_FLAG_ARRAY_POINTER, &raw mut pointer);

        gl::glArrayElement(0);
        gl::glDrawArrays(gl::GL_TRIANGLES, 0, 3);
        gl::glDrawElements(
            gl::GL_TRIANGLES,
            6,
            gl::GL_UNSIGNED_BYTE,
            elements.as_ptr().cast(),
        );

        gl::glDisableClientState(gl::GL_INDEX_ARRAY);
        gl::glDisableClientState(gl::GL_EDGE_FLAG_ARRAY);
        gl::glDisableClientState(gl::GL_TEXTURE_COORD_ARRAY);
        gl::glDisableClientState(gl::GL_NORMAL_ARRAY);
        gl::glDisableClientState(gl::GL_COLOR_ARRAY);
        gl::glDisableClientState(gl::GL_VERTEX_ARRAY);

        let interleaved = [
            0.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0,
            1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0,
        ];
        gl::glInterleavedArrays(gl::GL_T2F_N3F_V3F, 0, interleaved.as_ptr().cast());
        gl::glDrawArrays(gl::GL_TRIANGLES, 0, 3);
        gl::glFlush();
    }
}
