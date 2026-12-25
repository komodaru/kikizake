//! Native Direct3D 11 video-context API coverage.

#![cfg(windows)]

mod native {
    pub mod d3d11_util;
    pub mod d3d11_video_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d3d11_util::{Com, test_guid, vtable};
use native::d3d11_video_util::{
    create_decoder, create_input_view, create_output_view, create_processor, create_video_device,
    input_video_texture, output_video_texture,
};
use winapi::ctypes::c_void;
use winapi::shared::dxgiformat::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_NV12};
use winapi::shared::dxgitype::DXGI_RATIONAL;
use winapi::shared::guiddef::GUID;
use winapi::shared::windef::{RECT, SIZE};
use winapi::shared::winerror::S_OK;
use winapi::um::d3d11::*;
use winapi::um::d3d11_1::*;

const IID_ID3D11_VIDEO_CONTEXT2: GUID = GUID {
    Data1: 0xc4e7374c,
    Data2: 0x6243,
    Data3: 0x4d1b,
    Data4: [0xae, 0x87, 0x52, 0xb4, 0xf7, 0x40, 0xe2, 0x61],
};
const IID_ID3D11_VIDEO_CONTEXT3: GUID = GUID {
    Data1: 0xa9e2faa0,
    Data2: 0xcb39,
    Data3: 0x418f,
    Data4: [0xa0, 0xb7, 0xd8, 0xaa, 0xd4, 0xde, 0x67, 0x2e],
};
const IID_ID3D11_VIDEO_DEVICE2: GUID = GUID {
    Data1: 0x59c0cb01,
    Data2: 0x35f0,
    Data3: 0x4a70,
    Data4: [0x8f, 0x67, 0x87, 0x90, 0x5c, 0x90, 0x6a, 0x53],
};

fn rect() -> RECT {
    RECT {
        left: 0,
        top: 0,
        right: 64,
        bottom: 64,
    }
}

fn rational() -> DXGI_RATIONAL {
    DXGI_RATIONAL {
        Numerator: 1,
        Denominator: 1,
    }
}

#[test]
fn d3d11_video_processor_output_stream_state_and_blt() {
    let Some((device, _context, video_device, video_context)) = create_video_device() else {
        native::d3d11_util::skip("a Direct3D video device is unavailable");
        return;
    };
    let Some((enumerator, processor)) = create_processor(video_device.0) else {
        native::d3d11_util::skip("video processor creation is unavailable");
        return;
    };
    unsafe {
        let vp = processor.0;
        let vc = video_context.0;
        let target = rect();
        (*vc).VideoProcessorSetOutputTargetRect(vp, 1, &target);
        let color: D3D11_VIDEO_COLOR = zeroed();
        // winapi names the third parameter as a RECT pointer, but the ABI is the
        // documented D3D11_VIDEO_COLOR pointer; raw interface pointers have the same width.
        (*vc).VideoProcessorSetOutputBackgroundColor(vp, 0, (&raw const color).cast());
        let color_space: D3D11_VIDEO_PROCESSOR_COLOR_SPACE = zeroed();
        let _ = (*vc).VideoProcessorSetOutputColorSpace(vp, &color_space);
        (*vc).VideoProcessorSetOutputAlphaFillMode(
            vp,
            D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE_OPAQUE,
            0,
        );
        let size = SIZE { cx: 64, cy: 64 };
        (*vc).VideoProcessorSetOutputConstriction(vp, 1, size);
        (*vc).VideoProcessorSetOutputStereoMode(vp, 0);
        let extension_guid = test_guid();
        let mut extension_data = 0u32;
        let _set_extension_hr = (*vc).VideoProcessorSetOutputExtension(
            vp,
            &extension_guid,
            4,
            (&raw mut extension_data).cast(),
        );

        let mut enabled = 0;
        let mut got_rect = rect();
        (*vc).VideoProcessorGetOutputTargetRect(vp, &mut enabled, &mut got_rect);
        let mut ycbcr = 0;
        let mut got_color: D3D11_VIDEO_COLOR = zeroed();
        (*vc).VideoProcessorGetOutputBackgroundColor(vp, &mut ycbcr, &mut got_color);
        let mut got_space: D3D11_VIDEO_PROCESSOR_COLOR_SPACE = zeroed();
        (*vc).VideoProcessorGetOutputColorSpace(vp, &mut got_space);
        let mut fill_mode = 0;
        let mut fill_stream = 0;
        (*vc).VideoProcessorGetOutputAlphaFillMode(vp, &mut fill_mode, &mut fill_stream);
        let mut constriction_enabled = 0;
        let mut constriction_size = SIZE { cx: 0, cy: 0 };
        (*vc).VideoProcessorGetOutputConstriction(
            vp,
            &mut constriction_enabled,
            &mut constriction_size,
        );
        let mut stereo_enabled = 0;
        (*vc).VideoProcessorGetOutputStereoMode(vp, &mut stereo_enabled);
        let _get_extension_hr = (*vc).VideoProcessorGetOutputExtension(
            vp,
            &extension_guid,
            4,
            (&raw mut extension_data).cast(),
        );

        (*vc).VideoProcessorSetStreamFrameFormat(vp, 0, D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE);
        (*vc).VideoProcessorSetStreamColorSpace(vp, 0, &color_space);
        let rate = rational();
        (*vc).VideoProcessorSetStreamOutputRate(
            vp,
            0,
            D3D11_VIDEO_PROCESSOR_OUTPUT_RATE_NORMAL,
            0,
            &rate,
        );
        (*vc).VideoProcessorSetStreamSourceRect(vp, 0, 1, &target);
        (*vc).VideoProcessorSetStreamDestRect(vp, 0, 1, &target);
        (*vc).VideoProcessorSetStreamAlpha(vp, 0, 1, 1.0);
        let palette = [0xff00_0000u32, 0xffff_ffff];
        (*vc).VideoProcessorSetStreamPalette(vp, 0, palette.len() as u32, palette.as_ptr());
        (*vc).VideoProcessorSetStreamPixelAspectRatio(vp, 0, 1, &rate, &rate);
        (*vc).VideoProcessorSetStreamLumaKey(vp, 0, 0, 0.0, 1.0);
        (*vc).VideoProcessorSetStreamStereoFormat(
            vp,
            0,
            0,
            D3D11_VIDEO_PROCESSOR_STEREO_FORMAT_MONO,
            0,
            0,
            D3D11_VIDEO_PROCESSOR_STEREO_FLIP_NONE,
        );
        (*vc).VideoProcessorSetStreamAutoProcessingMode(vp, 0, 1);
        (*vc).VideoProcessorSetStreamFilter(vp, 0, D3D11_VIDEO_PROCESSOR_FILTER_BRIGHTNESS, 0, 0);
        let _stream_extension_hr = (*vc).VideoProcessorSetStreamExtension(
            vp,
            0,
            &extension_guid,
            4,
            (&raw mut extension_data).cast(),
        );

        let mut frame_format = 0;
        (*vc).VideoProcessorGetStreamFrameFormat(vp, 0, &mut frame_format);
        let mut stream_space: D3D11_VIDEO_PROCESSOR_COLOR_SPACE = zeroed();
        (*vc).VideoProcessorGetStreamColorSpace(vp, 0, &mut stream_space);
        let mut output_rate = 0;
        let mut repeat = 0;
        let mut custom_rate = rational();
        (*vc).VideoProcessorGetStreamOutputRate(
            vp,
            0,
            &mut output_rate,
            &mut repeat,
            &mut custom_rate,
        );
        let mut rect_enabled = 0;
        (*vc).VideoProcessorGetStreamSourceRect(vp, 0, &mut rect_enabled, &mut got_rect);
        (*vc).VideoProcessorGetStreamDestRect(vp, 0, &mut rect_enabled, &mut got_rect);
        let mut alpha_enabled = 0;
        let mut alpha = 0.0;
        (*vc).VideoProcessorGetStreamAlpha(vp, 0, &mut alpha_enabled, &mut alpha);
        let mut got_palette = [0u32; 2];
        (*vc).VideoProcessorGetStreamPalette(
            vp,
            0,
            got_palette.len() as u32,
            got_palette.as_mut_ptr(),
        );
        let mut aspect_enabled = 0;
        let mut source_aspect = rational();
        let mut dest_aspect = rational();
        (*vc).VideoProcessorGetStreamPixelAspectRatio(
            vp,
            0,
            &mut aspect_enabled,
            &mut source_aspect,
            &mut dest_aspect,
        );
        let mut luma_enabled = 0;
        let mut lower = 0.0;
        let mut upper = 0.0;
        (*vc).VideoProcessorGetStreamLumaKey(vp, 0, &mut luma_enabled, &mut lower, &mut upper);
        let mut stereo_stream_enabled = 0;
        let mut stereo_format = 0;
        let mut left0 = 0;
        let mut base0 = 0;
        let mut flip = 0;
        let mut mono_offset = 0;
        (*vc).VideoProcessorGetStreamStereoFormat(
            vp,
            0,
            &mut stereo_stream_enabled,
            &mut stereo_format,
            &mut left0,
            &mut base0,
            &mut flip,
            &mut mono_offset,
        );
        let mut auto_enabled = 0;
        (*vc).VideoProcessorGetStreamAutoProcessingMode(vp, 0, &mut auto_enabled);
        let mut filter_enabled = 0;
        let mut filter_level = 0;
        (*vc).VideoProcessorGetStreamFilter(
            vp,
            0,
            D3D11_VIDEO_PROCESSOR_FILTER_BRIGHTNESS,
            &mut filter_enabled,
            &mut filter_level,
        );
        let _get_stream_extension_hr = (*vc).VideoProcessorGetStreamExtension(
            vp,
            0,
            &extension_guid,
            4,
            (&raw mut extension_data).cast(),
        );
        let _rotation_set_hr = (*vc).VideoProcessorSetStreamRotation(
            vp,
            0,
            0,
            D3D11_VIDEO_PROCESSOR_ROTATION_IDENTITY,
        );
        let mut rotation_enabled = 0;
        let mut rotation = 0;
        let _rotation_get_hr =
            (*vc).VideoProcessorGetStreamRotation(vp, 0, &mut rotation_enabled, &mut rotation);

        if let (Some(input_texture), Some(output_texture)) = (
            input_video_texture(device.0),
            output_video_texture(device.0),
        ) {
            if let (Some(input), Some(output)) = (
                create_input_view(video_device.0, input_texture.0, enumerator.0),
                create_output_view(video_device.0, output_texture.0, enumerator.0),
            ) {
                let mut stream: D3D11_VIDEO_PROCESSOR_STREAM = zeroed();
                stream.Enable = 1;
                stream.pInputSurface = input.0;
                assert_eq!(
                    (*vc).VideoProcessorBlt(processor.0, output.0, 0, 1, &stream),
                    S_OK
                );
            }
        }
    }
}

#[test]
fn d3d11_video_decoder_crypto_and_authenticated_channel_context() {
    let Some((_device, _context, video_device, video_context)) = create_video_device() else {
        native::d3d11_util::skip("a Direct3D video device is unavailable");
        return;
    };
    unsafe {
        if let Some((_profile, _config, decoder)) = create_decoder(video_device.0) {
            let mut size = 0;
            let mut buffer = ptr::null_mut();
            let get_hr = (*video_context.0).GetDecoderBuffer(
                decoder.0,
                D3D11_VIDEO_DECODER_BUFFER_PICTURE_PARAMETERS,
                &mut size,
                &mut buffer,
            );
            if get_hr == S_OK {
                let _release_hr = (*video_context.0)
                    .ReleaseDecoderBuffer(decoder.0, D3D11_VIDEO_DECODER_BUFFER_PICTURE_PARAMETERS);
            }
            let _begin_hr =
                (*video_context.0).DecoderBeginFrame(decoder.0, ptr::null_mut(), 0, ptr::null());
            let mut submit_desc: D3D11_VIDEO_DECODER_BUFFER_DESC = zeroed();
            submit_desc.BufferType = D3D11_VIDEO_DECODER_BUFFER_PICTURE_PARAMETERS;
            let _submit_hr = (*video_context.0).SubmitDecoderBuffers(decoder.0, 1, &submit_desc);
            let extension: D3D11_VIDEO_DECODER_EXTENSION = zeroed();
            let _extension_hr = (*video_context.0).DecoderExtension(decoder.0, &extension);
            let _end_hr = (*video_context.0).DecoderEndFrame(decoder.0);
        }

        let mut crypto = Com::<ID3D11CryptoSession>::null();
        let crypto_hr = (*video_device.0).CreateCryptoSession(
            &D3D11_CRYPTO_TYPE_AES128_CTR,
            ptr::null(),
            ptr::null(),
            crypto.as_mut_ptr(),
        );
        if crypto_hr == S_OK && !crypto.is_null() {
            let mut data = [0u8; 64];
            let _negotiate_hr = (*video_context.0).NegotiateCryptoSessionKeyExchange(
                crypto.0,
                64,
                data.as_mut_ptr().cast(),
            );
            let _encrypt_hr = (*video_context.0).EncryptionBlt(
                crypto.0,
                ptr::null_mut(),
                ptr::null_mut(),
                0,
                ptr::null_mut(),
            );
            let mut block: D3D11_ENCRYPTED_BLOCK_INFO = zeroed();
            let _decrypt_hr = (*video_context.0).DecryptionBlt(
                crypto.0,
                ptr::null_mut(),
                ptr::null_mut(),
                &mut block,
                0,
                ptr::null(),
                0,
                ptr::null_mut(),
            );
            let _start_hr =
                (*video_context.0).StartSessionKeyRefresh(crypto.0, 64, data.as_mut_ptr().cast());
            let _finish_hr = (*video_context.0).FinishSessionKeyRefresh(crypto.0);
            let _key_hr =
                (*video_context.0).GetEncryptionBltKey(crypto.0, 64, data.as_mut_ptr().cast());
        }

        let mut channel = Com::<ID3D11AuthenticatedChannel>::null();
        let channel_hr = (*video_device.0)
            .CreateAuthenticatedChannel(D3D11_AUTHENTICATED_CHANNEL_D3D11, channel.as_mut_ptr());
        if channel_hr == S_OK && !channel.is_null() {
            let mut data = [0u8; 128];
            let _negotiate_hr = (*video_context.0).NegotiateAuthenticatedChannelKeyExchange(
                channel.0,
                128,
                data.as_mut_ptr().cast(),
            );
            let mut output = [0u8; 128];
            let _query_hr = (*video_context.0).QueryAuthenticatedChannel(
                channel.0,
                128,
                data.as_ptr().cast(),
                128,
                output.as_mut_ptr().cast(),
            );
            let mut configure_output = [0u8; 128];
            let _configure_hr = (*video_context.0).ConfigureAuthenticatedChannel(
                channel.0,
                128,
                data.as_ptr().cast(),
                configure_output.as_mut_ptr().cast(),
            );
        }
    }
}

#[test]
fn d3d11_video_context1_processor_decoder_and_crypto_extensions() {
    let Some((_device, _context, video_device, video_context)) = create_video_device() else {
        native::d3d11_util::skip("a Direct3D video device is unavailable");
        return;
    };
    let Some((enumerator, processor)) = create_processor(video_device.0) else {
        native::d3d11_util::skip("video processor creation is unavailable");
        return;
    };
    let Some(context1) = (unsafe { video_context.query::<ID3D11VideoContext1>() }) else {
        native::d3d11_util::skip("Direct3D video context 1 is unavailable");
        return;
    };
    unsafe {
        if let Some((_profile, _config, decoder)) = create_decoder(video_device.0) {
            let submit_desc: D3D11_VIDEO_DECODER_BUFFER_DESC1 = zeroed();
            let _submit1_hr = (*context1.0).SubmitDecoderBuffers1(decoder.0, 1, &submit_desc);
            let sample = D3D11_VIDEO_SAMPLE_DESC {
                Width: 64,
                Height: 64,
                Format: DXGI_FORMAT_NV12,
                ColorSpace: 0,
            };
            let _enable_hr = (*context1.0).DecoderEnableDownsampling(decoder.0, 0, &sample, 0);
            let _update_hr = (*context1.0).DecoderUpdateDownsampling(decoder.0, &sample);
        }

        let mut crypto = Com::<ID3D11CryptoSession>::null();
        if (*video_device.0).CreateCryptoSession(
            &D3D11_CRYPTO_TYPE_AES128_CTR,
            ptr::null(),
            ptr::null(),
            crypto.as_mut_ptr(),
        ) == S_OK
            && !crypto.is_null()
        {
            let input = [0u8; 16];
            let mut output = 0u64;
            let _new_key_hr = (*context1.0).GetDataForNewHardwareKey(
                crypto.0,
                16,
                input.as_ptr().cast(),
                &mut output,
            );
            let mut status = D3D11_CRYPTO_SESSION_STATUS_OK;
            let _status_hr = (*context1.0).CheckCryptoSessionStatus(crypto.0, &mut status);
        }

        let vp = processor.0;
        (*context1.0).VideoProcessorSetOutputColorSpace1(vp, 0);
        (*context1.0).VideoProcessorSetOutputShaderUsage(vp, 0);
        let mut output_space = 0;
        (*context1.0).VideoProcessorGetOutputColorSpace1(vp, &mut output_space);
        let mut shader_usage = 0;
        (*context1.0).VideoProcessorGetOutputShaderUsage(vp, &mut shader_usage);
        (*context1.0).VideoProcessorSetStreamColorSpace1(vp, 0, 0);
        (*context1.0).VideoProcessorSetStreamMirror(vp, 0, 0, 0, 0);
        let mut stream_space = 0;
        (*context1.0).VideoProcessorGetStreamColorSpace1(vp, 0, &mut stream_space);
        let mut mirror_enabled = 0;
        let mut horizontal = 0;
        let mut vertical = 0;
        (*context1.0).VideoProcessorGetStreamMirror(
            vp,
            0,
            &mut mirror_enabled,
            &mut horizontal,
            &mut vertical,
        );
        let hint = D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT {
            Enable: 1,
            Width: 64,
            Height: 64,
            Format: DXGI_FORMAT_NV12,
        };
        let mut hints = 0;
        (*context1.0).VideoProcessorGetBehaviorHints(
            vp,
            64,
            64,
            DXGI_FORMAT_B8G8R8A8_UNORM,
            1,
            &hint,
            &mut hints,
        );
        drop(enumerator);
    }
}

#[test]
fn d3d11_video_context2_context3_and_video_device2_extensions() {
    let Some((_device, _context, video_device, video_context)) = create_video_device() else {
        native::d3d11_util::skip("a Direct3D video device is unavailable");
        return;
    };
    let Some((_enumerator, processor)) = create_processor(video_device.0) else {
        native::d3d11_util::skip("video processor creation is unavailable");
        return;
    };
    unsafe {
        if let Some(context2) = video_context.query_guid(&IID_ID3D11_VIDEO_CONTEXT2) {
            type SetOutputHdr = unsafe extern "system" fn(
                *mut c_void,
                *mut ID3D11VideoProcessor,
                u32,
                u32,
                *const c_void,
            );
            type GetOutputHdr = unsafe extern "system" fn(
                *mut c_void,
                *mut ID3D11VideoProcessor,
                *mut u32,
                u32,
                *mut c_void,
            );
            type SetStreamHdr = unsafe extern "system" fn(
                *mut c_void,
                *mut ID3D11VideoProcessor,
                u32,
                u32,
                u32,
                *const c_void,
            );
            type GetStreamHdr = unsafe extern "system" fn(
                *mut c_void,
                *mut ID3D11VideoProcessor,
                u32,
                *mut u32,
                u32,
                *mut c_void,
            );
            let set_output: SetOutputHdr = vtable(context2.0, 79);
            let get_output: GetOutputHdr = vtable(context2.0, 80);
            let set_stream: SetStreamHdr = vtable(context2.0, 81);
            let get_stream: GetStreamHdr = vtable(context2.0, 82);
            set_output(context2.0, processor.0, 0, 0, ptr::null());
            let mut metadata_type = 0;
            let mut metadata = [0u8; 64];
            get_output(
                context2.0,
                processor.0,
                &mut metadata_type,
                64,
                metadata.as_mut_ptr().cast(),
            );
            set_stream(context2.0, processor.0, 0, 0, 0, ptr::null());
            get_stream(
                context2.0,
                processor.0,
                0,
                &mut metadata_type,
                64,
                metadata.as_mut_ptr().cast(),
            );
        }

        if let Some(context3) = video_context.query_guid(&IID_ID3D11_VIDEO_CONTEXT3) {
            type DecoderBeginFrame1 = unsafe extern "system" fn(
                *mut c_void,
                *mut ID3D11VideoDecoder,
                *mut ID3D11VideoDecoderOutputView,
                u32,
                *const c_void,
                u32,
                *const u32,
                *const *mut ID3D11Buffer,
            ) -> i32;
            type SubmitDecoderBuffers2 = unsafe extern "system" fn(
                *mut c_void,
                *mut ID3D11VideoDecoder,
                u32,
                *const c_void,
            ) -> i32;
            let begin1: DecoderBeginFrame1 = vtable(context3.0, 83);
            let submit2: SubmitDecoderBuffers2 = vtable(context3.0, 84);
            if let Some((_profile, _config, decoder)) = create_decoder(video_device.0) {
                let _begin_hr = begin1(
                    context3.0,
                    decoder.0,
                    ptr::null_mut(),
                    0,
                    ptr::null(),
                    0,
                    ptr::null(),
                    ptr::null(),
                );
                let _submit_hr = submit2(context3.0, decoder.0, 0, ptr::null());
            }
        }

        if let Some(video_device2) = video_device.query_guid(&IID_ID3D11_VIDEO_DEVICE2) {
            type CheckFeatureSupport =
                unsafe extern "system" fn(*mut c_void, u32, *mut c_void, u32) -> i32;
            type NegotiateMt = unsafe extern "system" fn(
                *mut c_void,
                *mut ID3D11CryptoSession,
                u32,
                u32,
                *mut c_void,
            ) -> i32;
            let check_feature: CheckFeatureSupport = vtable(video_device2.0, 24);
            let negotiate_mt: NegotiateMt = vtable(video_device2.0, 25);
            let mut feature_data = [0u8; 256];
            let _feature_hr =
                check_feature(video_device2.0, 0, feature_data.as_mut_ptr().cast(), 256);
            let mut crypto = Com::<ID3D11CryptoSession>::null();
            if (*video_device.0).CreateCryptoSession(
                &D3D11_CRYPTO_TYPE_AES128_CTR,
                ptr::null(),
                ptr::null(),
                crypto.as_mut_ptr(),
            ) == S_OK
                && !crypto.is_null()
            {
                let mut data = [0u8; 64];
                let _negotiate_hr =
                    negotiate_mt(video_device2.0, crypto.0, 0, 64, data.as_mut_ptr().cast());
            }
        }
    }
}
