#![cfg(windows)]

use std::mem::size_of;

use windows_sys::Win32::System::EventNotificationService::{
    IsDestinationReachableA, IsDestinationReachableW, IsNetworkAlive, QOCINFO,
};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn sens_network_alive_and_destination_quality_queries_execute() {
    unsafe {
        let mut alive_flags = 0;
        let _alive = IsNetworkAlive(&raw mut alive_flags);

        let destination_ansi = b"www.microsoft.com\0";
        let destination_wide = wide("www.microsoft.com");
        let mut ansi_qos = QOCINFO {
            dwSize: size_of::<QOCINFO>() as u32,
            ..QOCINFO::default()
        };
        let mut wide_qos = QOCINFO {
            dwSize: size_of::<QOCINFO>() as u32,
            ..QOCINFO::default()
        };
        let reachable_ansi = IsDestinationReachableA(destination_ansi.as_ptr(), &raw mut ansi_qos);
        let reachable_wide = IsDestinationReachableW(destination_wide.as_ptr(), &raw mut wide_qos);
        assert!(matches!(reachable_ansi, 0 | 1));
        assert!(matches!(reachable_wide, 0 | 1));
    }
}
