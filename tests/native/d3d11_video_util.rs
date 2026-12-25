//! Shared Direct3D 11 video native-test setup.

#![cfg(windows)]
#![allow(dead_code)]

use std::mem::zeroed;

use super::d3d11_util::{Com, create_device_type_flags, create_texture2d, texture2d_desc};
use winapi::shared::dxgiformat::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_NV12};
use winapi::shared::dxgitype::DXGI_RATIONAL;
use winapi::shared::winerror::S_OK;
use winapi::um::d3d11::{
    D3D11_USAGE_DEFAULT, D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE, D3D11_VIDEO_PROCESSOR_CONTENT_DESC,
    D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC, D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC,
    D3D11_VIDEO_USAGE_PLAYBACK_NORMAL, D3D11_VPIV_DIMENSION_TEXTURE2D,
    D3D11_VPOV_DIMENSION_TEXTURE2D, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
    ID3D11VideoContext, ID3D11VideoDevice, ID3D11VideoProcessor, ID3D11VideoProcessorEnumerator,
    ID3D11VideoProcessorInputView, ID3D11VideoProcessorOutputView,
};

pub fn create_video_device() -> Option<(
    Com<ID3D11Device>,
    Com<ID3D11DeviceContext>,
    Com<ID3D11VideoDevice>,
    Com<ID3D11VideoContext>,
)> {
    // Video devices are commonly absent from WARP but present on hardware. Try hardware
    // first so the integration test exercises the real implementation when one exists.
    for driver_type in [1, 5] {
        let Some((device, context)) = create_device_type_flags(driver_type, 0) else {
            continue;
        };
        let video_device = unsafe { device.query::<ID3D11VideoDevice>() };
        let video_context = unsafe { context.query::<ID3D11VideoContext>() };
        if let (Some(video_device), Some(video_context)) = (video_device, video_context) {
            return Some((device, context, video_device, video_context));
        }
    }
    None
}

pub fn content_desc() -> D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
    let rate = DXGI_RATIONAL {
        Numerator: 30,
        Denominator: 1,
    };
    D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
        InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
        InputFrameRate: rate,
        InputWidth: 64,
        InputHeight: 64,
        OutputFrameRate: rate,
        OutputWidth: 64,
        OutputHeight: 64,
        Usage: D3D11_VIDEO_USAGE_PLAYBACK_NORMAL,
    }
}

pub fn create_processor(
    video_device: *mut ID3D11VideoDevice,
) -> Option<(
    Com<ID3D11VideoProcessorEnumerator>,
    Com<ID3D11VideoProcessor>,
)> {
    let desc = content_desc();
    let mut enumerator = Com::null();
    let hr =
        unsafe { (*video_device).CreateVideoProcessorEnumerator(&desc, enumerator.as_mut_ptr()) };
    if hr != S_OK || enumerator.is_null() {
        return None;
    }
    let mut processor = Com::null();
    let hr =
        unsafe { (*video_device).CreateVideoProcessor(enumerator.0, 0, processor.as_mut_ptr()) };
    (hr == S_OK && !processor.is_null()).then_some((enumerator, processor))
}

pub fn video_texture(device: *mut ID3D11Device, format: u32) -> Option<Com<ID3D11Texture2D>> {
    let mut desc = texture2d_desc(64, 64, 0);
    desc.Format = format;
    desc.Usage = D3D11_USAGE_DEFAULT;
    create_texture2d(device, &desc)
}

pub fn input_video_texture(device: *mut ID3D11Device) -> Option<Com<ID3D11Texture2D>> {
    video_texture(device, DXGI_FORMAT_NV12)
}

pub fn output_video_texture(device: *mut ID3D11Device) -> Option<Com<ID3D11Texture2D>> {
    video_texture(device, DXGI_FORMAT_B8G8R8A8_UNORM)
}

pub fn input_view_desc() -> D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
    let mut desc: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC = unsafe { zeroed() };
    desc.ViewDimension = D3D11_VPIV_DIMENSION_TEXTURE2D;
    desc.Texture2D.MipSlice = 0;
    desc.Texture2D.ArraySlice = 0;
    desc
}

pub fn output_view_desc() -> D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
    let mut desc: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC = unsafe { zeroed() };
    desc.ViewDimension = D3D11_VPOV_DIMENSION_TEXTURE2D;
    unsafe {
        desc.u.Texture2D_mut().MipSlice = 0;
    }
    desc
}

pub fn create_input_view(
    video_device: *mut ID3D11VideoDevice,
    texture: *mut ID3D11Texture2D,
    enumerator: *mut ID3D11VideoProcessorEnumerator,
) -> Option<Com<ID3D11VideoProcessorInputView>> {
    let desc = input_view_desc();
    let mut view = Com::null();
    let hr = unsafe {
        (*video_device).CreateVideoProcessorInputView(
            texture.cast(),
            enumerator,
            &desc,
            view.as_mut_ptr(),
        )
    };
    (hr == S_OK && !view.is_null()).then_some(view)
}

pub fn create_output_view(
    video_device: *mut ID3D11VideoDevice,
    texture: *mut ID3D11Texture2D,
    enumerator: *mut ID3D11VideoProcessorEnumerator,
) -> Option<Com<ID3D11VideoProcessorOutputView>> {
    let desc = output_view_desc();
    let mut view = Com::null();
    let hr = unsafe {
        (*video_device).CreateVideoProcessorOutputView(
            texture.cast(),
            enumerator,
            &desc,
            view.as_mut_ptr(),
        )
    };
    (hr == S_OK && !view.is_null()).then_some(view)
}

pub fn create_decoder(
    video_device: *mut ID3D11VideoDevice,
) -> Option<(
    winapi::shared::guiddef::GUID,
    winapi::um::d3d11::D3D11_VIDEO_DECODER_CONFIG,
    Com<winapi::um::d3d11::ID3D11VideoDecoder>,
)> {
    use winapi::um::d3d11::{
        D3D11_VIDEO_DECODER_CONFIG, D3D11_VIDEO_DECODER_DESC, ID3D11VideoDecoder,
    };
    unsafe {
        let mut profile = zeroed();
        if (*video_device).GetVideoDecoderProfile(0, &mut profile) != S_OK {
            return None;
        }
        let desc = D3D11_VIDEO_DECODER_DESC {
            Guid: profile,
            SampleWidth: 64,
            SampleHeight: 64,
            OutputFormat: DXGI_FORMAT_NV12,
        };
        let mut count = 0;
        if (*video_device).GetVideoDecoderConfigCount(&desc, &mut count) != S_OK || count == 0 {
            return None;
        }
        let mut config: D3D11_VIDEO_DECODER_CONFIG = zeroed();
        if (*video_device).GetVideoDecoderConfig(&desc, 0, &mut config) != S_OK {
            return None;
        }
        let mut decoder = Com::<ID3D11VideoDecoder>::null();
        let hr = (*video_device).CreateVideoDecoder(&desc, &config, decoder.as_mut_ptr());
        (hr == S_OK && !decoder.is_null()).then_some((profile, config, decoder))
    }
}
