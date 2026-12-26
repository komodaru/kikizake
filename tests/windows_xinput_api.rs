#![cfg(windows)]

use windows_sys::Win32::Foundation::{ERROR_DEVICE_NOT_CONNECTED, ERROR_EMPTY, ERROR_SUCCESS};
use windows_sys::Win32::UI::Input::XboxController::*;

fn wide_len(buffer: &[u16]) -> usize {
    buffer.iter().position(|unit| *unit == 0).unwrap_or(buffer.len())
}

#[test]
fn xinput_state_capabilities_battery_audio_and_zero_vibration_execute() {
    unsafe {
        XInputEnable(1);
        let mut connected_slots = 0u32;
        for index in 0..XUSER_MAX_COUNT {
            let mut state = XINPUT_STATE::default();
            let state_result = XInputGetState(index, &mut state);
            assert!(matches!(state_result, ERROR_SUCCESS | ERROR_DEVICE_NOT_CONNECTED));
            if state_result == ERROR_SUCCESS {
                connected_slots += 1;
            }

            let mut capabilities = XINPUT_CAPABILITIES::default();
            let capabilities_result = XInputGetCapabilities(index, XINPUT_FLAG_GAMEPAD, &mut capabilities);
            assert!(matches!(capabilities_result, ERROR_SUCCESS | ERROR_DEVICE_NOT_CONNECTED));
            if capabilities_result == ERROR_SUCCESS {
                assert_eq!(capabilities.Type, XINPUT_DEVTYPE_GAMEPAD);
                assert_ne!(capabilities.SubType, XINPUT_DEVSUBTYPE_UNKNOWN);
            }

            for device_type in [BATTERY_DEVTYPE_GAMEPAD, BATTERY_DEVTYPE_HEADSET] {
                let mut battery = XINPUT_BATTERY_INFORMATION::default();
                let battery_result = XInputGetBatteryInformation(index, device_type, &mut battery);
                assert!(matches!(battery_result, ERROR_SUCCESS | ERROR_DEVICE_NOT_CONNECTED));
                if battery_result == ERROR_SUCCESS {
                    assert!(matches!(
                        battery.BatteryType,
                        BATTERY_TYPE_DISCONNECTED
                            | BATTERY_TYPE_WIRED
                            | BATTERY_TYPE_ALKALINE
                            | BATTERY_TYPE_NIMH
                            | BATTERY_TYPE_UNKNOWN
                    ));
                    assert!(battery.BatteryLevel <= BATTERY_LEVEL_FULL);
                }
            }

            let zero_vibration = XINPUT_VIBRATION {
                wLeftMotorSpeed: 0,
                wRightMotorSpeed: 0,
            };
            let vibration_result = XInputSetState(index, &zero_vibration);
            assert!(matches!(vibration_result, ERROR_SUCCESS | ERROR_DEVICE_NOT_CONNECTED));

            let mut render = [0u16; 256];
            let mut capture = [0u16; 256];
            let mut render_count = render.len() as u32;
            let mut capture_count = capture.len() as u32;
            let audio_result = XInputGetAudioDeviceIds(
                index,
                render.as_mut_ptr(),
                &mut render_count,
                capture.as_mut_ptr(),
                &mut capture_count,
            );
            assert!(matches!(audio_result, ERROR_SUCCESS | ERROR_DEVICE_NOT_CONNECTED));
            if audio_result == ERROR_SUCCESS {
                assert!(render_count as usize <= render.len());
                assert!(capture_count as usize <= capture.len());
                assert!(wide_len(&render) < render.len());
                assert!(wide_len(&capture) < capture.len());
            }
        }
        assert!(connected_slots <= XUSER_MAX_COUNT);
        XInputEnable(0);
        XInputEnable(1);
    }
}

#[test]
fn xinput_keystroke_reports_empty_or_valid_controller_event() {
    unsafe {
        for index in [0u32, XUSER_INDEX_ANY] {
            let mut keystroke = XINPUT_KEYSTROKE::default();
            let result = XInputGetKeystroke(index, 0, &mut keystroke);
            assert!(matches!(result, ERROR_SUCCESS | ERROR_EMPTY | ERROR_DEVICE_NOT_CONNECTED));
            if result == ERROR_SUCCESS {
                assert!(keystroke.UserIndex < XUSER_MAX_COUNT as u8);
                assert_eq!(
                    keystroke.Flags
                        & !(XINPUT_KEYSTROKE_KEYDOWN | XINPUT_KEYSTROKE_KEYUP | XINPUT_KEYSTROKE_REPEAT),
                    0
                );
            }
        }
    }
}
