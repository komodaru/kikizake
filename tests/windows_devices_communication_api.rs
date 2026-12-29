#![cfg(windows)]

use std::mem::size_of;
use std::ptr;

use windows_sys::Win32::Devices::Communication::*;
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::IO::OVERLAPPED;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

// Persistent default-port configuration and the configuration dialog are
// reference-only: even a successful call would alter machine state or open UI.
#[test]
fn communication_state_changing_and_ui_bindings_are_available() {
    let _ = (
        CommConfigDialogA,
        CommConfigDialogW,
        SetDefaultCommConfigA,
        SetDefaultCommConfigW,
    );
}

#[test]
fn communication_dcb_and_timeout_parsers_execute() {
    unsafe {
        let mut dcb = DCB {
            DCBlength: size_of::<DCB>() as u32,
            ..DCB::default()
        };
        assert_eq!(
            BuildCommDCBA(
                c"baud=9600 parity=N data=8 stop=1".as_ptr().cast(),
                &raw mut dcb
            ),
            1
        );
        assert_eq!(dcb.BaudRate, 9600);
        assert_eq!(dcb.ByteSize, 8);

        let wide_definition = wide("baud=19200 parity=E data=7 stop=1");
        assert_eq!(BuildCommDCBW(wide_definition.as_ptr(), &raw mut dcb), 1);
        assert_eq!(dcb.BaudRate, 19200);
        assert_eq!(dcb.ByteSize, 7);

        let mut timeouts = COMMTIMEOUTS::default();
        assert_eq!(
            BuildCommDCBAndTimeoutsA(
                c"baud=38400 data=8 to=on".as_ptr().cast(),
                &raw mut dcb,
                &raw mut timeouts,
            ),
            1
        );
        assert_eq!(dcb.BaudRate, 38400);
        assert_eq!(
            BuildCommDCBAndTimeoutsW(wide_definition.as_ptr(), &raw mut dcb, &raw mut timeouts),
            1
        );
        assert_eq!(dcb.BaudRate, 19200);

        assert_eq!(
            BuildCommDCBA(c"not-a-valid-control-string".as_ptr().cast(), &raw mut dcb),
            0
        );
        assert_eq!(
            BuildCommDCBW(wide("not-a-valid-control-string").as_ptr(), &raw mut dcb),
            0
        );
    }
}

#[test]
fn communication_port_enumeration_and_invalid_handle_error_paths_execute() {
    unsafe {
        let mut ports = [0u32; 16];
        let mut found = 0;
        let ports_result = GetCommPorts(ports.as_mut_ptr(), ports.len() as u32, &raw mut found);
        eprintln!(
            "GetCommPorts result {ports_result} found {found} first {:x?}",
            &ports[..ports.len().min(found as usize)]
        );

        let invalid_port = OpenCommPort(u32::MAX, 0, 0);
        assert!(invalid_port.is_null() || invalid_port == INVALID_HANDLE_VALUE);
        if !invalid_port.is_null() && invalid_port != INVALID_HANDLE_VALUE {
            CloseHandle(invalid_port);
        }

        let null = ptr::null_mut();
        let mut errors = 0;
        let mut stat = COMSTAT::default();
        let mut mask = 0;
        let mut modem = 0;
        let mut properties = COMMPROP::default();
        let mut dcb = DCB {
            DCBlength: size_of::<DCB>() as u32,
            ..DCB::default()
        };
        let mut timeouts = COMMTIMEOUTS::default();
        let mut config = COMMCONFIG {
            dwSize: size_of::<COMMCONFIG>() as u32,
            ..COMMCONFIG::default()
        };
        let mut config_size = config.dwSize;
        let mut overlapped = OVERLAPPED::default();

        assert_eq!(ClearCommBreak(null), 0);
        assert_eq!(ClearCommError(null, &raw mut errors, &raw mut stat), 0);
        assert_eq!(SetupComm(null, 4096, 4096), 0);
        assert_eq!(EscapeCommFunction(null, 0), 0);
        assert_eq!(
            GetCommConfig(null, &raw mut config, &raw mut config_size),
            0
        );
        assert_eq!(GetCommMask(null, &raw mut mask), 0);
        assert_eq!(GetCommProperties(null, &raw mut properties), 0);
        assert_eq!(GetCommModemStatus(null, &raw mut modem), 0);
        assert_eq!(GetCommState(null, &raw mut dcb), 0);
        assert_eq!(GetCommTimeouts(null, &raw mut timeouts), 0);
        assert_eq!(PurgeComm(null, 0), 0);
        assert_eq!(SetCommBreak(null), 0);
        assert_eq!(SetCommConfig(null, &raw const config, config.dwSize), 0);
        assert_eq!(SetCommMask(null, 0), 0);
        assert_eq!(SetCommState(null, &raw const dcb), 0);
        assert_eq!(SetCommTimeouts(null, &raw const timeouts), 0);
        assert_eq!(TransmitCommChar(null, 0), 0);
        assert_eq!(WaitCommEvent(null, &raw mut mask, &raw mut overlapped), 0);
    }
}

#[test]
fn communication_default_config_missing_port_error_paths_execute() {
    unsafe {
        let name_a = c"COM999";
        let name_w = wide("COM999");
        let mut config = COMMCONFIG {
            dwSize: size_of::<COMMCONFIG>() as u32,
            ..COMMCONFIG::default()
        };
        let mut config_size = config.dwSize;
        assert_eq!(
            GetDefaultCommConfigA(
                name_a.as_ptr().cast(),
                &raw mut config,
                &raw mut config_size
            ),
            0
        );
        assert_eq!(
            GetDefaultCommConfigW(name_w.as_ptr(), &raw mut config, &raw mut config_size),
            0
        );
    }
}
