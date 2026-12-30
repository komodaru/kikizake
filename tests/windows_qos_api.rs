#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// NetworkManagement.QoS (31) — qwave handle lifecycle positive round trip;
// traffic.dll validates uniform 0x6e; BOOL-false zero-shape exact outcomes.

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::NetworkManagement::QoS::*;

#[test]
fn qwave_handle_lifecycle_positive() {
    unsafe {
        // machine truth (ctypes-cracked): genuine handle creation positive TRUE round trip
        let mut ver = QOS_VERSION { MajorVersion: 1, MinorVersion: 0 };
        let mut hqos: HANDLE = std::ptr::null_mut();
        let r = QOSCreateHandle(&mut ver, &mut hqos);
        assert_eq!(r, 1, "machine truth: qos handle creation positive TRUE");
        assert!(!hqos.is_null(), "machine truth: genuine qos handle non-null");
        // machine truth: start-tracking with null destination rejects FALSE even on a genuine handle
        assert_eq!(QOSStartTrackingClient(hqos, std::ptr::null_mut(), 0), 0, "machine truth: valid-handle null-dest rejects FALSE exactly (ctypes-probed)");
        let rc = QOSCloseHandle(hqos);
        assert_eq!(rc, 1, "machine truth: close on the genuine handle positive TRUE — full lifecycle round trip");
    }
}

#[test]
fn qos_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): traffic.dll validates uniform 0x6e open-failed;
        // qwave zero-shape BOOL outcomes exact
        assert_eq!(QOSAddSocketToFlow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: QOSAddSocketToFlow null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(QOSCancel(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: QOSCancel null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(QOSEnumerateFlows(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: QOSEnumerateFlows null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(QOSNotifyFlow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: QOSNotifyFlow null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(QOSQueryFlow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: QOSQueryFlow null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(QOSRemoveSocketFromFlow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: QOSRemoveSocketFromFlow null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(QOSSetFlow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: QOSSetFlow null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(QOSStopTrackingClient(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: QOSStopTrackingClient null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(TcAddFilter(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcAddFilter null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcAddFlow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcAddFlow null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcCloseInterface(std::mem::zeroed()) as u32, 110, "machine truth: TcCloseInterface null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcDeleteFilter(std::mem::zeroed()) as u32, 110, "machine truth: TcDeleteFilter null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcDeleteFlow(std::mem::zeroed()) as u32, 110, "machine truth: TcDeleteFlow null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcDeregisterClient(std::mem::zeroed()) as u32, 110, "machine truth: TcDeregisterClient null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcEnumerateFlows(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcEnumerateFlows null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcEnumerateInterfaces(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcEnumerateInterfaces null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcGetFlowNameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcGetFlowNameA null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcGetFlowNameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcGetFlowNameW null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcModifyFlow(std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcModifyFlow null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcOpenInterfaceA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: TcOpenInterfaceA null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(TcOpenInterfaceW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcOpenInterfaceW null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcQueryFlowA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: TcQueryFlowA null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(TcQueryFlowW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: TcQueryFlowW null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(TcQueryInterface(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcQueryInterface null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcRegisterClient(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcRegisterClient null-shape outcome 110 exact (ctypes-probed)");
        assert_eq!(TcSetFlowA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: TcSetFlowA null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(TcSetFlowW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: TcSetFlowW null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(TcSetInterface(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 110, "machine truth: TcSetInterface null-shape outcome 110 exact (ctypes-probed)");
    }
}
