#![cfg(windows)]

use std::mem::size_of;
use std::ptr;

use windows_sys::Win32::UI::Input::{
    DefRawInputProc, GetCIMSSM, GetCurrentInputMessageSource, GetRawInputBuffer, GetRawInputData,
    GetRawInputDeviceInfoA, GetRawInputDeviceInfoW, GetRawInputDeviceList,
    GetRegisteredRawInputDevices, RegisterRawInputDevices, INPUT_MESSAGE_SOURCE, RAWINPUT,
    RAWINPUTDEVICE, RAWINPUTDEVICELIST, RIDEV_REMOVE, RIDI_DEVICEINFO, RIDI_DEVICENAME,
    RID_DEVICE_INFO, RID_INPUT, RIM_TYPEMOUSE,
};

#[test]
fn raw_input_registration_enumeration_info_and_error_paths_execute() {
    unsafe {
        let mut source = INPUT_MESSAGE_SOURCE::default();
        GetCurrentInputMessageSource(&raw mut source);
        GetCIMSSM(&raw mut source);

        let mut device = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: 0,
            hwndTarget: ptr::null_mut(),
        };
        assert_ne!(
            RegisterRawInputDevices(&raw const device, 1, size_of::<RAWINPUTDEVICE>() as u32),
            0
        );

        let mut registered_count = 0;
        GetRegisteredRawInputDevices(
            ptr::null_mut(),
            &raw mut registered_count,
            size_of::<RAWINPUTDEVICE>() as u32,
        );
        assert!(registered_count > 0);
        let mut registered = vec![RAWINPUTDEVICE::default(); registered_count as usize];
        let mut registered_capacity = registered.len() as u32;
        let registered_result = GetRegisteredRawInputDevices(
            registered.as_mut_ptr(),
            &raw mut registered_capacity,
            size_of::<RAWINPUTDEVICE>() as u32,
        );
        assert_ne!(registered_result, u32::MAX);
        assert!(registered[..registered_result as usize]
            .iter()
            .any(|entry| { entry.usUsagePage == 1 && entry.usUsage == 2 }));

        device.dwFlags = RIDEV_REMOVE;
        assert_ne!(
            RegisterRawInputDevices(&raw const device, 1, size_of::<RAWINPUTDEVICE>() as u32),
            0
        );

        let mut device_count = 0;
        assert_eq!(
            GetRawInputDeviceList(
                ptr::null_mut(),
                &raw mut device_count,
                size_of::<RAWINPUTDEVICELIST>() as u32,
            ),
            0
        );
        if device_count > 0 {
            let mut devices = vec![RAWINPUTDEVICELIST::default(); device_count as usize];
            let mut device_capacity = devices.len() as u32;
            let listed = GetRawInputDeviceList(
                devices.as_mut_ptr(),
                &raw mut device_capacity,
                size_of::<RAWINPUTDEVICELIST>() as u32,
            );
            assert_ne!(listed, u32::MAX);
            assert!(listed > 0);

            let device_handle = devices[0].hDevice;
            let mut wide_name_len = 0;
            assert_eq!(
                GetRawInputDeviceInfoW(
                    device_handle,
                    RIDI_DEVICENAME,
                    ptr::null_mut(),
                    &raw mut wide_name_len,
                ),
                0
            );
            assert!(wide_name_len > 0);
            let mut wide_name = vec![0u16; wide_name_len as usize];
            assert_ne!(
                GetRawInputDeviceInfoW(
                    device_handle,
                    RIDI_DEVICENAME,
                    wide_name.as_mut_ptr().cast(),
                    &raw mut wide_name_len,
                ),
                u32::MAX
            );

            let mut ansi_name_len = 0;
            assert_eq!(
                GetRawInputDeviceInfoA(
                    device_handle,
                    RIDI_DEVICENAME,
                    ptr::null_mut(),
                    &raw mut ansi_name_len,
                ),
                0
            );
            assert!(ansi_name_len > 0);
            let mut ansi_name = vec![0u8; ansi_name_len as usize];
            assert_ne!(
                GetRawInputDeviceInfoA(
                    device_handle,
                    RIDI_DEVICENAME,
                    ansi_name.as_mut_ptr().cast(),
                    &raw mut ansi_name_len,
                ),
                u32::MAX
            );

            let mut info = RID_DEVICE_INFO {
                cbSize: size_of::<RID_DEVICE_INFO>() as u32,
                ..RID_DEVICE_INFO::default()
            };
            let mut info_size = info.cbSize;
            let copied_wide = GetRawInputDeviceInfoW(
                device_handle,
                RIDI_DEVICEINFO,
                (&raw mut info).cast(),
                &raw mut info_size,
            );
            assert_eq!(copied_wide, size_of::<RID_DEVICE_INFO>() as u32);
            let mut info_ansi = RID_DEVICE_INFO {
                cbSize: size_of::<RID_DEVICE_INFO>() as u32,
                ..RID_DEVICE_INFO::default()
            };
            let mut info_ansi_size = info_ansi.cbSize;
            let copied_ansi = GetRawInputDeviceInfoA(
                device_handle,
                RIDI_DEVICEINFO,
                (&raw mut info_ansi).cast(),
                &raw mut info_ansi_size,
            );
            assert_eq!(copied_ansi, size_of::<RID_DEVICE_INFO>() as u32);
        }

        let header_size = size_of::<windows_sys::Win32::UI::Input::RAWINPUTHEADER>() as u32;
        let mut raw = RAWINPUT {
            header: windows_sys::Win32::UI::Input::RAWINPUTHEADER {
                dwType: RIM_TYPEMOUSE,
                dwSize: size_of::<RAWINPUT>() as u32,
                hDevice: ptr::null_mut(),
                wParam: 0,
            },
            data: windows_sys::Win32::UI::Input::RAWINPUT_0 {
                mouse: windows_sys::Win32::UI::Input::RAWMOUSE {
                    usFlags: 0,
                    Anonymous: windows_sys::Win32::UI::Input::RAWMOUSE_0 { ulButtons: 0 },
                    ulRawButtons: 0,
                    lLastX: 3,
                    lLastY: 4,
                    ulExtraInformation: 0,
                },
            },
        };
        let mut raw_buffer_size = size_of::<RAWINPUT>() as u32;
        assert_ne!(
            GetRawInputBuffer(&raw mut raw, &raw mut raw_buffer_size, header_size),
            u32::MAX
        );
        let mut raw_data_size = 0;
        assert_eq!(
            GetRawInputData(
                ptr::null_mut(),
                RID_INPUT,
                ptr::null_mut(),
                &raw mut raw_data_size,
                header_size
            ),
            u32::MAX
        );
        let raw_inputs = [&raw const raw];
        DefRawInputProc(raw_inputs.as_ptr(), 1, header_size);
    }
}
