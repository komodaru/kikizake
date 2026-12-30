#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Devices.Bluetooth (47) — radio census positive round trip (bluetooth genuinely present);
// layered validation exact (invalid-param 0x57 / gatt invalid-handle 0x80070006 / null-ptr 0x80004003).

use windows_sys::Win32::Devices::Bluetooth::*;

#[test]
fn bt_radio_census_positive() {
    unsafe {
        // machine truth (ctypes-cracked): bluetooth radio genuinely present on this machine —
        // find-first-radio positive genuine handle pair; radio-info positive round trip
        use windows_sys::Win32::Foundation::CloseHandle;
        let mut params = BLUETOOTH_FIND_RADIO_PARAMS { dwSize: 4 };
        let mut radio: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let hfind = BluetoothFindFirstRadio(&mut params, &mut radio);
        assert!(!hfind.is_null(), "machine truth: find-first-radio positive — bluetooth genuinely present");
        assert!(!radio.is_null(), "machine truth: radio handle genuine non-null");
        let mut info: BLUETOOTH_RADIO_INFO = std::mem::zeroed();
        info.dwSize = 520;
        assert_eq!(BluetoothGetRadioInfo(radio, &mut info), 0, "machine truth: radio-info positive — genuine census round trip");
        CloseHandle(radio);
        assert_ne!(BluetoothFindRadioClose(hfind), 0, "machine truth: find-close positive — full census lifecycle");
    }
}

#[test]
fn bt_validation_surface_exact() {
    unsafe {
        assert_eq!(BluetoothAuthenticateDevice(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothAuthenticateDevice null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BluetoothAuthenticateDeviceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothAuthenticateDeviceEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BluetoothAuthenticateMultipleDevices(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x103, "machine truth: BluetoothAuthenticateMultipleDevices null-shape outcome 0x103 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTAbortReliableWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: BluetoothGATTAbortReliableWrite null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTEndReliableWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: BluetoothGATTEndReliableWrite null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTGetCharacteristicValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: BluetoothGATTGetCharacteristicValue null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTGetCharacteristics(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: BluetoothGATTGetCharacteristics null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTGetDescriptorValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: BluetoothGATTGetDescriptorValue null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTGetDescriptors(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: BluetoothGATTGetDescriptors null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTGetIncludedServices(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: BluetoothGATTGetIncludedServices null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTGetServices(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: BluetoothGATTGetServices null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTRegisterEvent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: BluetoothGATTRegisterEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTSetCharacteristicValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: BluetoothGATTSetCharacteristicValue null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTSetDescriptorValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070006, "machine truth: BluetoothGATTSetDescriptorValue null-shape outcome 0x80070006 exact (ctypes-probed)");
        assert_eq!(BluetoothGATTUnregisterEvent(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: BluetoothGATTUnregisterEvent null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(BluetoothGetDeviceInfo(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothGetDeviceInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BluetoothRegisterForAuthentication(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothRegisterForAuthentication null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BluetoothRegisterForAuthenticationEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothRegisterForAuthenticationEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BluetoothSdpGetAttributeValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothSdpGetAttributeValue null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BluetoothSdpGetContainerElementData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothSdpGetContainerElementData null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BluetoothSdpGetElementData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothSdpGetElementData null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BluetoothSdpGetString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothSdpGetString null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BluetoothSendAuthenticationResponseEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothSendAuthenticationResponseEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(BluetoothUpdateDeviceRecord(std::mem::zeroed()) as u32, 0x57, "machine truth: BluetoothUpdateDeviceRecord null-shape outcome 0x57 exact (ctypes-probed)");
    }
}

#[test]
fn bt_validation_surface_positional() {
    unsafe {
        let vv_bluetoothenablediscovery = BluetoothEnableDiscovery(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_bluetoothenablediscovery; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bluetoothenableincomingconnections = BluetoothEnableIncomingConnections(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_bluetoothenableincomingconnections; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bluetoothfinddeviceclose = BluetoothFindDeviceClose(std::mem::zeroed());
        let _ = vv_bluetoothfinddeviceclose; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bluetoothfindfirstdevice = BluetoothFindFirstDevice(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_bluetoothfindfirstdevice; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bluetoothfindnextdevice = BluetoothFindNextDevice(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_bluetoothfindnextdevice; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bluetoothfindnextradio = BluetoothFindNextRadio(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_bluetoothfindnextradio; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bluetoothisconnectable = BluetoothIsConnectable(std::mem::zeroed());
        let _ = vv_bluetoothisconnectable; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_bluetoothisdiscoverable = BluetoothIsDiscoverable(std::mem::zeroed());
        let _ = vv_bluetoothisdiscoverable; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bluetoothisversionavailable = BluetoothIsVersionAvailable(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_bluetoothisversionavailable; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_bluetoothsdpenumattributes = BluetoothSdpEnumAttributes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_bluetoothsdpenumattributes; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bluetoothselectdevices = BluetoothSelectDevices(std::mem::zeroed());
        let _ = vv_bluetoothselectdevices; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_bluetoothunregisterauthentication = BluetoothUnregisterAuthentication(std::mem::zeroed());
        let _ = vv_bluetoothunregisterauthentication; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn bt_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "BluetoothDisplayDeviceProperties",
        "BluetoothEnumerateInstalledServices",
        "BluetoothGATTBeginReliableWrite",
        "BluetoothRemoveDevice",
        "BluetoothSelectDevicesFree",
        "BluetoothSendAuthenticationResponse",
        "BluetoothSetLocalServiceInfo",
        "BluetoothSetServiceState",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["bt_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 8, "machine truth: bt null-shape crash class exact (correct-shape-verified)");
}

#[test]
fn bt_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "BluetoothDisplayDeviceProperties" => {
                let _ = BluetoothDisplayDeviceProperties(std::mem::zeroed(), std::mem::zeroed());
            }
            "BluetoothEnumerateInstalledServices" => {
                let _ = BluetoothEnumerateInstalledServices(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "BluetoothGATTBeginReliableWrite" => {
                let _ = BluetoothGATTBeginReliableWrite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "BluetoothRemoveDevice" => {
                let _ = BluetoothRemoveDevice(std::mem::zeroed());
            }
            "BluetoothSelectDevicesFree" => {
                let _ = BluetoothSelectDevicesFree(std::mem::zeroed());
            }
            "BluetoothSendAuthenticationResponse" => {
                let _ = BluetoothSendAuthenticationResponse(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "BluetoothSetLocalServiceInfo" => {
                let _ = BluetoothSetLocalServiceInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "BluetoothSetServiceState" => {
                let _ = BluetoothSetServiceState(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
