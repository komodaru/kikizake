//! Native Direct3D 11.1 device-context and device-state API coverage.

#![cfg(windows)]

mod native {
    pub mod d3d11_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d3d11_util::{
    Com, buffer_desc, create_buffer, create_device, release_unknown, render_texture,
    staging_texture, wide,
};
use winapi::Interface;
use winapi::ctypes::c_void;
use winapi::shared::winerror::S_OK;
use winapi::um::d3d11::*;
use winapi::um::d3d11_1::*;
use winapi::um::d3dcommon::D3D_FEATURE_LEVEL_11_0;
use winapi::um::unknwnbase::IUnknown;

fn release_buffers(buffers: &[*mut ID3D11Buffer]) {
    for &buffer in buffers {
        unsafe { release_unknown(buffer.cast()) };
    }
}

macro_rules! constant_buffers1 {
    ($context:expr, $set:ident, $get:ident, $buffer:expr) => {{
        let first = [0u32];
        let count = [16u32];
        let input = [$buffer.0];
        (*$context.0).$set(0, 1, input.as_ptr(), first.as_ptr(), count.as_ptr());
        let mut output = [ptr::null_mut::<ID3D11Buffer>()];
        let mut got_first = [u32::MAX];
        let mut got_count = [0u32];
        (*$context.0).$get(
            0,
            1,
            output.as_mut_ptr(),
            got_first.as_mut_ptr(),
            got_count.as_mut_ptr(),
        );
        assert!(!output[0].is_null());
        assert_eq!(got_first[0], 0);
        assert_eq!(got_count[0], 16);
        release_buffers(&output);
        (*$context.0).$set(
            0,
            1,
            [ptr::null_mut::<ID3D11Buffer>()].as_ptr(),
            ptr::null(),
            ptr::null(),
        );
    }};
}

#[test]
fn d3d11_device1_blend_state_context_state_and_annotation() {
    let Some((device, context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    let Some(device1) = (unsafe { device.query::<ID3D11Device1>() }) else {
        native::d3d11_util::skip("Direct3D 11.1 is unavailable");
        return;
    };
    unsafe {
        let mut context1 = Com::<ID3D11DeviceContext1>::null();
        (*device1.0).GetImmediateContext1(context1.as_mut_ptr());
        assert!(!context1.is_null());

        let mut deferred = Com::<ID3D11DeviceContext1>::null();
        assert_eq!(
            (*device1.0).CreateDeferredContext1(0, deferred.as_mut_ptr()),
            S_OK
        );
        assert!(!deferred.is_null());

        let mut blend_desc: D3D11_BLEND_DESC1 = zeroed();
        blend_desc.RenderTarget[0].RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_ALL as u8;
        blend_desc.RenderTarget[0].SrcBlend = D3D11_BLEND_ONE;
        blend_desc.RenderTarget[0].DestBlend = D3D11_BLEND_ZERO;
        blend_desc.RenderTarget[0].BlendOp = D3D11_BLEND_OP_ADD;
        blend_desc.RenderTarget[0].SrcBlendAlpha = D3D11_BLEND_ONE;
        blend_desc.RenderTarget[0].DestBlendAlpha = D3D11_BLEND_ZERO;
        blend_desc.RenderTarget[0].BlendOpAlpha = D3D11_BLEND_OP_ADD;
        let mut blend = Com::<ID3D11BlendState1>::null();
        assert_eq!(
            (*device1.0).CreateBlendState(&blend_desc, blend.as_mut_ptr()),
            S_OK
        );
        let mut got_blend: D3D11_BLEND_DESC1 = zeroed();
        (*blend.0).GetDesc1(&mut got_blend);
        assert_eq!(
            got_blend.RenderTarget[0].RenderTargetWriteMask,
            D3D11_COLOR_WRITE_ENABLE_ALL as u8
        );

        let levels = [D3D_FEATURE_LEVEL_11_0];
        let mut chosen = 0;
        let mut state = Com::<ID3DDeviceContextState>::null();
        let hr = (*device1.0).CreateDeviceContextState(
            0,
            levels.as_ptr(),
            levels.len() as u32,
            D3D11_SDK_VERSION,
            &ID3D11Device1::uuidof(),
            &mut chosen,
            state.as_mut_ptr(),
        );
        assert_eq!(hr, S_OK);
        assert!(!state.is_null());
        let mut previous = Com::<ID3DDeviceContextState>::null();
        (*context1.0).SwapDeviceContextState(state.0, previous.as_mut_ptr());
        assert!(!previous.is_null());
        (*context1.0).SwapDeviceContextState(previous.0, ptr::null_mut());

        let name = wide("kikizake-no-such-shared-resource");
        let mut opened: *mut c_void = ptr::null_mut();
        let open_hr = (*device1.0).OpenSharedResourceByName(
            name.as_ptr(),
            0,
            &IUnknown::uuidof(),
            &mut opened,
        );
        assert!(open_hr < 0);
        if !opened.is_null() {
            release_unknown(opened);
        }

        if let Some(annotation) = context.query::<ID3DUserDefinedAnnotation>() {
            let label = wide("kikizake annotation");
            let _enabled = (*annotation.0).GetStatus();
            let begin = (*annotation.0).BeginEvent(label.as_ptr());
            let end = (*annotation.0).EndEvent();
            assert_eq!(end, begin);
            (*annotation.0).SetMarker(label.as_ptr());
        }
    }
}

#[test]
fn d3d11_context1_copy_update_clear_discard_and_constant_buffers() {
    let Some((device, _context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    let Some(device1) = (unsafe { device.query::<ID3D11Device1>() }) else {
        native::d3d11_util::skip("Direct3D 11.1 is unavailable");
        return;
    };
    unsafe {
        let mut context1 = Com::<ID3D11DeviceContext1>::null();
        (*device1.0).GetImmediateContext1(context1.as_mut_ptr());
        assert!(!context1.is_null());

        let Some(buffer) = create_buffer(device.0, &buffer_desc(256, D3D11_BIND_CONSTANT_BUFFER))
        else {
            return;
        };
        constant_buffers1!(
            context1,
            VSSetConstantBuffers1,
            VSGetConstantBuffers1,
            buffer
        );
        constant_buffers1!(
            context1,
            HSSetConstantBuffers1,
            HSGetConstantBuffers1,
            buffer
        );
        constant_buffers1!(
            context1,
            DSSetConstantBuffers1,
            DSGetConstantBuffers1,
            buffer
        );
        constant_buffers1!(
            context1,
            GSSetConstantBuffers1,
            GSGetConstantBuffers1,
            buffer
        );
        constant_buffers1!(
            context1,
            PSSetConstantBuffers1,
            PSGetConstantBuffers1,
            buffer
        );
        constant_buffers1!(
            context1,
            CSSetConstantBuffers1,
            CSGetConstantBuffers1,
            buffer
        );

        let Some(dst) = render_texture(device.0) else {
            return;
        };
        let Some(src) = staging_texture(device.0) else {
            return;
        };
        let pixels = [0xff11aa33u32; 16];
        let update_box = D3D11_BOX {
            left: 0,
            top: 0,
            front: 0,
            right: 4,
            bottom: 4,
            back: 1,
        };
        (*context1.0).UpdateSubresource1(
            dst.cast(),
            0,
            &update_box,
            pixels.as_ptr() as *mut c_void,
            16,
            64,
            D3D11_COPY_DISCARD,
        );
        (*context1.0).CopySubresourceRegion1(
            src.cast(),
            0,
            0,
            0,
            0,
            dst.cast(),
            0,
            ptr::null(),
            D3D11_COPY_NO_OVERWRITE,
        );

        let mut rtv = Com::<ID3D11RenderTargetView>::null();
        assert_eq!(
            (*device.0).CreateRenderTargetView(dst.cast(), ptr::null(), rtv.as_mut_ptr()),
            S_OK
        );
        let color = [0.25f32, 0.5, 0.75, 1.0];
        (*context1.0).ClearView(rtv.cast(), color, ptr::null(), 0);
        (*context1.0).DiscardView(rtv.cast());
        let rect = D3D11_RECT {
            left: 0,
            top: 0,
            right: 4,
            bottom: 4,
        };
        (*context1.0).DiscardView1(rtv.cast(), &rect, 1);
        (*context1.0).DiscardResource(dst.cast());
    }
}
