//! Native Direct3D 11 video-device, processor-enumerator and video-object coverage.

#![cfg(windows)]

mod native {
    pub mod d3d11_util;
    pub mod d3d11_video_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d3d11_util::{Com, test_guid};
use native::d3d11_video_util::{
    create_input_view, create_output_view, create_processor, create_video_device,
    input_video_texture, output_video_texture,
};
use winapi::shared::dxgiformat::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_NV12};
use winapi::shared::dxgitype::DXGI_RATIONAL;
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::d3d11::*;
use winapi::um::d3d11_1::*;
use winapi::um::unknwnbase::IUnknown;

fn decoder_desc(profile: GUID) -> D3D11_VIDEO_DECODER_DESC {
    D3D11_VIDEO_DECODER_DESC {
        Guid: profile,
        SampleWidth: 64,
        SampleHeight: 64,
        OutputFormat: DXGI_FORMAT_NV12,
    }
}

#[test]
fn d3d11_video_device_decoder_crypto_and_private_data_surface() {
    let Some((device, _context, video_device, _video_context)) = create_video_device() else {
        native::d3d11_util::skip("a Direct3D video device is unavailable");
        return;
    };
    unsafe {
        let profile_count = (*video_device.0).GetVideoDecoderProfileCount();
        assert!(profile_count > 0);
        let mut profile = zeroed();
        assert_eq!(
            (*video_device.0).GetVideoDecoderProfile(0, &mut profile),
            S_OK
        );
        let mut supported = 0;
        assert_eq!(
            (*video_device.0).CheckVideoDecoderFormat(&profile, DXGI_FORMAT_NV12, &mut supported),
            S_OK
        );

        let desc = decoder_desc(profile);
        let mut config_count = 0;
        assert_eq!(
            (*video_device.0).GetVideoDecoderConfigCount(&desc, &mut config_count),
            S_OK
        );
        let mut config: D3D11_VIDEO_DECODER_CONFIG = zeroed();
        if config_count != 0 {
            assert_eq!(
                (*video_device.0).GetVideoDecoderConfig(&desc, 0, &mut config),
                S_OK
            );
        }
        let mut decoder = Com::<ID3D11VideoDecoder>::null();
        let decoder_hr = (*video_device.0).CreateVideoDecoder(&desc, &config, decoder.as_mut_ptr());
        if decoder_hr == S_OK && !decoder.is_null() {
            let mut creation_desc: D3D11_VIDEO_DECODER_DESC = zeroed();
            let mut creation_config: D3D11_VIDEO_DECODER_CONFIG = zeroed();
            assert_eq!(
                (*decoder.0).GetCreationParameters(&mut creation_desc, &mut creation_config),
                S_OK
            );
            let mut driver_handle = ptr::null_mut();
            assert_eq!((*decoder.0).GetDriverHandle(&mut driver_handle), S_OK);
        }

        if let Some(texture) = output_video_texture(device.0) {
            let mut view_desc: D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC = zeroed();
            view_desc.DecodeProfile = profile;
            view_desc.ViewDimension = D3D11_VDOV_DIMENSION_TEXTURE2D;
            view_desc.Texture2D.ArraySlice = 0;
            let mut view = Com::<ID3D11VideoDecoderOutputView>::null();
            let view_hr = (*video_device.0).CreateVideoDecoderOutputView(
                texture.cast(),
                &view_desc,
                view.as_mut_ptr(),
            );
            if view_hr == S_OK && !view.is_null() {
                let mut got: D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC = zeroed();
                (*view.0).GetDesc(&mut got);
            }
        }

        let mut caps: D3D11_VIDEO_CONTENT_PROTECTION_CAPS = zeroed();
        let _caps_hr = (*video_device.0).GetContentProtectionCaps(
            &D3D11_CRYPTO_TYPE_AES128_CTR,
            ptr::null(),
            &mut caps,
        );
        let mut exchange = zeroed();
        let _exchange_hr = (*video_device.0).CheckCryptoKeyExchange(
            &D3D11_CRYPTO_TYPE_AES128_CTR,
            ptr::null(),
            0,
            &mut exchange,
        );
        let mut crypto = Com::<ID3D11CryptoSession>::null();
        let crypto_hr = (*video_device.0).CreateCryptoSession(
            &D3D11_CRYPTO_TYPE_AES128_CTR,
            ptr::null(),
            ptr::null(),
            crypto.as_mut_ptr(),
        );
        if crypto_hr == S_OK && !crypto.is_null() {
            let mut crypto_type = zeroed();
            (*crypto.0).GetCryptoType(&mut crypto_type);
            let mut decoder_profile = zeroed();
            (*crypto.0).GetDecoderProfile(&mut decoder_profile);
            let mut certificate_size = 0;
            let certificate_size_hr = (*crypto.0).GetCertificateSize(&mut certificate_size);
            if certificate_size_hr == S_OK && certificate_size != 0 {
                let mut certificate = vec![0u8; certificate_size as usize];
                let _certificate_hr =
                    (*crypto.0).GetCertificate(certificate_size, certificate.as_mut_ptr());
            }
            let mut handle = ptr::null_mut();
            (*crypto.0).GetCryptoSessionHandle(&mut handle);
        }

        let mut channel = Com::<ID3D11AuthenticatedChannel>::null();
        let channel_hr = (*video_device.0)
            .CreateAuthenticatedChannel(D3D11_AUTHENTICATED_CHANNEL_D3D11, channel.as_mut_ptr());
        if channel_hr == S_OK && !channel.is_null() {
            let mut certificate_size = 0;
            if (*channel.0).GetCertificateSize(&mut certificate_size) == S_OK
                && certificate_size != 0
            {
                let mut certificate = vec![0u8; certificate_size as usize];
                let _certificate_hr =
                    (*channel.0).GetCertificate(certificate_size, certificate.as_mut_ptr());
            }
            let mut handle = ptr::null_mut();
            (*channel.0).GetChannelHandle(&mut handle);
        }

        let guid = test_guid();
        let payload = 0x11u32;
        let _private_hr = (*video_device.0).SetPrivateData(&guid, 4, (&raw const payload).cast());
        let _interface_hr = (*video_device.0)
            .SetPrivateDataInterface(&guid, device.cast::<IUnknown>() as *const IUnknown);
    }
}

#[test]
fn d3d11_video_processor_enumerator_processor_and_views() {
    let Some((device, _context, video_device, _video_context)) = create_video_device() else {
        native::d3d11_util::skip("a Direct3D video device is unavailable");
        return;
    };
    let Some((enumerator, processor)) = create_processor(video_device.0) else {
        native::d3d11_util::skip("video processor creation is unavailable");
        return;
    };
    unsafe {
        let mut desc: D3D11_VIDEO_PROCESSOR_CONTENT_DESC = zeroed();
        assert_eq!(
            (*enumerator.0).GetVideoProcessorContentDesc(&mut desc),
            S_OK
        );
        let mut format_flags = 0;
        assert_eq!(
            (*enumerator.0).CheckVideoProcessorFormat(DXGI_FORMAT_NV12, &mut format_flags),
            S_OK
        );
        let mut caps: D3D11_VIDEO_PROCESSOR_CAPS = zeroed();
        assert_eq!((*enumerator.0).GetVideoProcessorCaps(&mut caps), S_OK);
        assert!(caps.RateConversionCapsCount > 0);
        let mut rate_caps: D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS = zeroed();
        assert_eq!(
            (*enumerator.0).GetVideoProcessorRateConversionCaps(0, &mut rate_caps),
            S_OK
        );
        if rate_caps.CustomRateCount != 0 {
            let mut custom: D3D11_VIDEO_PROCESSOR_CUSTOM_RATE = zeroed();
            let _custom_hr = (*enumerator.0).GetVideoProcessorCustomRate(0, 0, &mut custom);
        }
        for filter in [
            D3D11_VIDEO_PROCESSOR_FILTER_BRIGHTNESS,
            D3D11_VIDEO_PROCESSOR_FILTER_CONTRAST,
            D3D11_VIDEO_PROCESSOR_FILTER_SATURATION,
        ] {
            let mut range: D3D11_VIDEO_PROCESSOR_FILTER_RANGE = zeroed();
            let _range_hr = (*enumerator.0).GetVideoProcessorFilterRange(filter, &mut range);
        }

        let mut processor_desc: D3D11_VIDEO_PROCESSOR_CONTENT_DESC = zeroed();
        (*processor.0).GetContentDesc(&mut processor_desc);
        let mut processor_caps: D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS = zeroed();
        (*processor.0).GetRateConversionCaps(&mut processor_caps);

        if let Some(texture) = input_video_texture(device.0) {
            if let Some(view) = create_input_view(video_device.0, texture.0, enumerator.0) {
                let mut got: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC = zeroed();
                (*view.0).GetDesc(&mut got);
            }
        }
        if let Some(texture) = output_video_texture(device.0) {
            if let Some(view) = create_output_view(video_device.0, texture.0, enumerator.0) {
                let mut got: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC = zeroed();
                (*view.0).GetDesc(&mut got);
            }
        }

        if let Some(enumerator1) = enumerator.query::<ID3D11VideoProcessorEnumerator1>() {
            let mut supported = 0;
            let _conversion_hr = (*enumerator1.0).CheckVideoProcessorFormatConversion(
                DXGI_FORMAT_NV12,
                0,
                DXGI_FORMAT_B8G8R8A8_UNORM,
                0,
                &mut supported,
            );
        }
    }
}

#[test]
fn d3d11_video_device1_capability_queries() {
    let Some((_device, _context, video_device, _video_context)) = create_video_device() else {
        native::d3d11_util::skip("a Direct3D video device is unavailable");
        return;
    };
    let Some(video_device1) = (unsafe { video_device.query::<ID3D11VideoDevice1>() }) else {
        native::d3d11_util::skip("Direct3D video device 1 is unavailable");
        return;
    };
    unsafe {
        let mut input_size = 0;
        let mut output_size = 0;
        let _private_size_hr = (*video_device1.0).GetCryptoSessionPrivateDataSize(
            &D3D11_CRYPTO_TYPE_AES128_CTR,
            ptr::null(),
            ptr::null(),
            &mut input_size,
            &mut output_size,
        );

        let mut profile = zeroed();
        if (*video_device.0).GetVideoDecoderProfile(0, &mut profile) == S_OK {
            let rate = DXGI_RATIONAL {
                Numerator: 30,
                Denominator: 1,
            };
            let mut decoder_caps = 0;
            let _caps_hr = (*video_device1.0).GetVideoDecoderCaps(
                &profile,
                64,
                64,
                &rate,
                0,
                ptr::null(),
                &mut decoder_caps,
            );
            let desc = decoder_desc(profile);
            let config: D3D11_VIDEO_DECODER_CONFIG = zeroed();
            let mut sample: D3D11_VIDEO_SAMPLE_DESC = zeroed();
            sample.Width = 64;
            sample.Height = 64;
            sample.Format = DXGI_FORMAT_NV12;
            let mut supported = 0;
            let mut real_time = 0;
            let _downsample_hr = (*video_device1.0).CheckVideoDecoderDownsampling(
                &desc,
                0,
                &config,
                &rate,
                &sample,
                &mut supported,
                &mut real_time,
            );
            let _recommend_hr = (*video_device1.0).RecommendVideoDecoderDownsampleParameters(
                &desc,
                0,
                &config,
                &mut sample,
            );
        }
    }
}
