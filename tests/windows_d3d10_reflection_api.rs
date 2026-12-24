//! Native Direct3D 10 shader-reflection smoke tests.
//!
//! `ID3D10ShaderReflection` comes from `d3d10.dll`; the extended `ID3D10ShaderReflection1`
//! factory was shipped only in the legacy D3DX10 versions 33 through 39, so the extended half is
//! deliberately dynamic and version-tolerant.

#![cfg(windows)]

mod native {
    pub mod d3d10_util;
}

use std::ffi::c_void;

use native::d3d10_util::{
    ComPtr, Module, blob_pointer, blob_size, compile_shader, resolve, vtable,
};

macro_rules! vcall {
    ($object:expr, $slot:expr, () -> $ret:ty, ()) => {{
        type F = unsafe extern "system" fn(*mut c_void) -> $ret;
        let f: F = unsafe { vtable($object, $slot) };
        unsafe { f($object) }
    }};
    ($object:expr, $slot:expr, ($($ty:ty),+) -> $ret:ty, ($($arg:expr),+ $(,)?)) => {{
        type F = unsafe extern "system" fn(*mut c_void, $($ty),+) -> $ret;
        let f: F = unsafe { vtable($object, $slot) };
        unsafe { f($object, $($arg),+) }
    }};
}

const SHADER_SOURCE: &str = concat!(
    "cbuffer Constants : register(b0) {\n",
    " float4 color;\n",
    " struct Nested { float scale; float4 offset; } nested;\n",
    " float weights[2];\n",
    "};\n",
    "Texture2D inputTexture;\n",
    "SamplerState inputSampler;\n",
    "struct VSIn { float4 pos : POSITION; float2 uv : TEXCOORD0; };\n",
    "struct VSOut { float4 pos : SV_POSITION; float2 uv : TEXCOORD0; };\n",
    "VSOut main(VSIn input) {\n",
    " VSOut output;\n",
    " output.pos = input.pos * nested.scale + nested.offset;\n",
    " output.uv = input.uv + weights[0];\n",
    " return output;\n",
    "}\n",
);

fn compiled_shader() -> Option<ComPtr> {
    let (hr, shader, _errors) = compile_shader(SHADER_SOURCE, b"main\0", b"vs_4_0\0", 0);
    (hr >= 0 && !shader.is_null()).then_some(shader)
}

fn reflect10(shader: &ComPtr) -> (i32, ComPtr) {
    let Some(d3d10) = Module::load("d3d10.dll") else {
        return (-1, ComPtr::null());
    };
    let Some(address) = d3d10.proc(b"D3D10ReflectShader\0") else {
        return (-1, ComPtr::null());
    };
    type Reflect = unsafe extern "system" fn(*const c_void, usize, *mut *mut c_void) -> i32;
    let reflect: Reflect = resolve(address);
    let mut reflection = ComPtr::null();
    let hr = unsafe {
        reflect(
            blob_pointer(shader),
            blob_size(shader),
            reflection.as_mut_ptr(),
        )
    };
    (hr, reflection)
}

fn reflect10_1(shader: &ComPtr) -> (i32, ComPtr) {
    for version in (33..=39).rev() {
        let name = format!("d3dx10_{version}.dll");
        let Some(d3dx10) = Module::load(&name) else {
            continue;
        };
        let Some(address) = d3dx10.proc(b"D3DX10ReflectShader\0") else {
            continue;
        };
        type Reflect = unsafe extern "system" fn(*const c_void, usize, *mut *mut c_void) -> i32;
        let reflect: Reflect = resolve(address);
        let mut reflection = ComPtr::null();
        let hr = unsafe {
            reflect(
                blob_pointer(shader),
                blob_size(shader),
                reflection.as_mut_ptr(),
            )
        };
        return (hr, reflection);
    }
    (-1, ComPtr::null())
}

fn walk_reflection_base(reflection: &ComPtr) {
    let object = reflection.0;
    let mut shader_desc = [0u64; 40];
    assert_eq!(
        vcall!(object, 3, (*mut u64) -> i32, (shader_desc.as_mut_ptr())),
        0
    );

    let cb0 = vcall!(object, 4, (u32) -> *mut c_void, (0));
    let cb_name = vcall!(object, 5, (*const u8) -> *mut c_void, (c"Constants".as_ptr().cast()));
    assert!(!cb0.is_null());
    assert_eq!(cb0, cb_name);

    let mut binding_desc = [0u64; 12];
    assert_eq!(
        vcall!(object, 6, (u32, *mut u64) -> i32, (0, binding_desc.as_mut_ptr())),
        0
    );
    let mut input_desc = [0u64; 12];
    assert_eq!(
        vcall!(object, 7, (u32, *mut u64) -> i32, (0, input_desc.as_mut_ptr())),
        0
    );
    let mut output_desc = [0u64; 12];
    assert_eq!(
        vcall!(object, 8, (u32, *mut u64) -> i32, (0, output_desc.as_mut_ptr())),
        0
    );

    let mut cb_desc = [0u64; 8];
    assert_eq!(vcall!(cb0, 0, (*mut u64) -> i32, (cb_desc.as_mut_ptr())), 0);
    let variable0 = vcall!(cb0, 1, (u32) -> *mut c_void, (0));
    let variable_name = vcall!(cb0, 2, (*const u8) -> *mut c_void, (c"color".as_ptr().cast()));
    assert!(!variable0.is_null());
    assert_eq!(variable0, variable_name);

    let mut variable_desc = [0u64; 12];
    assert_eq!(
        vcall!(variable0, 0, (*mut u64) -> i32, (variable_desc.as_mut_ptr())),
        0
    );
    let variable_type = vcall!(variable0, 1, () -> *mut c_void, ());
    assert!(!variable_type.is_null());

    let mut type_desc = [0u64; 16];
    assert_eq!(
        vcall!(variable_type, 0, (*mut u64) -> i32, (type_desc.as_mut_ptr())),
        0
    );
    let _member_type0 = vcall!(variable_type, 1, (u32) -> *mut c_void, (0));
    let _member_type_name =
        vcall!(variable_type, 2, (*const u8) -> *mut c_void, (c"x".as_ptr().cast()));
    let _member_type_name_text = vcall!(variable_type, 3, (u32) -> *const u8, (0));

    let nested = vcall!(cb0, 2, (*const u8) -> *mut c_void, (c"nested".as_ptr().cast()));
    assert!(!nested.is_null());
    let nested_type = vcall!(nested, 1, () -> *mut c_void, ());
    let nested_member0 = vcall!(nested_type, 1, (u32) -> *mut c_void, (0));
    let nested_member_name =
        vcall!(nested_type, 2, (*const u8) -> *mut c_void, (c"scale".as_ptr().cast()));
    assert!(!nested_member0.is_null());
    assert_eq!(nested_member0, nested_member_name);
    let member_name = vcall!(nested_type, 3, (u32) -> *const u8, (0));
    assert!(!member_name.is_null());
}

#[test]
fn d3d10_shader_reflection_base_surface() {
    let Some(shader) = compiled_shader() else {
        return;
    };
    let (hr, reflection) = reflect10(&shader);
    assert_eq!(hr, 0);
    assert!(!reflection.is_null());
    walk_reflection_base(&reflection);
}

#[test]
fn d3d10_shader_reflection1_extended_surface() {
    let Some(shader) = compiled_shader() else {
        return;
    };
    let (hr, reflection) = reflect10_1(&shader);
    if hr < 0 || reflection.is_null() {
        // The legacy D3DX10 33-39 runtime is optional. The base reflection test above uses only
        // the inbox d3d10.dll; this extended interface is skipped when D3DX is absent.
        return;
    }

    walk_reflection_base(&reflection);
    let object = reflection.0;
    let variable = vcall!(object, 9, (*const u8) -> *mut c_void, (c"color".as_ptr().cast()));
    assert!(!variable.is_null());
    let mut binding_desc = [0u64; 12];
    assert_eq!(
        vcall!(
            object,
            10,
            (*const u8, *mut u64) -> i32,
            (c"Constants".as_ptr().cast(), binding_desc.as_mut_ptr())
        ),
        0
    );
    for slot in 11..=14 {
        let mut count = u32::MAX;
        assert_eq!(vcall!(object, slot, (*mut u32) -> i32, (&raw mut count)), 0);
        assert_ne!(count, u32::MAX);
    }
    let mut primitive = 0u32;
    assert_eq!(
        vcall!(object, 15, (*mut u32) -> i32, (&raw mut primitive)),
        0
    );
    let mut level9 = u32::MAX;
    assert_eq!(vcall!(object, 16, (*mut u32) -> i32, (&raw mut level9)), 0);
    assert_eq!(level9, 0);
    let mut sample_frequency = u32::MAX;
    assert_eq!(
        vcall!(object, 17, (*mut u32) -> i32, (&raw mut sample_frequency)),
        0
    );
    assert_eq!(sample_frequency, 0);
}
