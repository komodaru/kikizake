#![cfg(windows)]

use windows::Win32::Media::Audio::XAudio2::{
    AudioVolumeMeter, CreateAudioReverb, CreateAudioVolumeMeter, CreateFX, CreateHrtfApo,
    HrtfApoInit, XAudio2CreateWithVersionInfo, XAUDIO2_DEFAULT_PROCESSOR,
};

#[test]
fn xaudio2_engine_effect_reverb_meter_and_hrtf_factories_execute() {
    unsafe {
        let reverb = CreateAudioReverb().unwrap();
        drop(reverb);
        let meter = CreateAudioVolumeMeter().unwrap();
        drop(meter);

        let mut effect = None;
        let volume_meter_clsid = AudioVolumeMeter;
        let create_fx_result = CreateFX(&raw const volume_meter_clsid, &raw mut effect, None, 0);
        assert!(create_fx_result.is_err());
        assert!(effect.is_none());

        let mut audio = None;
        XAudio2CreateWithVersionInfo(&raw mut audio, 0, XAUDIO2_DEFAULT_PROCESSOR, 0).unwrap();
        assert!(audio.is_some());

        let init = HrtfApoInit::default();
        let hrtf = CreateHrtfApo(&raw const init);
        if let Ok(hrtf) = hrtf {
            drop(hrtf);
        }
    }
}
