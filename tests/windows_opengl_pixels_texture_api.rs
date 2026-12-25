#![cfg(windows)]

mod native {
    pub mod opengl;
}

use windows_sys::Win32::Graphics::OpenGL as gl;

use native::opengl::GlDibContext;

#[test]
fn opengl_pixel_transfer_draw_read_copy_and_texture_objects_execute() {
    unsafe {
        let Some(_context) = GlDibContext::new(32, 32) else {
            panic!("OpenGL DIB context failed")
        };

        gl::glFogf(gl::GL_FOG_DENSITY, 0.5);
        gl::glFogi(gl::GL_FOG_MODE, gl::GL_EXP as i32);
        let fog_color = [0.25f32, 0.5, 0.75, 1.0];
        gl::glFogfv(gl::GL_FOG_COLOR, fog_color.as_ptr());
        gl::glFogiv(gl::GL_FOG_COLOR, [64, 128, 255, 255].as_ptr());

        gl::glPixelStorei(gl::GL_UNPACK_ALIGNMENT, 1);
        gl::glPixelStoref(gl::GL_UNPACK_ALIGNMENT, 1.0);
        gl::glPixelTransferi(gl::GL_MAP_COLOR, 0);
        gl::glPixelTransferf(gl::GL_RED_SCALE, 1.0);
        gl::glPixelZoom(1.0, 1.0);
        let map_f = [0.0f32, 1.0];
        let map_ui = [0u32, 255];
        let map_us = [0u16, 255];
        gl::glPixelMapfv(gl::GL_PIXEL_MAP_R_TO_R, 2, map_f.as_ptr());
        gl::glPixelMapuiv(gl::GL_PIXEL_MAP_I_TO_I, 2, map_ui.as_ptr());
        gl::glPixelMapusv(gl::GL_PIXEL_MAP_S_TO_S, 2, map_us.as_ptr());
        let mut map_out_f = [0.0f32; 4];
        let mut map_out_ui = [0u32; 4];
        let mut map_out_us = [0u16; 4];
        gl::glGetPixelMapfv(gl::GL_PIXEL_MAP_R_TO_R, map_out_f.as_mut_ptr());
        gl::glGetPixelMapuiv(gl::GL_PIXEL_MAP_I_TO_I, map_out_ui.as_mut_ptr());
        gl::glGetPixelMapusv(gl::GL_PIXEL_MAP_S_TO_S, map_out_us.as_mut_ptr());

        let pixels = [
            255u8, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        gl::glRasterPos2i(0, 0);
        gl::glDrawPixels(
            2,
            2,
            gl::GL_RGBA,
            gl::GL_UNSIGNED_BYTE,
            pixels.as_ptr().cast(),
        );
        let mut readback = [0u8; 16];
        gl::glReadPixels(
            0,
            0,
            2,
            2,
            gl::GL_RGBA,
            gl::GL_UNSIGNED_BYTE,
            readback.as_mut_ptr().cast(),
        );
        gl::glCopyPixels(0, 0, 2, 2, gl::GL_COLOR);

        let mut textures = [0u32; 2];
        gl::glGenTextures(2, textures.as_mut_ptr());
        assert_ne!(textures[0], 0, "glGenTextures 2d");
        assert_ne!(textures[1], 0, "glGenTextures 1d");
        gl::glBindTexture(gl::GL_TEXTURE_2D, textures[0]);
        let priorities = [1.0f32, 0.5];
        gl::glPrioritizeTextures(2, textures.as_ptr(), priorities.as_ptr());
        assert_ne!(gl::glIsTexture(textures[0]), 0, "glIsTexture bound texture");

        gl::glTexParameteri(
            gl::GL_TEXTURE_2D,
            gl::GL_TEXTURE_MIN_FILTER,
            gl::GL_NEAREST as i32,
        );
        gl::glTexParameterf(
            gl::GL_TEXTURE_2D,
            gl::GL_TEXTURE_MAG_FILTER,
            gl::GL_NEAREST as f32,
        );
        let wrap = [gl::GL_REPEAT as i32];
        gl::glTexParameteriv(gl::GL_TEXTURE_2D, gl::GL_TEXTURE_WRAP_S, wrap.as_ptr());
        let border = [0.0f32, 0.0, 0.0, 1.0];
        gl::glTexParameterfv(
            gl::GL_TEXTURE_2D,
            gl::GL_TEXTURE_BORDER_COLOR,
            border.as_ptr(),
        );
        gl::glTexImage2D(
            gl::GL_TEXTURE_2D,
            0,
            4,
            2,
            2,
            0,
            gl::GL_RGBA,
            gl::GL_UNSIGNED_BYTE,
            pixels.as_ptr().cast(),
        );
        gl::glTexSubImage2D(
            gl::GL_TEXTURE_2D,
            0,
            0,
            0,
            1,
            1,
            gl::GL_RGBA,
            gl::GL_UNSIGNED_BYTE,
            pixels.as_ptr().cast(),
        );
        gl::glCopyTexImage2D(gl::GL_TEXTURE_2D, 0, gl::GL_RGBA, 0, 0, 2, 2, 0);
        gl::glCopyTexSubImage2D(gl::GL_TEXTURE_2D, 0, 0, 0, 0, 0, 1, 1);

        gl::glBindTexture(gl::GL_TEXTURE_1D, textures[1]);
        gl::glTexImage1D(
            gl::GL_TEXTURE_1D,
            0,
            4,
            2,
            0,
            gl::GL_RGBA,
            gl::GL_UNSIGNED_BYTE,
            pixels.as_ptr().cast(),
        );
        gl::glTexSubImage1D(
            gl::GL_TEXTURE_1D,
            0,
            0,
            1,
            gl::GL_RGBA,
            gl::GL_UNSIGNED_BYTE,
            pixels.as_ptr().cast(),
        );
        gl::glCopyTexImage1D(gl::GL_TEXTURE_1D, 0, gl::GL_RGBA, 0, 0, 2, 0);
        gl::glCopyTexSubImage1D(gl::GL_TEXTURE_1D, 0, 0, 0, 0, 1);
        let mut resident = [0u8; 2];
        let all_resident = gl::glAreTexturesResident(2, textures.as_ptr(), resident.as_mut_ptr());
        println!("glAreTexturesResident={all_resident} details={resident:?}");

        gl::glTexEnvi(
            gl::GL_TEXTURE_ENV,
            gl::GL_TEXTURE_ENV_MODE,
            gl::GL_MODULATE as i32,
        );
        gl::glTexEnvf(
            gl::GL_TEXTURE_ENV,
            gl::GL_TEXTURE_ENV_MODE,
            gl::GL_MODULATE as f32,
        );
        let env_color = [1.0f32, 1.0, 1.0, 1.0];
        gl::glTexEnvfv(
            gl::GL_TEXTURE_ENV,
            gl::GL_TEXTURE_ENV_COLOR,
            env_color.as_ptr(),
        );
        gl::glTexEnviv(
            gl::GL_TEXTURE_ENV,
            gl::GL_TEXTURE_ENV_MODE,
            [gl::GL_MODULATE as i32].as_ptr(),
        );
        gl::glTexGeni(
            gl::GL_S,
            gl::GL_TEXTURE_GEN_MODE,
            gl::GL_OBJECT_LINEAR as i32,
        );
        gl::glTexGenf(
            gl::GL_S,
            gl::GL_TEXTURE_GEN_MODE,
            gl::GL_OBJECT_LINEAR as f32,
        );
        gl::glTexGend(
            gl::GL_T,
            gl::GL_TEXTURE_GEN_MODE,
            gl::GL_OBJECT_LINEAR as f64,
        );
        let plane_f = [1.0f32, 0.0, 0.0, 0.0];
        let plane_d = [1.0f64, 0.0, 0.0, 0.0];
        let plane_i = [1i32, 0, 0, 0];
        gl::glTexGenfv(gl::GL_S, gl::GL_OBJECT_PLANE, plane_f.as_ptr());
        gl::glTexGendv(gl::GL_T, gl::GL_OBJECT_PLANE, plane_d.as_ptr());
        gl::glTexGeniv(gl::GL_S, gl::GL_OBJECT_PLANE, plane_i.as_ptr());

        let mut texture_out = [0u8; 16];
        gl::glGetTexImage(
            gl::GL_TEXTURE_2D,
            0,
            gl::GL_RGBA,
            gl::GL_UNSIGNED_BYTE,
            texture_out.as_mut_ptr().cast(),
        );
        let mut query_f = [0.0f32; 8];
        let mut query_i = [0i32; 8];
        let mut query_d = [0.0f64; 8];
        gl::glGetTexParameterfv(
            gl::GL_TEXTURE_2D,
            gl::GL_TEXTURE_BORDER_COLOR,
            query_f.as_mut_ptr(),
        );
        gl::glGetTexParameteriv(
            gl::GL_TEXTURE_2D,
            gl::GL_TEXTURE_MIN_FILTER,
            query_i.as_mut_ptr(),
        );
        gl::glGetTexLevelParameterfv(
            gl::GL_TEXTURE_2D,
            0,
            gl::GL_TEXTURE_WIDTH,
            query_f.as_mut_ptr(),
        );
        gl::glGetTexLevelParameteriv(
            gl::GL_TEXTURE_2D,
            0,
            gl::GL_TEXTURE_HEIGHT,
            query_i.as_mut_ptr(),
        );
        gl::glGetTexEnvfv(
            gl::GL_TEXTURE_ENV,
            gl::GL_TEXTURE_ENV_COLOR,
            query_f.as_mut_ptr(),
        );
        gl::glGetTexEnviv(
            gl::GL_TEXTURE_ENV,
            gl::GL_TEXTURE_ENV_MODE,
            query_i.as_mut_ptr(),
        );
        gl::glGetTexGenfv(gl::GL_S, gl::GL_OBJECT_PLANE, query_f.as_mut_ptr());
        gl::glGetTexGeniv(gl::GL_S, gl::GL_TEXTURE_GEN_MODE, query_i.as_mut_ptr());
        gl::glGetTexGendv(gl::GL_T, gl::GL_OBJECT_PLANE, query_d.as_mut_ptr());

        gl::glDeleteTextures(2, textures.as_ptr());
    }
}
