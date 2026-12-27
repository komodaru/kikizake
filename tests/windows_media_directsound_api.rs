#![cfg(windows)]

use std::mem::size_of;
use std::ptr;

use windows::Win32::Foundation::HWND;
use windows::Win32::Media::Audio::DirectSound::{
    DSDEVID_DefaultPlayback, DirectSoundCaptureCreate, DirectSoundCaptureCreate8,
    DirectSoundCaptureEnumerateA, DirectSoundCaptureEnumerateW, DirectSoundCreate,
    DirectSoundCreate8, DirectSoundEnumerateA, DirectSoundEnumerateW, DirectSoundFullDuplexCreate,
    GetDeviceID, DSBUFFERDESC, DSCBUFFERDESC, DSSCL_PRIORITY,
};
use windows::Win32::Media::Audio::WAVEFORMATEX;
use windows_core::{IUnknown, BOOL, GUID, PCSTR, PCWSTR};

unsafe extern "system" fn count_devices_a(
    _guid: *mut GUID,
    _description: PCSTR,
    _module: PCSTR,
    context: *mut core::ffi::c_void,
) -> BOOL {
    unsafe {
        if !context.is_null() {
            *context.cast::<u32>() += 1;
        }
    }
    BOOL(1)
}

unsafe extern "system" fn count_devices_w(
    _guid: *mut GUID,
    _description: PCWSTR,
    _module: PCWSTR,
    context: *mut core::ffi::c_void,
) -> BOOL {
    unsafe {
        if !context.is_null() {
            *context.cast::<u32>() += 1;
        }
    }
    BOOL(1)
}

fn pcm_format() -> WAVEFORMATEX {
    WAVEFORMATEX {
        wFormatTag: 1,
        nChannels: 1,
        nSamplesPerSec: 8_000,
        nAvgBytesPerSec: 8_000,
        nBlockAlign: 1,
        wBitsPerSample: 8,
        cbSize: 0,
    }
}

#[test]
fn directsound_enumeration_creation_device_id_and_full_duplex_paths_execute() {
    unsafe {
        let mut playback_count_a = 0u32;
        DirectSoundEnumerateA(
            Some(count_devices_a),
            Some((&raw mut playback_count_a).cast_const().cast()),
        )
        .unwrap();
        let mut playback_count_w = 0u32;
        DirectSoundEnumerateW(
            Some(count_devices_w),
            Some((&raw mut playback_count_w).cast_const().cast()),
        )
        .unwrap();
        let mut capture_count_a = 0u32;
        DirectSoundCaptureEnumerateA(
            Some(count_devices_a),
            Some((&raw mut capture_count_a).cast_const().cast()),
        )
        .unwrap();
        let mut capture_count_w = 0u32;
        DirectSoundCaptureEnumerateW(
            Some(count_devices_w),
            Some((&raw mut capture_count_w).cast_const().cast()),
        )
        .unwrap();

        let default_playback = DSDEVID_DefaultPlayback;
        if let Ok(device_id) = GetDeviceID(Some(&raw const default_playback)) {
            assert_ne!(device_id, GUID::default());
        }

        let mut sound = None;
        let sound_result = DirectSoundCreate(None, &raw mut sound, None::<&IUnknown>);
        if sound_result.is_ok() {
            assert!(sound.is_some());
        }
        let mut sound8 = None;
        let sound8_result = DirectSoundCreate8(None, &raw mut sound8, None::<&IUnknown>);
        if sound8_result.is_ok() {
            assert!(sound8.is_some());
        }
        let mut capture = None;
        let capture_result = DirectSoundCaptureCreate(None, &raw mut capture, None::<&IUnknown>);
        if capture_result.is_ok() {
            assert!(capture.is_some());
        }
        let mut capture8 = None;
        let capture8_result = DirectSoundCaptureCreate8(None, &raw mut capture8, None::<&IUnknown>);
        if capture8_result.is_ok() {
            assert!(capture8.is_some());
        }

        let mut format = pcm_format();
        let capture_desc = DSCBUFFERDESC {
            dwSize: size_of::<DSCBUFFERDESC>() as u32,
            dwBufferBytes: 8_000,
            lpwfxFormat: &raw mut format,
            ..DSCBUFFERDESC::default()
        };
        let render_desc = DSBUFFERDESC {
            dwSize: size_of::<DSBUFFERDESC>() as u32,
            dwBufferBytes: 8_000,
            lpwfxFormat: &raw mut format,
            ..DSBUFFERDESC::default()
        };
        let mut full_duplex = None;
        let mut capture_buffer = None;
        let mut render_buffer = None;
        let duplex_result = DirectSoundFullDuplexCreate(
            None,
            None,
            &raw const capture_desc,
            &raw const render_desc,
            HWND(ptr::null_mut()),
            DSSCL_PRIORITY,
            &raw mut full_duplex,
            &raw mut capture_buffer,
            &raw mut render_buffer,
            None::<&IUnknown>,
        );
        if duplex_result.is_ok() {
            assert!(full_duplex.is_some());
            assert!(capture_buffer.is_some());
            assert!(render_buffer.is_some());
        }
    }
}
