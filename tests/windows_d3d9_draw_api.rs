//! Native smoke coverage for Direct3D 9 index buffers, streams, drawing and patches.

#![cfg(windows)]

mod native {
    pub mod d3d9_fixture;
}

use native::d3d9_fixture::{
    ClassicFixture, ComPtr, D3DDECLMETHOD_DEFAULT, D3DDECLTYPE_FLOAT3, D3DDECLUSAGE_POSITION,
    D3DERR_INVALIDCALL, D3DERR_NOTAVAILABLE, D3DFMT_INDEX16, D3DFVF_XYZ, D3DPOOL_SYSTEMMEM,
    D3DPT_TRIANGLELIST, D3DUSAGE_SOFTWAREPROCESSING, HResult, IndexBufferDesc, RectPatchInfo,
    TriPatchInfo, VertexElement, classic_fixture, create_index_buffer, create_vertex_buffer,
    create_vertex_declaration, vtable_method,
};

use std::ffi::c_void;
use std::mem::{offset_of, size_of};
use std::ptr;

type BufferLock =
    unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void, u32) -> HResult;
type BufferUnlock = unsafe extern "system" fn(*mut c_void) -> HResult;
type IndexBufferGetDesc = unsafe extern "system" fn(*mut c_void, *mut IndexBufferDesc) -> HResult;
type SceneMethod = unsafe extern "system" fn(*mut c_void) -> HResult;
type SetFvf = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
type SetStreamSource =
    unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32, u32) -> HResult;
type GetStreamSource =
    unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void, *mut u32, *mut u32) -> HResult;
type SetStreamSourceFreq = unsafe extern "system" fn(*mut c_void, u32, u32) -> HResult;
type GetStreamSourceFreq = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> HResult;
type SetIndices = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
type GetIndices = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type DrawPrimitive = unsafe extern "system" fn(*mut c_void, u32, u32, u32) -> HResult;
type DrawIndexedPrimitive =
    unsafe extern "system" fn(*mut c_void, u32, i32, u32, u32, u32, u32) -> HResult;
type DrawIndexedPrimitiveUp = unsafe extern "system" fn(
    *mut c_void,
    u32,
    u32,
    u32,
    u32,
    *const c_void,
    u32,
    *const c_void,
    u32,
) -> HResult;
type ProcessVertices =
    unsafe extern "system" fn(*mut c_void, u32, u32, u32, *mut c_void, *mut c_void, u32) -> HResult;
type ObjectGetDevice = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
type DrawRectPatch =
    unsafe extern "system" fn(*mut c_void, u32, *const f32, *const RectPatchInfo) -> HResult;
type DrawTriPatch =
    unsafe extern "system" fn(*mut c_void, u32, *const f32, *const TriPatchInfo) -> HResult;
type DeletePatch = unsafe extern "system" fn(*mut c_void, u32) -> HResult;

const D3DFVF_XYZRHW: u32 = 0x0004;
const D3DBASIS_BEZIER: u32 = 0;
const D3DDEGREE_CUBIC: u32 = 3;
const VERTEX_STRIDE: u32 = 12;

fn fixture_or_skip(test: &str) -> Option<ClassicFixture> {
    match classic_fixture() {
        Ok(fixture) => Some(fixture),
        Err(reason) => {
            eprintln!("skipped {test}: Direct3D 9 fixture is unavailable: {reason:?}");
            None
        }
    }
}

fn assert_layouts() {
    assert_eq!(size_of::<IndexBufferDesc>(), 20);
    assert_eq!(offset_of!(IndexBufferDesc, size), 16);
    assert_eq!(size_of::<VertexElement>(), 8);
    assert_eq!(offset_of!(VertexElement, usage_index), 7);
    assert_eq!(size_of::<RectPatchInfo>(), 28);
    assert_eq!(offset_of!(RectPatchInfo, degree), 24);
    assert_eq!(size_of::<TriPatchInfo>(), 16);
    assert_eq!(offset_of!(TriPatchInfo, degree), 12);
}

fn positions() -> [f32; 48] {
    let mut vertices = [0.0_f32; 48];
    let triangle = [-0.5_f32, -0.5, 0.5, 0.5, -0.5, 0.5, 0.0, 0.5, 0.5];
    vertices[..9].copy_from_slice(&triangle);
    // Fill the rest of a 4x4 cubic Bezier control grid with in-frustum points.
    for index in 3..16 {
        let x = -0.5 + (index % 4) as f32 / 3.0;
        let y = -0.5 + (index / 4) as f32 / 3.0;
        vertices[index * 3] = x;
        vertices[index * 3 + 1] = y;
        vertices[index * 3 + 2] = 0.5;
    }
    vertices
}

unsafe fn create_position_buffer(
    device: *mut c_void,
    vertex_count: u32,
    usage: u32,
) -> (HResult, ComPtr) {
    // SAFETY: device is live and the system-memory buffer is large enough for
    // vertex_count three-float positions.
    let (hr, buffer) = unsafe {
        create_vertex_buffer(
            device,
            vertex_count * VERTEX_STRIDE,
            usage,
            D3DFVF_XYZ,
            D3DPOOL_SYSTEMMEM,
        )
    };
    if hr != 0 || buffer.is_null() {
        return (hr, buffer);
    }

    // Lock/Unlock are IDirect3DVertexBuffer9 slots 11 and 12.
    // SAFETY: buffer is live.
    let lock: BufferLock = unsafe { vtable_method(buffer.as_ptr(), 11) };
    // SAFETY: same live vertex buffer.
    let unlock: BufferUnlock = unsafe { vtable_method(buffer.as_ptr(), 12) };
    let mut data = ptr::null_mut();
    let byte_len = vertex_count as usize * VERTEX_STRIDE as usize;
    // SAFETY: the full buffer range is valid and flags zero requests a normal lock.
    let lock_hr = unsafe { lock(buffer.as_ptr(), 0, byte_len as u32, &mut data, 0) };
    assert_eq!(lock_hr, 0, "vertex-buffer Lock failed: {lock_hr:#010x}");
    assert!(!data.is_null(), "vertex-buffer Lock returned null data");
    let vertices = positions();
    // SAFETY: positions has 48 floats = 192 bytes, and callers request at least
    // the 16-vertex buffer used by this fixture. The locked range is writable.
    unsafe {
        ptr::copy_nonoverlapping(vertices.as_ptr().cast::<u8>(), data.cast::<u8>(), byte_len);
    }
    // SAFETY: buffer is locked exactly once above.
    let unlock_hr = unsafe { unlock(buffer.as_ptr()) };
    assert_eq!(
        unlock_hr, 0,
        "vertex-buffer Unlock failed: {unlock_hr:#010x}"
    );
    (hr, buffer)
}

unsafe fn set_position_stream(device: *mut c_void, buffer: *mut c_void) {
    // SAFETY: device is live; SetFVF is slot 89 and SetStreamSource slot 100.
    let set_fvf: SetFvf = unsafe { vtable_method(device, 89) };
    // SAFETY: D3DFVF_XYZ matches the position buffer layout.
    let hr = unsafe { set_fvf(device, D3DFVF_XYZ) };
    assert_eq!(hr, 0, "SetFVF(XYZ) failed: {hr:#010x}");
    // SAFETY: device is live.
    let set_stream: SetStreamSource = unsafe { vtable_method(device, 100) };
    // SAFETY: buffer has three-float positions at stride 12 starting at zero.
    let hr = unsafe { set_stream(device, 0, buffer, 0, VERTEX_STRIDE) };
    assert_eq!(hr, 0, "SetStreamSource failed: {hr:#010x}");
}

#[test]
fn d3d9_index_buffer_stream_state_and_indexed_draws() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("stream and indexed-draw test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SAFETY: device is live; 16 system-memory XYZ vertices cover all draw input.
    let (hr, vertex_buffer) =
        unsafe { create_position_buffer(device, 16, D3DUSAGE_SOFTWAREPROCESSING) };
    assert_eq!(hr, 0, "CreateVertexBuffer failed: {hr:#010x}");
    assert!(!vertex_buffer.is_null());

    // IDirect3DDevice9::CreateIndexBuffer is slot 27.
    // SAFETY: device is live and six bytes hold three u16 indices.
    let (hr, index_buffer) =
        unsafe { create_index_buffer(device, 6, 0, D3DFMT_INDEX16, D3DPOOL_SYSTEMMEM) };
    assert_eq!(hr, 0, "CreateIndexBuffer failed: {hr:#010x}");
    assert!(!index_buffer.is_null());

    // IDirect3DIndexBuffer9::Lock/Unlock/GetDesc are slots 11, 12, and 13.
    // SAFETY: index buffer is live.
    let lock: BufferLock = unsafe { vtable_method(index_buffer.as_ptr(), 11) };
    // SAFETY: same live index buffer.
    let unlock: BufferUnlock = unsafe { vtable_method(index_buffer.as_ptr(), 12) };
    // SAFETY: same live index buffer.
    let get_desc: IndexBufferGetDesc = unsafe { vtable_method(index_buffer.as_ptr(), 13) };
    let mut index_data = ptr::null_mut();
    // SAFETY: the full six-byte buffer range is valid.
    let hr = unsafe { lock(index_buffer.as_ptr(), 0, 6, &mut index_data, 0) };
    assert_eq!(hr, 0, "IDirect3DIndexBuffer9::Lock failed: {hr:#010x}");
    assert!(!index_data.is_null());
    let indices = [0_u16, 1, 2];
    // SAFETY: the locked range has room for exactly these three u16 indices.
    unsafe { ptr::copy_nonoverlapping(indices.as_ptr(), index_data.cast::<u16>(), indices.len()) };
    // SAFETY: the index buffer is locked exactly once above.
    let hr = unsafe { unlock(index_buffer.as_ptr()) };
    assert_eq!(hr, 0, "IDirect3DIndexBuffer9::Unlock failed: {hr:#010x}");

    let mut desc = IndexBufferDesc::default();
    // SAFETY: index buffer is live and desc has the verified d3d9types.h layout.
    let hr = unsafe { get_desc(index_buffer.as_ptr(), &mut desc) };
    assert_eq!(hr, 0, "IDirect3DIndexBuffer9::GetDesc failed: {hr:#010x}");
    assert_eq!(desc.size, 6);
    assert_eq!(desc.format, D3DFMT_INDEX16);
    assert_eq!(desc.pool, D3DPOOL_SYSTEMMEM);

    // SAFETY: vertex stream zero is valid for this device/buffer pair.
    unsafe { set_position_stream(device, vertex_buffer.as_ptr()) };

    // GetStreamSource is slot 101.
    // SAFETY: device is live and all three outputs are writable.
    let get_stream: GetStreamSource = unsafe { vtable_method(device, 101) };
    let mut actual_buffer = ComPtr::null();
    let mut offset = u32::MAX;
    let mut stride = 0;
    // SAFETY: stream zero was successfully bound above.
    let hr = unsafe {
        get_stream(
            device,
            0,
            actual_buffer.as_mut_ptr(),
            &mut offset,
            &mut stride,
        )
    };
    assert_eq!(hr, 0, "GetStreamSource failed: {hr:#010x}");
    assert_eq!(actual_buffer.as_ptr(), vertex_buffer.as_ptr());
    assert_eq!((offset, stride), (0, VERTEX_STRIDE));

    // Stream frequency methods are slots 102 and 103; one is the ordinary
    // non-instanced divider and must be valid on every device.
    // SAFETY: device is live.
    let set_frequency: SetStreamSourceFreq = unsafe { vtable_method(device, 102) };
    // SAFETY: same live device.
    let get_frequency: GetStreamSourceFreq = unsafe { vtable_method(device, 103) };
    // SAFETY: stream zero and divider one are valid.
    let hr = unsafe { set_frequency(device, 0, 1) };
    assert_eq!(hr, 0, "SetStreamSourceFreq failed: {hr:#010x}");
    let mut frequency = 0;
    // SAFETY: output is writable and stream zero is valid.
    let hr = unsafe { get_frequency(device, 0, &mut frequency) };
    assert_eq!(hr, 0, "GetStreamSourceFreq failed: {hr:#010x}");
    assert_eq!(frequency, 1);

    // SetIndices/GetIndices are slots 104 and 105.
    // SAFETY: device is live and index_buffer is a live u16 index buffer.
    let set_indices: SetIndices = unsafe { vtable_method(device, 104) };
    // SAFETY: same live device.
    let get_indices: GetIndices = unsafe { vtable_method(device, 105) };
    // SAFETY: index_buffer matches the required D3DFMT_INDEX16 format.
    let hr = unsafe { set_indices(device, index_buffer.as_ptr()) };
    assert_eq!(hr, 0, "SetIndices failed: {hr:#010x}");
    let mut actual_indices = ComPtr::null();
    // SAFETY: output receives the current index-buffer reference.
    let hr = unsafe { get_indices(device, actual_indices.as_mut_ptr()) };
    assert_eq!(hr, 0, "GetIndices failed: {hr:#010x}");
    assert_eq!(actual_indices.as_ptr(), index_buffer.as_ptr());

    // Drawing methods are slots 81, 82, and 84. The calls use valid in-frustum
    // positions and a single triangle. Drawing is not golden-compared here;
    // these are API/state round-trip smoke tests on a hidden 1x1 device.
    // SAFETY: device is live.
    let begin_scene: SceneMethod = unsafe { vtable_method(device, 41) };
    // SAFETY: same live device.
    let end_scene: SceneMethod = unsafe { vtable_method(device, 42) };
    // SAFETY: the device is outside a scene.
    let hr = unsafe { begin_scene(device) };
    assert_eq!(hr, 0, "BeginScene failed: {hr:#010x}");

    // SAFETY: stream zero has at least three vertices and one triangle is valid.
    let draw_primitive: DrawPrimitive = unsafe { vtable_method(device, 81) };
    // SAFETY: triangle-list primitive count one consumes vertices 0..3.
    let hr = unsafe { draw_primitive(device, D3DPT_TRIANGLELIST, 0, 1) };
    assert_eq!(hr, 0, "DrawPrimitive failed: {hr:#010x}");

    // SAFETY: indices 0,1,2 and the three-vertex stream describe one triangle.
    let draw_indexed: DrawIndexedPrimitive = unsafe { vtable_method(device, 82) };
    // SAFETY: ranges are within the buffers bound above.
    let hr = unsafe { draw_indexed(device, D3DPT_TRIANGLELIST, 0, 0, 3, 0, 1) };
    assert_eq!(hr, 0, "DrawIndexedPrimitive failed: {hr:#010x}");

    // SAFETY: index/vertex memory outlives the call and uses matching strides.
    let draw_indexed_up: DrawIndexedPrimitiveUp = unsafe { vtable_method(device, 84) };
    let vertices = positions();
    // SAFETY: three u16 indices and three stride-12 XYZ vertices describe one triangle.
    let hr = unsafe {
        draw_indexed_up(
            device,
            D3DPT_TRIANGLELIST,
            0,
            3,
            1,
            indices.as_ptr().cast(),
            D3DFMT_INDEX16,
            vertices.as_ptr().cast(),
            VERTEX_STRIDE,
        )
    };
    assert_eq!(hr, 0, "DrawIndexedPrimitiveUP failed: {hr:#010x}");

    // SAFETY: BeginScene succeeded above, so EndScene closes that scene.
    let hr = unsafe { end_scene(device) };
    assert_eq!(hr, 0, "EndScene failed: {hr:#010x}");
}

#[test]
fn d3d9_process_vertices_and_vertex_declaration_device() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("ProcessVertices test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SAFETY: source and destination are both software-processing buffers as
    // required by ProcessVertices. The destination uses transformed XYZRHW FVF.
    let (hr, source) = unsafe { create_position_buffer(device, 3, D3DUSAGE_SOFTWAREPROCESSING) };
    assert_eq!(hr, 0, "source CreateVertexBuffer failed: {hr:#010x}");
    // SAFETY: device is live and 48 bytes hold three XYZRHW vertices.
    let (hr, destination) = unsafe {
        create_vertex_buffer(
            device,
            48,
            D3DUSAGE_SOFTWAREPROCESSING,
            D3DFVF_XYZRHW,
            D3DPOOL_SYSTEMMEM,
        )
    };
    assert_eq!(hr, 0, "destination CreateVertexBuffer failed: {hr:#010x}");
    assert!(!destination.is_null());

    // SAFETY: source has three stride-12 XYZ positions.
    unsafe { set_position_stream(device, source.as_ptr()) };

    // ProcessVertices is device slot 85. A null declaration selects the output
    // buffer's FVF for fixed-function processing, as documented for pre-3.0 shaders.
    // SAFETY: device is live.
    let process_vertices: ProcessVertices = unsafe { vtable_method(device, 85) };
    // SAFETY: all buffers/ranges are valid and the null declaration is documented.
    let hr = unsafe { process_vertices(device, 0, 0, 3, destination.as_ptr(), ptr::null_mut(), 0) };
    assert_eq!(hr, 0, "ProcessVertices failed: {hr:#010x}");

    // Create one declaration independently and verify its device ownership.
    let elements = [
        VertexElement {
            stream: 0,
            offset: 0,
            element_type: D3DDECLTYPE_FLOAT3,
            method: D3DDECLMETHOD_DEFAULT,
            usage: D3DDECLUSAGE_POSITION,
            usage_index: 0,
        },
        VertexElement::END,
    ];
    // SAFETY: elements ends with VertexElement::END.
    let (hr, declaration) = unsafe { create_vertex_declaration(device, elements.as_ptr()) };
    assert_eq!(hr, 0, "CreateVertexDeclaration failed: {hr:#010x}");
    assert!(!declaration.is_null());

    // IDirect3DVertexDeclaration9::GetDevice is slot 3.
    // SAFETY: declaration is live and output receives one device reference.
    let get_device: ObjectGetDevice = unsafe { vtable_method(declaration.as_ptr(), 3) };
    let mut parent = ComPtr::null();
    // SAFETY: output is a valid COM interface location.
    let hr = unsafe { get_device(declaration.as_ptr(), parent.as_mut_ptr()) };
    assert_eq!(
        hr, 0,
        "IDirect3DVertexDeclaration9::GetDevice failed: {hr:#010x}"
    );
    assert_eq!(parent.as_ptr(), device);
}

#[test]
fn d3d9_rect_tri_patch_entry_points_and_delete() {
    assert_layouts();
    let Some(fixture) = fixture_or_skip("patch test") else {
        return;
    };
    let device = fixture.device.as_ptr();

    // SAFETY: 16 control points cover a cubic 4x4 rect patch and a 10-point
    // cubic triangular Bezier patch.
    let (hr, vertex_buffer) =
        unsafe { create_position_buffer(device, 16, D3DUSAGE_SOFTWAREPROCESSING) };
    assert_eq!(hr, 0, "CreateVertexBuffer failed: {hr:#010x}");
    // SAFETY: stream zero uses those positions.
    unsafe { set_position_stream(device, vertex_buffer.as_ptr()) };

    // SAFETY: the device is outside a scene.
    let begin_scene: SceneMethod = unsafe { vtable_method(device, 41) };
    // SAFETY: same live device.
    let end_scene: SceneMethod = unsafe { vtable_method(device, 42) };
    // SAFETY: device is live.
    let hr = unsafe { begin_scene(device) };
    assert_eq!(hr, 0, "BeginScene failed: {hr:#010x}");

    // DrawRectPatch is slot 115. Use a cached nonzero handle and valid cubic
    // Bezier control-grid description. Current drivers may decline RT patches.
    // SAFETY: device is live.
    let draw_rect_patch: DrawRectPatch = unsafe { vtable_method(device, 115) };
    let rect_segments = [1.0_f32; 4];
    let rect_info = RectPatchInfo {
        start_vertex_offset_width: 0,
        start_vertex_offset_height: 0,
        width: 4,
        height: 4,
        stride: 4,
        basis: D3DBASIS_BEZIER,
        degree: D3DDEGREE_CUBIC,
    };
    // SAFETY: segment and patch-info structures are valid for the bound stream.
    let rect_hr = unsafe { draw_rect_patch(device, 1, rect_segments.as_ptr(), &rect_info) };
    assert!(
        rect_hr == 0 || rect_hr == D3DERR_INVALIDCALL || rect_hr == D3DERR_NOTAVAILABLE,
        "DrawRectPatch returned unexpected HRESULT {rect_hr:#010x}"
    );

    // DrawTriPatch is slot 116 with ten cubic triangular Bezier control points.
    // SAFETY: device is live.
    let draw_tri_patch: DrawTriPatch = unsafe { vtable_method(device, 116) };
    let tri_segments = [1.0_f32; 3];
    let tri_info = TriPatchInfo {
        start_vertex_offset: 0,
        num_vertices: 10,
        basis: D3DBASIS_BEZIER,
        degree: D3DDEGREE_CUBIC,
    };
    // SAFETY: the first ten stream vertices form the declared control-point set.
    let tri_hr = unsafe { draw_tri_patch(device, 2, tri_segments.as_ptr(), &tri_info) };
    assert!(
        tri_hr == 0 || tri_hr == D3DERR_INVALIDCALL || tri_hr == D3DERR_NOTAVAILABLE,
        "DrawTriPatch returned unexpected HRESULT {tri_hr:#010x}"
    );

    // DeletePatch is slot 117. If caching failed this is a documented negative
    // path; if it succeeded the patch handle is removed.
    // SAFETY: device is live and handle one names the rect patch attempted above.
    let delete_patch: DeletePatch = unsafe { vtable_method(device, 117) };
    // SAFETY: same live device.
    let delete_hr = unsafe { delete_patch(device, 1) };
    assert!(
        delete_hr == 0 || delete_hr == D3DERR_INVALIDCALL,
        "DeletePatch returned unexpected HRESULT {delete_hr:#010x}"
    );

    // SAFETY: BeginScene succeeded above, so EndScene closes that scene.
    let hr = unsafe { end_scene(device) };
    assert_eq!(hr, 0, "EndScene failed: {hr:#010x}");
}
