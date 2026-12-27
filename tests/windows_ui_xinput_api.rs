#![cfg(windows)]

use windows_sys::Win32::Foundation::{ERROR_DEVICE_NOT_CONNECTED, ERROR_EMPTY, ERROR_SUCCESS};
use windows_sys::Win32::UI::Input::XboxController::{
    XInputEnable, XInputGetAudioDeviceIds, XInputGetBatteryInformation, XInputGetCapabilities,
    XInputGetKeystroke, XInputGetState, XInputSetState, BATTERY_DEVTYPE_GAMEPAD,
    BATTERY_TYPE_ALKALINE, BATTERY_TYPE_DISCONNECTED, BATTERY_TYPE_NIMH, BATTERY_TYPE_UNKNOWN,
    BATTERY_TYPE_WIRED, XINPUT_BATTERY_INFORMATION, XINPUT_CAPABILITIES, XINPUT_DEVTYPE_GAMEPAD,
    XINPUT_FLAG_GAMEPAD, XINPUT_KEYSTROKE, XINPUT_STATE, XINPUT_VIBRATION,
};

fn assert_connection_or_success(result: u32) {
    assert!(
        matches!(result, ERROR_SUCCESS | ERROR_DEVICE_NOT_CONNECTED),
        "unexpected XInput result {result}"
    );
}

#[test]
fn xinput_state_capabilities_and_vibration_report_connection_state() {
    unsafe {
        XInputEnable(1);

        let mut state = XINPUT_STATE::default();
        let state_result = XInputGetState(0, &raw mut state);
        assert_connection_or_success(state_result);

        let vibration = XINPUT_VIBRATION::default();
        assert_connection_or_success(XInputSetState(0, &raw const vibration));

        let mut capabilities = XINPUT_CAPABILITIES::default();
        let capabilities_result = XInputGetCapabilities(0, XINPUT_FLAG_GAMEPAD, &raw mut capabilities);
        assert_connection_or_success(capabilities_result);
        if capabilities_result == ERROR_SUCCESS {
            assert_eq!(capabilities.Type, XINPUT_DEVTYPE_GAMEPAD);
        }
    }
}

#[test]
fn xinput_audio_battery_and_keystroke_queries_use_documented_error_paths() {
    unsafe {
        let mut render = [0u16; 256];
        let mut capture = [0u16; 256];
        let mut render_count = render.len() as u32;
        let mut capture_count = capture.len() as u32;
        let audio = XInputGetAudioDeviceIds(
            0,
            render.as_mut_ptr(),
            &raw mut render_count,
            capture.as_mut_ptr(),
            &raw mut capture_count,
        );
        assert_connection_or_success(audio);
        if audio == ERROR_SUCCESS {
            assert!(render_count > 0);
            assert!(capture_count > 0);
        }

        let mut battery = XINPUT_BATTERY_INFORMATION::default();
        let battery_result = XInputGetBatteryInformation(0, BATTERY_DEVTYPE_GAMEPAD, &raw mut battery);
        assert_connection_or_success(battery_result);
        if battery_result == ERROR_SUCCESS {
            assert!(matches!(
                battery.BatteryType,
                BATTERY_TYPE_DISCONNECTED
                    | BATTERY_TYPE_WIRED
                    | BATTERY_TYPE_ALKALINE
                    | BATTERY_TYPE_NIMH
                    | BATTERY_TYPE_UNKNOWN
            ));
        }

        let mut keystroke = XINPUT_KEYSTROKE::default();
        let keystroke_result = XInputGetKeystroke(0, 0, &raw mut keystroke);
        assert!(
            matches!(keystroke_result, ERROR_SUCCESS | ERROR_EMPTY | ERROR_DEVICE_NOT_CONNECTED),
            "unexpected XInputGetKeystroke result {keystroke_result}"
        );
        if keystroke_result == ERROR_SUCCESS {
            assert_eq!(keystroke.UserIndex, 0);
        }
    }
}
