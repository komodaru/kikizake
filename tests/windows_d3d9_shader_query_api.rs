//! Native smoke coverage for Direct3D 9 shader objects, constants and event queries.

#![cfg(windows)]

mod native {
    pub mod d3d9_fixture;
}

use native::d3d9_fixture::{
    ClassicFixture, ComPtr, D3DGETDATA_FLUSH, D3DISSUE_END, D3DQUERYTYPE_EVENT, HResult, S_FALSE,
    S_OK, classic_fixture, create_pixel_shader, create_query, create_vertex_shader, vtable_method,
};

use std::ffi::c_void;
use std::ptr;

type ObjectGetDevice = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type ShaderGetFunction = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut u32) -> HResult;
type SetShader = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
type GetShader = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type SetConstantF = unsafe extern "system" fn(*mut c_void, u32, *const f32, u32) -> HResult;
type GetConstantF = unsafe extern "system" fn(*mut c_void, u32, *mut f32, u32) -> HResult;
type SetConstantI = unsafe extern "system" fn(*mut c_void, u32, *const i32, u32) -> HResult;
type GetConstantI = unsafe extern "system" fn(*mut c_void, u32, *mut i32, u32) -> HResult;
type SetConstantB = unsafe extern "system" fn(*mut c_void, u32, *const i32, u32) -> HResult;
type GetConstantB = unsafe extern "system" fn(*mut c_void, u32, *mut i32, u32) -> HResult;
type QueryGetType = unsafe extern "system" fn(*mut c_void) -> u32;
type QueryGetDataSize = unsafe extern "system" fn(*mut c_void) -> u32;
type QueryIssue = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
type QueryGetData = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> HResult;

// D3DXAssembleShader output for:
//   vs.2.0 / dcl_position v0 / mov oPos, v0
const VERTEX_SHADER_20: [u32; 8] = [
    0xfffe_0200,
    0x0200_001f,
    0x8000_0000,
    0x900f_0000,
    0x0200_0001,
    0xc00f_0000,
    0x90e4_0000,
    0x0000_ffff,
];

// D3DXAssembleShader output for:
//   ps.2.0 / mov r0, c0 / mov oC0, r0
const PIXEL_SHADER_20: [u32; 8] = [
    0xffff_0200,
    0x0200_0001,
    0x800f_0000,
    0xa0e4_0000,
    0x0200_0001,
    0x800f_0800,
    0x80e4_0000,
    0x0000_ffff,
];

fn fixture_or_skip(test: &str) -> Option<ClassicFixture> {
    match classic_fixture() {
        Ok(fixture) => Some(fixture),
        Err(reason) => {
            eprintln!("skipped {test}: Direct3D 9 fixture is unavailable: {reason:?}");
            None
        }
    }
}

unsafe fn shader_object_round_trip(
    shader: *mut c_void,
    device: *mut c_void,
    expected_words: &[u32],
    label: &str,
) {
    // IDirect3D{Vertex,Pixel}Shader9::GetDevice is slot 3 in both interfaces.
    // SAFETY: shader is live and parent receives one device reference.
    let get_device: ObjectGetDevice = unsafe { vtable_method(shader, 3) };
    let mut parent = ComPtr::null();
    // SAFETY: output is a valid COM interface location.
    let hr = unsafe { get_device(shader, parent.as_mut_ptr()) };
    assert_eq!(hr, 0, "{label}::GetDevice failed: {hr:#010x}");
    assert_eq!(
        parent.as_ptr(),
        device,
        "{label} returned a different device"
    );

    // GetFunction is slot 4. First query the byte size with a null data pointer.
    // SAFETY: shader is live and size is writable.
    let get_function: ShaderGetFunction = unsafe { vtable_method(shader, 4) };
    let mut byte_size = 0_u32;
    // SAFETY: null data is the documented size-query form.
    let hr = unsafe { get_function(shader, ptr::null_mut(), &mut byte_size) };
    assert_eq!(hr, 0, "{label}::GetFunction(size) failed: {hr:#010x}");
    assert_eq!(
        byte_size as usize,
        expected_words.len() * size_of::<u32>(),
        "{label} byte size did not match its embedded token stream"
    );

    let mut words = vec![0_u32; expected_words.len()];
    let mut actual_size = byte_size;
    // SAFETY: words has byte_size writable bytes, matching the queried size.
    let hr = unsafe { get_function(shader, words.as_mut_ptr().cast(), &mut actual_size) };
    assert_eq!(hr, 0, "{label}::GetFunction(data) failed: {hr:#010x}");
    assert_eq!(actual_size, byte_size);
    assert_eq!(words, expected_words, "{label} token stream changed");
}

unsafe fn float_constant_round_trip(
    device: *mut c_void,
    set_slot: usize,
    get_slot: usize,
    label: &str,
) {
    // SAFETY: device is live; the slots are the documented shader-constant methods.
    let set_constant: SetConstantF = unsafe { vtable_method(device, set_slot) };
    // SAFETY: same live device.
    let get_constant: GetConstantF = unsafe { vtable_method(device, get_slot) };
    let values = [1.0_f32, 2.0, 3.5, -4.25];
    // SAFETY: values points to four floats, exactly one vector4 constant.
    let hr = unsafe { set_constant(device, 0, values.as_ptr(), 1) };
    assert_eq!(hr, 0, "{label} SetConstantF failed: {hr:#010x}");
    let mut actual = [0.0_f32; 4];
    // SAFETY: actual has room for the one vector4 constant requested.
    let hr = unsafe { get_constant(device, 0, actual.as_mut_ptr(), 1) };
    assert_eq!(hr, 0, "{label} GetConstantF failed: {hr:#010x}");
    assert_eq!(actual, values, "{label} float constants did not round-trip");
}

unsafe fn integer_constant_round_trip(
    device: *mut c_void,
    set_slot: usize,
    get_slot: usize,
    label: &str,
) {
    // SAFETY: device is live; the slots are the documented shader-constant methods.
    let set_constant: SetConstantI = unsafe { vtable_method(device, set_slot) };
    // SAFETY: same live device.
    let get_constant: GetConstantI = unsafe { vtable_method(device, get_slot) };
    let values = [3_i32, -5, 8, 13];
    // SAFETY: values points to four ints, exactly one vector4i constant.
    let hr = unsafe { set_constant(device, 0, values.as_ptr(), 1) };
    assert_eq!(hr, 0, "{label} SetConstantI failed: {hr:#010x}");
    let mut actual = [0_i32; 4];
    // SAFETY: actual has room for the one vector4i constant requested.
    let hr = unsafe { get_constant(device, 0, actual.as_mut_ptr(), 1) };
    assert_eq!(hr, 0, "{label} GetConstantI failed: {hr:#010x}");
    assert_eq!(
        actual, values,
        "{label} integer constants did not round-trip"
    );
}

unsafe fn bool_constant_round_trip(
    device: *mut c_void,
    set_slot: usize,
    get_slot: usize,
    label: &str,
) {
    // SAFETY: device is live; the slots are the documented shader-constant methods.
    let set_constant: SetConstantB = unsafe { vtable_method(device, set_slot) };
    // SAFETY: same live device.
    let get_constant: GetConstantB = unsafe { vtable_method(device, get_slot) };
    let values = [1_i32, 0, 1];
    // SAFETY: values points to three WINBOOL-sized constants.
    let hr = unsafe { set_constant(device, 0, values.as_ptr(), values.len() as u32) };
    assert_eq!(hr, 0, "{label} SetConstantB failed: {hr:#010x}");
    let mut actual = [0_i32; 3];
    // SAFETY: actual has room for the three boolean constants requested.
    let hr = unsafe { get_constant(device, 0, actual.as_mut_ptr(), actual.len() as u32) };
    assert_eq!(hr, 0, "{label} GetConstantB failed: {hr:#010x}");
    assert_eq!(
        actual, values,
        "{label} boolean constants did not round-trip"
    );
}

#[test]
fn d3d9_vertex_shader_constants_and_function_round_trip() {
    let Some(fixture) = fixture_or_skip("vertex shader test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SAFETY: VERTEX_SHADER_20 is a complete token stream ending in D3DVSD_END.
    let (hr, shader) = unsafe { create_vertex_shader(device, VERTEX_SHADER_20.as_ptr()) };
    if hr != 0 {
        eprintln!("skipped vertex shader test: shader model 2.0 is unavailable: {hr:#010x}");
        return;
    }
    assert!(!shader.is_null());

    // SetVertexShader/GetVertexShader are device slots 92 and 93.
    // SAFETY: device is live.
    let set_shader: SetShader = unsafe { vtable_method(device, 92) };
    // SAFETY: same live device.
    let get_shader: GetShader = unsafe { vtable_method(device, 93) };
    // SAFETY: shader is a live vertex-shader object created by this device.
    let hr = unsafe { set_shader(device, shader.as_ptr()) };
    assert_eq!(hr, 0, "SetVertexShader failed: {hr:#010x}");
    let mut current = ComPtr::null();
    // SAFETY: output receives the currently bound shader reference.
    let hr = unsafe { get_shader(device, current.as_mut_ptr()) };
    assert_eq!(hr, 0, "GetVertexShader failed: {hr:#010x}");
    assert_eq!(current.as_ptr(), shader.as_ptr());

    // SAFETY: shader and device are live.
    unsafe {
        shader_object_round_trip(shader.as_ptr(), device, &VERTEX_SHADER_20, "vertex shader")
    };

    // Vertex shader constant methods are device slots 94 through 99.
    // SAFETY: device is live.
    unsafe {
        float_constant_round_trip(device, 94, 95, "vertex shader");
        integer_constant_round_trip(device, 96, 97, "vertex shader");
        bool_constant_round_trip(device, 98, 99, "vertex shader");
    }

    // SAFETY: null clears the current vertex-shader binding.
    let hr = unsafe { set_shader(device, ptr::null_mut()) };
    assert_eq!(hr, 0, "clearing SetVertexShader failed: {hr:#010x}");
}

#[test]
fn d3d9_pixel_shader_constants_and_function_round_trip() {
    let Some(fixture) = fixture_or_skip("pixel shader test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SAFETY: PIXEL_SHADER_20 is a complete token stream ending in D3DPS_END.
    let (hr, shader) = unsafe { create_pixel_shader(device, PIXEL_SHADER_20.as_ptr()) };
    if hr != 0 {
        eprintln!("skipped pixel shader test: shader model 2.0 is unavailable: {hr:#010x}");
        return;
    }
    assert!(!shader.is_null());

    // SetPixelShader/GetPixelShader are device slots 107 and 108.
    // SAFETY: device is live.
    let set_shader: SetShader = unsafe { vtable_method(device, 107) };
    // SAFETY: same live device.
    let get_shader: GetShader = unsafe { vtable_method(device, 108) };
    // SAFETY: shader is a live pixel-shader object created by this device.
    let hr = unsafe { set_shader(device, shader.as_ptr()) };
    assert_eq!(hr, 0, "SetPixelShader failed: {hr:#010x}");
    let mut current = ComPtr::null();
    // SAFETY: output receives the currently bound shader reference.
    let hr = unsafe { get_shader(device, current.as_mut_ptr()) };
    assert_eq!(hr, 0, "GetPixelShader failed: {hr:#010x}");
    assert_eq!(current.as_ptr(), shader.as_ptr());

    // SAFETY: shader and device are live.
    unsafe { shader_object_round_trip(shader.as_ptr(), device, &PIXEL_SHADER_20, "pixel shader") };

    // Pixel shader constant methods are device slots 109 through 114.
    // SAFETY: device is live.
    unsafe {
        float_constant_round_trip(device, 109, 110, "pixel shader");
        integer_constant_round_trip(device, 111, 112, "pixel shader");
        bool_constant_round_trip(device, 113, 114, "pixel shader");
    }

    // SAFETY: null clears the current pixel-shader binding.
    let hr = unsafe { set_shader(device, ptr::null_mut()) };
    assert_eq!(hr, 0, "clearing SetPixelShader failed: {hr:#010x}");
}

#[test]
fn d3d9_event_query_lifecycle_completes() {
    let Some(fixture) = fixture_or_skip("event query test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SAFETY: device is live and EVENT is a retail query type.
    let (hr, query) = unsafe { create_query(device, D3DQUERYTYPE_EVENT) };
    assert_eq!(hr, 0, "CreateQuery(EVENT) failed: {hr:#010x}");
    assert!(!query.is_null());
    let query_ptr = query.as_ptr();

    // IDirect3DQuery9::GetDevice/GetType/GetDataSize are slots 3, 4, and 5.
    // SAFETY: query is live and output receives one device reference.
    let get_device: ObjectGetDevice = unsafe { vtable_method(query_ptr, 3) };
    let mut parent = ComPtr::null();
    // SAFETY: output is a valid COM interface location.
    let hr = unsafe { get_device(query_ptr, parent.as_mut_ptr()) };
    assert_eq!(hr, 0, "IDirect3DQuery9::GetDevice failed: {hr:#010x}");
    assert_eq!(parent.as_ptr(), device);

    // SAFETY: query is live.
    let get_type: QueryGetType = unsafe { vtable_method(query_ptr, 4) };
    // SAFETY: query is live.
    let query_type = unsafe { get_type(query_ptr) };
    assert_eq!(query_type, D3DQUERYTYPE_EVENT);

    // SAFETY: query is live.
    let get_data_size: QueryGetDataSize = unsafe { vtable_method(query_ptr, 5) };
    // SAFETY: query is live.
    let data_size = unsafe { get_data_size(query_ptr) };
    assert_eq!(
        data_size,
        size_of::<u32>() as u32,
        "event query is a BOOL result"
    );

    // Issue/GetData are slots 6 and 7. EVENT uses D3DISSUE_END only.
    // SAFETY: query is live.
    let issue: QueryIssue = unsafe { vtable_method(query_ptr, 6) };
    // SAFETY: same live query.
    let get_data: QueryGetData = unsafe { vtable_method(query_ptr, 7) };
    // SAFETY: END is the only valid issue flag for an event query.
    let hr = unsafe { issue(query_ptr, D3DISSUE_END) };
    assert_eq!(hr, 0, "IDirect3DQuery9::Issue(END) failed: {hr:#010x}");

    let mut completed = false;
    let mut answer = 0_u32;
    for _ in 0..10_000 {
        // SAFETY: answer is a DWORD-sized BOOL output matching GetDataSize.
        let hr = unsafe {
            get_data(
                query_ptr,
                (&raw mut answer).cast(),
                size_of::<u32>() as u32,
                D3DGETDATA_FLUSH,
            )
        };
        assert!(
            hr == S_OK || hr == S_FALSE,
            "IDirect3DQuery9::GetData failed: {hr:#010x}"
        );
        if hr == S_OK {
            completed = true;
            break;
        }
        std::thread::yield_now();
    }
    assert!(completed, "event query did not complete after 10000 polls");
    assert_ne!(answer, 0, "event query completion answer was false");
}
