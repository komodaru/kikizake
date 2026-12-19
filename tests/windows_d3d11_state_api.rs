//! D3D11 immediate-context output-merger and rasterizer state APIs on WARP.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can
//! skip this integration test. Signatures and vtable slots follow d3d11.h.

#![cfg(windows)]

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u8]) -> Option<Self> {
        // SAFETY: `name` is a nul-terminated DLL name.
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: this module is live and `name` is a nul-terminated export name.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this handle was returned by LoadLibraryA and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

struct ComPtr(*mut c_void);

impl ComPtr {
    fn null() -> Self {
        Self(ptr::null_mut())
    }

    fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }

    fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this is an owned COM interface pointer; IUnknown::Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;

// D3D11CreateDevice from d3d11.h.
type D3d11CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    i32,
    *mut c_void,
    u32,
    *const u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut u32,
    *mut *mut c_void,
) -> i32;

// D3D11_VIEWPORT and D3D11_RECT (the latter aliases Win32 RECT) layouts from d3d11.h.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct D3d11Viewport {
    top_left_x: f32,
    top_left_y: f32,
    width: f32,
    height: f32,
    min_depth: f32,
    max_depth: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct D3d11Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

// ID3D11DeviceContext state methods from d3d11.h. The first parameter is
// `This`; interface pointers are represented as opaque pointers here.
type OmSetBlendState = unsafe extern "system" fn(*mut c_void, *mut c_void, *const f32, u32);
type OmGetBlendState = unsafe extern "system" fn(*mut c_void, *mut *mut c_void, *mut f32, *mut u32);
type OmSetDepthStencilState = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);
type OmGetDepthStencilState = unsafe extern "system" fn(*mut c_void, *mut *mut c_void, *mut u32);
type RsSetState = unsafe extern "system" fn(*mut c_void, *mut c_void);
type RsGetState = unsafe extern "system" fn(*mut c_void, *mut *mut c_void);
type OmSetRenderTargets =
    unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void, *mut c_void);
type OmGetRenderTargets =
    unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void, *mut *mut c_void);
type OmSetRenderTargetsAndUnorderedAccessViews = unsafe extern "system" fn(
    *mut c_void,
    u32,
    *const *mut c_void,
    *mut c_void,
    u32,
    u32,
    *const *mut c_void,
    *const u32,
);
type OmGetRenderTargetsAndUnorderedAccessViews = unsafe extern "system" fn(
    *mut c_void,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
    u32,
    u32,
    *mut *mut c_void,
);
type SoSetTargets = unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void, *const u32);
type SoGetTargets = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void);
type CsSetUnorderedAccessViews =
    unsafe extern "system" fn(*mut c_void, u32, u32, *const *mut c_void, *const u32);
type CsGetUnorderedAccessViews = unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void);
type RsSetViewports = unsafe extern "system" fn(*mut c_void, u32, *const D3d11Viewport);
type RsGetViewports = unsafe extern "system" fn(*mut c_void, *mut u32, *mut D3d11Viewport);
type RsSetScissorRects = unsafe extern "system" fn(*mut c_void, u32, *const D3d11Rect);
type RsGetScissorRects = unsafe extern "system" fn(*mut c_void, *mut u32, *mut D3d11Rect);
type SetPredication = unsafe extern "system" fn(*mut c_void, *mut c_void, i32);
type GetPredication = unsafe extern "system" fn(*mut c_void, *mut *mut c_void, *mut i32);

#[test]
fn d3d11_warp_immediate_context_null_state_set_get_apis() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    // SAFETY: the export is D3D11CreateDevice with the signature declared in d3d11.h.
    let create_device: D3d11CreateDevice = unsafe { transmute(create_device) };

    let mut device = ComPtr::null();
    let mut context = ComPtr::null();
    let mut feature_level = 0;
    // SAFETY: parameters match D3D11CreateDevice; a null adapter and WARP
    // driver type select software rendering and request the immediate context.
    let hr = unsafe {
        create_device(
            ptr::null_mut(),
            D3D_DRIVER_TYPE_WARP,
            ptr::null_mut(),
            0,
            ptr::null(),
            0,
            D3D11_SDK_VERSION,
            device.as_mut_ptr(),
            &mut feature_level,
            context.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "D3D11CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(
        !device.is_null(),
        "D3D11CreateDevice returned a null device"
    );
    assert!(
        !context.is_null(),
        "D3D11CreateDevice returned a null immediate context"
    );
    assert_ne!(
        feature_level, 0,
        "D3D11CreateDevice returned no feature level"
    );

    let context_vtable = unsafe { *(context.as_ptr() as *mut *const *const c_void) };
    // ID3D11DeviceContext slots in d3d11.h:
    // SetPredication=30, OMSetRenderTargets=33,
    // OMSetRenderTargetsAndUnorderedAccessViews=34, OMSetBlendState=35,
    // OMSetDepthStencilState=36, RSSetState=43, RSSetViewports=44,
    // SOSetTargets=37, RSSetScissorRects=45, CSSetUnorderedAccessViews=68;
    // GetPredication=86, OMGetRenderTargets=89,
    // OMGetRenderTargetsAndUnorderedAccessViews=90, OMGetBlendState=91,
    // OMGetDepthStencilState=92, SOGetTargets=93, RSGetState=94,
    // RSGetViewports=95, RSGetScissorRects=96,
    // CSGetUnorderedAccessViews=106.
    let set_predication: SetPredication = unsafe { transmute(*context_vtable.add(30)) };
    let om_set_render_targets: OmSetRenderTargets = unsafe { transmute(*context_vtable.add(33)) };
    let om_set_render_targets_and_unordered_access_views: OmSetRenderTargetsAndUnorderedAccessViews =
        unsafe { transmute(*context_vtable.add(34)) };
    let om_set_blend_state: OmSetBlendState = unsafe { transmute(*context_vtable.add(35)) };
    let om_set_depth_stencil_state: OmSetDepthStencilState =
        unsafe { transmute(*context_vtable.add(36)) };
    let rs_set_state: RsSetState = unsafe { transmute(*context_vtable.add(43)) };
    let rs_set_viewports: RsSetViewports = unsafe { transmute(*context_vtable.add(44)) };
    let rs_set_scissor_rects: RsSetScissorRects = unsafe { transmute(*context_vtable.add(45)) };
    let so_set_targets: SoSetTargets = unsafe { transmute(*context_vtable.add(37)) };
    let cs_set_unordered_access_views: CsSetUnorderedAccessViews =
        unsafe { transmute(*context_vtable.add(68)) };
    let get_predication: GetPredication = unsafe { transmute(*context_vtable.add(86)) };
    let om_get_render_targets: OmGetRenderTargets = unsafe { transmute(*context_vtable.add(89)) };
    let om_get_render_targets_and_unordered_access_views: OmGetRenderTargetsAndUnorderedAccessViews =
        unsafe { transmute(*context_vtable.add(90)) };
    let so_get_targets: SoGetTargets = unsafe { transmute(*context_vtable.add(93)) };
    let om_get_blend_state: OmGetBlendState = unsafe { transmute(*context_vtable.add(91)) };
    let om_get_depth_stencil_state: OmGetDepthStencilState =
        unsafe { transmute(*context_vtable.add(92)) };
    let rs_get_state: RsGetState = unsafe { transmute(*context_vtable.add(94)) };
    let rs_get_viewports: RsGetViewports = unsafe { transmute(*context_vtable.add(95)) };
    let rs_get_scissor_rects: RsGetScissorRects = unsafe { transmute(*context_vtable.add(96)) };
    let cs_get_unordered_access_views: CsGetUnorderedAccessViews =
        unsafe { transmute(*context_vtable.add(106)) };

    // These documented blend-factor components are within [0, 1]. Blend
    // factor and sample mask are context values, separate from the state object.
    const BLEND_FACTOR: [f32; 4] = [0.25, 0.5, 0.75, 1.0];
    const SAMPLE_MASK: u32 = 0xa5a5_5a5a;
    // SAFETY: `context` is the live immediate context; null selects the
    // documented default blend state and the factor/mask are valid values.
    unsafe {
        om_set_blend_state(
            context.as_ptr(),
            ptr::null_mut(),
            BLEND_FACTOR.as_ptr(),
            SAMPLE_MASK,
        );
    }
    let mut blend_state = ComPtr::null();
    let mut blend_factor = [f32::NAN; 4];
    let mut sample_mask = 0;
    // SAFETY: all output pointers are writable and match OMGetBlendState's ABI.
    unsafe {
        om_get_blend_state(
            context.as_ptr(),
            blend_state.as_mut_ptr(),
            blend_factor.as_mut_ptr(),
            &mut sample_mask,
        );
    }
    assert!(
        blend_state.is_null(),
        "OMGetBlendState did not return the null state"
    );
    assert_eq!(
        blend_factor, BLEND_FACTOR,
        "OMGetBlendState did not return the set blend factor"
    );
    assert_eq!(
        sample_mask, SAMPLE_MASK,
        "OMGetBlendState did not return the set sample mask"
    );

    const STENCIL_REF: u32 = 0x5a;
    // SAFETY: `context` is live; null selects the documented default depth/
    // stencil state, and StencilRef is a valid UINT reference value.
    unsafe {
        om_set_depth_stencil_state(context.as_ptr(), ptr::null_mut(), STENCIL_REF);
    }
    let mut depth_stencil_state = ComPtr::null();
    let mut stencil_ref = u32::MAX;
    // SAFETY: output arguments match OMGetDepthStencilState's d3d11.h signature.
    unsafe {
        om_get_depth_stencil_state(
            context.as_ptr(),
            depth_stencil_state.as_mut_ptr(),
            &mut stencil_ref,
        );
    }
    assert!(
        depth_stencil_state.is_null(),
        "OMGetDepthStencilState did not return the null state"
    );
    assert_eq!(
        stencil_ref, STENCIL_REF,
        "OMGetDepthStencilState did not return the set stencil reference"
    );

    // SAFETY: `context` is live and null selects the documented default
    // rasterizer state.
    unsafe {
        rs_set_state(context.as_ptr(), ptr::null_mut());
    }
    let mut rasterizer_state = ComPtr::null();
    // SAFETY: output argument matches RSGetState's d3d11.h signature.
    unsafe {
        rs_get_state(context.as_ptr(), rasterizer_state.as_mut_ptr());
    }
    assert!(
        rasterizer_state.is_null(),
        "RSGetState did not return the null state"
    );

    // d3d11.h uses WINBOOL (32-bit BOOL) for PredicateValue, so FALSE is zero.
    // SAFETY: `context` is live; a null predicate disables predication.
    unsafe {
        set_predication(context.as_ptr(), ptr::null_mut(), 0);
    }
    let mut predicate = ComPtr::null();
    let mut predicate_value = i32::MIN;
    // SAFETY: both output pointers are writable and match GetPredication's ABI.
    unsafe {
        get_predication(
            context.as_ptr(),
            predicate.as_mut_ptr(),
            &mut predicate_value,
        );
    }
    // GetPredication AddRefs a non-null returned interface. Release any
    // unexpected output before making assertions about the null predicate.
    let predicate_is_null = predicate.is_null();
    drop(predicate);
    assert!(
        predicate_is_null,
        "GetPredication did not return the null predicate"
    );
    assert_eq!(predicate_value, 0, "GetPredication did not return FALSE");

    // d3d11.h declares an RTV array pointer and a separate DSV pointer.
    // With NumViews=0, no RTV output array is requested or needed.
    // SAFETY: `context` is live; the documented zero-view call accepts a null
    // RTV array, and a null DSV unbinds the depth-stencil target.
    unsafe {
        om_set_render_targets(context.as_ptr(), 0, ptr::null(), ptr::null_mut());
    }
    let mut depth_stencil_view = ComPtr::null();
    // SAFETY: NumViews=0 makes a null RTV output array valid; the DSV output
    // pointer is writable and has OMGetRenderTargets' documented type.
    unsafe {
        om_get_render_targets(
            context.as_ptr(),
            0,
            ptr::null_mut(),
            depth_stencil_view.as_mut_ptr(),
        );
    }
    // OMGetRenderTargets AddRefs any returned DSV. Release an unexpected
    // reference before asserting that the output is null.
    let depth_stencil_view_is_null = depth_stencil_view.is_null();
    drop(depth_stencil_view);
    assert!(
        depth_stencil_view_is_null,
        "OMGetRenderTargets returned a non-null depth-stencil view"
    );

    // d3d11.h allows NumRTVs and NumUAVs to be zero, with null arrays when
    // those counts are zero. UAVStartSlot=0 is valid and equals NumRTVs here.
    // SAFETY: all counts/slots are in range; zero counts make both null arrays
    // valid, and the null DSV unbinds the depth-stencil view.
    unsafe {
        om_set_render_targets_and_unordered_access_views(
            context.as_ptr(),
            0,
            ptr::null(),
            ptr::null_mut(),
            0,
            0,
            ptr::null(),
            ptr::null(),
        );
    }
    let mut combined_depth_stencil_view = ComPtr::null();
    // SAFETY: zero RTV/UAV counts permit null arrays; the DSV output pointer is
    // writable and matches OMGetRenderTargetsAndUnorderedAccessViews's ABI.
    unsafe {
        om_get_render_targets_and_unordered_access_views(
            context.as_ptr(),
            0,
            ptr::null_mut(),
            combined_depth_stencil_view.as_mut_ptr(),
            0,
            0,
            ptr::null_mut(),
        );
    }
    // The getter AddRefs a returned DSV; release any unexpected output first.
    let combined_depth_stencil_view_is_null = combined_depth_stencil_view.is_null();
    drop(combined_depth_stencil_view);
    assert!(
        combined_depth_stencil_view_is_null,
        "OMGetRenderTargetsAndUnorderedAccessViews returned a non-null DSV"
    );

    // d3d11.h/docs permit NumUAVs=0 with null view/count arrays; this call
    // therefore changes no compute-UAV slots.
    // SAFETY: StartSlot=0 and NumUAVs=0 are in range, so both arrays are unused.
    unsafe {
        cs_set_unordered_access_views(context.as_ptr(), 0, 0, ptr::null(), ptr::null());
    }
    // SAFETY: NumUAVs=0 makes the optional output array unused and nullable.
    unsafe {
        cs_get_unordered_access_views(context.as_ptr(), 0, 0, ptr::null_mut());
    }
    // Read one slot as well so any unexpected COM result is owned and released.
    let mut compute_uav = ComPtr::null();
    // SAFETY: slot 0 is valid and the output pointer can receive one interface.
    unsafe {
        cs_get_unordered_access_views(context.as_ptr(), 0, 1, compute_uav.as_mut_ptr());
    }
    let compute_uav_is_null = compute_uav.is_null();
    drop(compute_uav);
    assert!(
        compute_uav_is_null,
        "CSGetUnorderedAccessViews returned a non-null UAV for the untouched slot"
    );

    // The SOSetTargets documentation explicitly allows SOSetTargets(0, NULL,
    // NULL) and states that it unbinds all stream-output targets.
    // SAFETY: zero buffers makes both optional arrays unused and nullable.
    unsafe {
        so_set_targets(context.as_ptr(), 0, ptr::null(), ptr::null());
    }
    // SAFETY: NumBuffers=0 makes the optional output array unused and nullable.
    unsafe {
        so_get_targets(context.as_ptr(), 0, ptr::null_mut());
    }
    // Verify an output slot and RAII-release any unexpected returned buffer.
    let mut stream_output_target = ComPtr::null();
    // SAFETY: slot 0 is a valid stream-output target output.
    unsafe {
        so_get_targets(context.as_ptr(), 1, stream_output_target.as_mut_ptr());
    }
    let stream_output_target_is_null = stream_output_target.is_null();
    drop(stream_output_target);
    assert!(
        stream_output_target_is_null,
        "SOGetTargets returned a non-null buffer after SOSetTargets(0, NULL, NULL)"
    );

    const VIEWPORT: D3d11Viewport = D3d11Viewport {
        top_left_x: 0.0,
        top_left_y: 0.0,
        width: 320.0,
        height: 240.0,
        min_depth: 0.0,
        max_depth: 1.0,
    };
    // SAFETY: the single viewport follows D3D11_VIEWPORT's six-FLOAT layout
    // and contains finite dimensions/depth values in the documented range.
    unsafe {
        rs_set_viewports(context.as_ptr(), 1, &VIEWPORT);
    }
    let mut viewport_count = 1;
    let mut viewports = [VIEWPORT];
    // SAFETY: the count supplies one element of writable output storage.
    unsafe {
        rs_get_viewports(
            context.as_ptr(),
            &mut viewport_count,
            viewports.as_mut_ptr(),
        );
    }
    assert_eq!(viewport_count, 1, "RSGetViewports returned the wrong count");
    assert_eq!(
        viewports[0], VIEWPORT,
        "RSGetViewports changed the viewport fields"
    );

    const SCISSOR_RECT: D3d11Rect = D3d11Rect {
        left: 0,
        top: 0,
        right: 320,
        bottom: 240,
    };
    // SAFETY: the rectangle follows D3D11_RECT/RECT's four-LONG layout.
    unsafe {
        rs_set_scissor_rects(context.as_ptr(), 1, &SCISSOR_RECT);
    }
    let mut scissor_rect_count = 1;
    let mut scissor_rects = [SCISSOR_RECT];
    // SAFETY: the count supplies one element of writable output storage.
    unsafe {
        rs_get_scissor_rects(
            context.as_ptr(),
            &mut scissor_rect_count,
            scissor_rects.as_mut_ptr(),
        );
    }
    assert_eq!(
        scissor_rect_count, 1,
        "RSGetScissorRects returned the wrong count"
    );
    assert_eq!(
        scissor_rects[0], SCISSOR_RECT,
        "RSGetScissorRects changed the rectangle fields"
    );
}
