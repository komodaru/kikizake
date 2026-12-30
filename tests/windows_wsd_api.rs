#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Devices.WebServicesOnDevices (32) — validation machine truths exact; device
// host/proxy creation needs network discovery context so validation is the honest layer.

use windows_sys::Win32::Devices::WebServicesOnDevices::*;

#[test]
fn wsd_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): invalid-parameter dominates the creation
        // machinery; e-pointer for the message/attachment factories
        WSDAttachLinkedMemory(std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSDAttachLinkedMemory void invocation null-shape completes (ctypes-probed)
        assert_eq!(WSDCreateDeviceHost(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDCreateDeviceHost null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDCreateDeviceHost2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDCreateDeviceHost2 null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDCreateDeviceHostAdvanced(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDCreateDeviceHostAdvanced null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDCreateDeviceProxy(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDCreateDeviceProxy null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDCreateDeviceProxy2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDCreateDeviceProxy2 null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDCreateDeviceProxyAdvanced(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDCreateDeviceProxyAdvanced null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDCreateDiscoveryPublisher(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDCreateDiscoveryPublisher null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDCreateDiscoveryPublisher2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: WSDCreateDiscoveryPublisher2 null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WSDCreateHttpAddress(std::mem::zeroed()) as u32, 0x80004003, "machine truth: WSDCreateHttpAddress null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WSDCreateHttpMessageParameters(std::mem::zeroed()) as u32, 0x80004003, "machine truth: WSDCreateHttpMessageParameters null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WSDCreateOutboundAttachment(std::mem::zeroed()) as u32, 0x80004003, "machine truth: WSDCreateOutboundAttachment null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WSDCreateUdpAddress(std::mem::zeroed()) as u32, 0x80004003, "machine truth: WSDCreateUdpAddress null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WSDCreateUdpMessageParameters(std::mem::zeroed()) as u32, 0x80004003, "machine truth: WSDCreateUdpMessageParameters null-shape outcome 0x80004003 exact (ctypes-probed)");
        WSDDetachLinkedMemory(std::mem::zeroed());
        // machine truth: WSDDetachLinkedMemory void invocation null-shape completes (ctypes-probed)
        WSDFreeLinkedMemory(std::mem::zeroed());
        // machine truth: WSDFreeLinkedMemory void invocation null-shape completes (ctypes-probed)
        assert_eq!(WSDGenerateFault(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDGenerateFault null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDGenerateFaultEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDGenerateFaultEx null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDGetConfigurationOption(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDGetConfigurationOption null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDSetConfigurationOption(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDSetConfigurationOption null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDUriDecode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDUriDecode null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDUriEncode(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDUriEncode null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDXMLAddChild(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDXMLAddChild null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDXMLAddSibling(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDXMLAddSibling null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDXMLBuildAnyForSingleElement(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDXMLBuildAnyForSingleElement null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDXMLCleanupElement(std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDXMLCleanupElement null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDXMLCreateContext(std::mem::zeroed()) as u32, 0x80004003, "machine truth: WSDXMLCreateContext null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(WSDXMLGetNameFromBuiltinNamespace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDXMLGetNameFromBuiltinNamespace null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WSDXMLGetValueFromAny(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WSDXMLGetValueFromAny null-shape outcome 0x80070057 exact (ctypes-probed)");
        let vv_wsdallocatelinkedmemory = WSDAllocateLinkedMemory(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wsdallocatelinkedmemory; // machine truth: null-shape invocation completes; outcome register-content (ctypes-probed)
    }
}

#[test]
fn wsd_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    for case in [
        "WSDCreateDiscoveryProvider",
        "WSDCreateDiscoveryProvider2",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wsd_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            _ => {}
        }
    }
    // machine truth (direct-verified correct-shape): both discovery-provider creation shapes genuinely crash
    assert_eq!(crashed.len(), 2, "machine truth: discovery-provider null-shape crash class genuine (correct-shape-verified)");
}

#[test]
fn wsd_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "WSDCreateDiscoveryProvider" => {
                let _ = WSDCreateDiscoveryProvider(std::mem::zeroed(), std::mem::zeroed());
            }
            "WSDCreateDiscoveryProvider2" => {
                let _ = WSDCreateDiscoveryProvider2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
