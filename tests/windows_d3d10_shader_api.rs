//! Native Direct3D 10 flat shader/state-block API smoke tests.

#![cfg(windows)]

mod native {
    pub mod d3d10_util;
}

use std::{ffi::c_void, ptr};

use native::d3d10_util::{
    ComPtr, Module, blob_pointer, blob_size, compile_shader, create_device, resolve, vtable,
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
    "float4 main(float4 position : POSITION) : SV_POSITION {\n",
    " return position + float4(1, 2, 3, 4);\n",
    "}\n",
);

fn d3d10_proc<T: Copy>(name: &'static [u8]) -> Option<T> {
    let d3d10 = Module::load("d3d10.dll")?;
    let address = d3d10.proc(name)?;
    Some(resolve(address))
}

fn compiled_shader() -> Option<ComPtr> {
    // D3D10_SHADER_DEBUG: GetShaderDebugInfo is exercised against a blob that really carries
    // debug information when the legacy compiler chooses to emit it.
    let (hr, shader, _errors) = compile_shader(SHADER_SOURCE, b"main\0", b"vs_4_0\0", 1);
    (hr >= 0 && !shader.is_null()).then_some(shader)
}

#[test]
fn d3d10_flat_shader_compile_preprocess_signatures_debug_and_profiles() {
    let Some(shader) = compiled_shader() else {
        return;
    };
    let data = blob_pointer(&shader);
    let size = blob_size(&shader);

    type BinaryBlob = unsafe extern "system" fn(*const c_void, usize, *mut *mut c_void) -> i32;
    for export in [
        b"D3D10GetInputSignatureBlob\0".as_slice(),
        b"D3D10GetOutputSignatureBlob\0".as_slice(),
        b"D3D10GetInputAndOutputSignatureBlob\0".as_slice(),
        b"D3D10GetShaderDebugInfo\0".as_slice(),
    ] {
        let Some(function) = d3d10_proc::<BinaryBlob>(export) else {
            continue;
        };
        let mut blob = ComPtr::null();
        let hr = unsafe { function(data, size, blob.as_mut_ptr()) };
        assert_eq!(hr, 0, "{}", String::from_utf8_lossy(export));
        assert!(!blob.is_null());
    }

    if let Some(disassemble) = d3d10_proc::<
        unsafe extern "system" fn(*const c_void, usize, i32, *const u8, *mut *mut c_void) -> i32,
    >(b"D3D10DisassembleShader\0")
    {
        let mut text = ComPtr::null();
        let hr = unsafe { disassemble(data, size, 0, ptr::null(), text.as_mut_ptr()) };
        assert_eq!(hr, 0);
        assert!(!text.is_null());
    }

    if let Some(preprocess) = d3d10_proc::<
        unsafe extern "system" fn(
            *const u8,
            usize,
            *const u8,
            *const c_void,
            *mut c_void,
            *mut *mut c_void,
            *mut *mut c_void,
        ) -> i32,
    >(b"D3D10PreprocessShader\0")
    {
        let mut text = ComPtr::null();
        let mut errors = ComPtr::null();
        let hr = unsafe {
            preprocess(
                SHADER_SOURCE.as_ptr(),
                SHADER_SOURCE.len(),
                c"memory.hlsl".as_ptr().cast(),
                ptr::null(),
                ptr::null_mut(),
                text.as_mut_ptr(),
                errors.as_mut_ptr(),
            )
        };
        assert_eq!(hr, 0);
        assert!(!text.is_null());
    }

    if let Some(create_blob) = d3d10_proc::<unsafe extern "system" fn(usize, *mut *mut c_void) -> i32>(
        b"D3D10CreateBlob\0",
    ) {
        let mut blob = ComPtr::null();
        let hr = unsafe { create_blob(64, blob.as_mut_ptr()) };
        assert_eq!(hr, 0);
        assert!(!blob.is_null());
        assert!(blob_size(&blob) >= 64);
        assert!(!blob_pointer(&blob).is_null());
    }

    let Some(device) = create_device() else {
        return;
    };
    for export in [
        b"D3D10GetVertexShaderProfile\0".as_slice(),
        b"D3D10GetGeometryShaderProfile\0".as_slice(),
        b"D3D10GetPixelShaderProfile\0".as_slice(),
    ] {
        type Profile = unsafe extern "system" fn(*mut c_void) -> *const u8;
        let Some(profile) = d3d10_proc::<Profile>(export) else {
            continue;
        };
        let text = unsafe { profile(device.0) };
        assert!(!text.is_null());
    }
}

#[test]
fn d3d10_state_block_masks_and_object() {
    let Some(device) = create_device() else {
        return;
    };
    type MaskFn1 = unsafe extern "system" fn(*mut u64) -> i32;
    type MaskFn2 = unsafe extern "system" fn(*mut u64, u32, u32, u32) -> i32;
    type MaskFn3 = unsafe extern "system" fn(*mut u64, *mut u64, *mut u64) -> i32;
    type MaskGet = unsafe extern "system" fn(*mut u64, u32, u32) -> i32;

    let mut x = [0u64; 16];
    let mut y = [0u64; 16];
    let mut z = [0u64; 16];
    if let Some(enable_all) = d3d10_proc::<MaskFn1>(b"D3D10StateBlockMaskEnableAll\0") {
        assert_eq!(unsafe { enable_all(x.as_mut_ptr()) }, 0);
        assert_eq!(unsafe { enable_all(y.as_mut_ptr()) }, 0);
    }
    if let Some(disable_capture) = d3d10_proc::<MaskFn2>(b"D3D10StateBlockMaskDisableCapture\0") {
        // D3D10_DST_VS_CONSTANT_BUFFERS: clear one constant-buffer capture bit.
        assert_eq!(unsafe { disable_capture(x.as_mut_ptr(), 7, 0, 1) }, 0);
    }
    if let Some(enable_capture) = d3d10_proc::<MaskFn2>(b"D3D10StateBlockMaskEnableCapture\0") {
        assert_eq!(unsafe { enable_capture(x.as_mut_ptr(), 7, 0, 1) }, 0);
    }
    if let Some(get_setting) = d3d10_proc::<MaskGet>(b"D3D10StateBlockMaskGetSetting\0") {
        assert_ne!(unsafe { get_setting(x.as_mut_ptr(), 7, 0) }, 0);
    }
    if let Some(disable_all) = d3d10_proc::<MaskFn1>(b"D3D10StateBlockMaskDisableAll\0") {
        assert_eq!(unsafe { disable_all(y.as_mut_ptr()) }, 0);
    }
    for (export, invert) in [
        (b"D3D10StateBlockMaskUnion\0".as_slice(), false),
        (b"D3D10StateBlockMaskIntersect\0".as_slice(), false),
        (b"D3D10StateBlockMaskDifference\0".as_slice(), false),
    ] {
        let _ = invert;
        let Some(function) = d3d10_proc::<MaskFn3>(export) else {
            continue;
        };
        assert_eq!(
            unsafe { function(x.as_mut_ptr(), y.as_mut_ptr(), z.as_mut_ptr()) },
            0
        );
    }

    type CreateStateBlock =
        unsafe extern "system" fn(*mut c_void, *mut u64, *mut *mut c_void) -> i32;
    let Some(create_state_block) = d3d10_proc::<CreateStateBlock>(b"D3D10CreateStateBlock\0")
    else {
        return;
    };
    let mut state_block = ComPtr::null();
    let hr = unsafe { create_state_block(device.0, x.as_mut_ptr(), state_block.as_mut_ptr()) };
    assert_eq!(hr, 0);
    assert!(!state_block.is_null());

    assert_eq!(vcall!(state_block.0, 3, () -> i32, ()), 0);
    assert_eq!(vcall!(state_block.0, 4, () -> i32, ()), 0);
    assert_eq!(vcall!(state_block.0, 5, () -> i32, ()), 0);
    let mut state_device = ComPtr::null();
    assert_eq!(
        vcall!(state_block.0, 6, (*mut *mut c_void) -> i32, (state_device.as_mut_ptr())),
        0
    );
    assert!(!state_device.is_null());
}
