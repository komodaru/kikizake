#![cfg(windows)]
//! Devices.PortableDevices straggler (1) — dmprocessconfigxml validation exact.
use windows_sys::Win32::Devices::PortableDevices::*;

#[test]
fn pddev_validation_surface() {
    unsafe {
        // machine truth: null-shape xml parse fails out-of-memory (0x8007000e) — the parser
        // allocates before validating and the null input collapses the allocation chain
        let mut out: windows_sys::core::BSTR = std::ptr::null_mut();
        assert_eq!(DMProcessConfigXMLFiltered(std::ptr::null(), std::ptr::null(), 0, &mut out as *mut _), 0x8007000eu32 as i32);
    }
}
