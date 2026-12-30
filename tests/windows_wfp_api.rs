#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// NetworkManagement.WindowsFilteringPlatform (186) — engine lifecycle positive round trip
// (rpc-authn-winnt); engine-less validation uniform fwp-specific 0x8032001c dominant exact (158).

use windows_sys::Win32::NetworkManagement::WindowsFilteringPlatform::*;

#[test]
fn wfp_engine_lifecycle_positive() {
    unsafe {
        // machine truth (ctypes-cracked): engine open with rpc-authn-winnt positive genuine
        // handle — the filtering engine is genuinely present; close positive round trip
        let mut engine: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmEngineOpen0(std::ptr::null(), 10, std::ptr::null_mut(), std::ptr::null(), &mut engine);
        assert_eq!(r, 0, "machine truth: engine open positive — filtering engine genuinely present");
        assert!(!engine.is_null(), "machine truth: engine handle genuine non-null");
        assert_eq!(FwpmEngineClose0(engine), 0, "machine truth: engine close positive — lifecycle round trip");
    }
}

#[test]
fn wfp_validation_surface_exact() {
    unsafe {
        assert_eq!(FwpmCalloutAdd0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutAdd0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmCalloutCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmCalloutDeleteById0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutDeleteById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmCalloutDeleteByKey0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutDeleteByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmCalloutEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmCalloutGetById0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutGetById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmCalloutGetByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutGetByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmCalloutGetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutGetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmCalloutSetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutSetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmCalloutSubscribeChanges0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutSubscribeChanges0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmCalloutSubscriptionsGet0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmCalloutSubscriptionsGet0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmConnectionCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmConnectionCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmConnectionEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmConnectionEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmConnectionGetById0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmConnectionGetById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmConnectionGetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmConnectionGetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmConnectionSetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmConnectionSetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmConnectionSubscribe0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmConnectionSubscribe0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmDynamicKeywordSubscribe0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmDynamicKeywordSubscribe0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmEngineGetOption0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmEngineGetOption0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmEngineGetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmEngineGetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmEngineSetOption0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmEngineSetOption0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmEngineSetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmEngineSetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterAdd0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterAdd0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterDeleteById0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterDeleteById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterDeleteByKey0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterDeleteByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterGetById0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterGetById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterGetByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterGetByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterGetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterGetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterSetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterSetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterSubscribeChanges0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterSubscribeChanges0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmFilterSubscriptionsGet0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmFilterSubscriptionsGet0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmGetAppIdFromFileName0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmGetAppIdFromFileName0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmIPsecTunnelAdd0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmIPsecTunnelAdd0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmIPsecTunnelAdd1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmIPsecTunnelAdd1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmIPsecTunnelAdd2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmIPsecTunnelAdd2 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmIPsecTunnelAdd3(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmIPsecTunnelAdd3 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmIPsecTunnelDeleteByKey0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmIPsecTunnelDeleteByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmLayerCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmLayerCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmLayerEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmLayerEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmLayerGetById0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmLayerGetById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmLayerGetByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmLayerGetByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmLayerGetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmLayerGetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmLayerSetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmLayerSetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventEnum1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventEnum1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventEnum2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventEnum2 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventEnum3(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventEnum3 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventEnum4(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventEnum4 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventEnum5(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventEnum5 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventSubscribe0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventSubscribe0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventSubscribe1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventSubscribe1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventSubscribe2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventSubscribe2 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventSubscribe3(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventSubscribe3 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventSubscribe4(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventSubscribe4 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventSubscriptionsGet0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventSubscriptionsGet0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventsGetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventsGetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmNetEventsSetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmNetEventsSetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderAdd0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderAdd0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextAdd0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextAdd0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextAdd1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextAdd1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextAdd2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextAdd2 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextAdd3(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextAdd3 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextDeleteById0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextDeleteById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextDeleteByKey0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextDeleteByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextEnum1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextEnum1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextEnum2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextEnum2 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextEnum3(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextEnum3 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextGetById0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextGetById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextGetById1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextGetById1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextGetById2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextGetById2 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextGetById3(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextGetById3 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextGetByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextGetByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextGetByKey1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextGetByKey1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextGetByKey2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextGetByKey2 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextGetByKey3(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextGetByKey3 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextGetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextGetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextSetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextSetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextSubscribeChanges0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextSubscribeChanges0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderContextSubscriptionsGet0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderContextSubscriptionsGet0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderDeleteByKey0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderDeleteByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderGetByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderGetByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderGetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderGetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderSetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderSetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderSubscribeChanges0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderSubscribeChanges0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmProviderSubscriptionsGet0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmProviderSubscriptionsGet0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSessionCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSessionCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSessionEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSessionEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSubLayerAdd0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSubLayerAdd0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSubLayerCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSubLayerCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSubLayerDeleteByKey0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSubLayerDeleteByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSubLayerEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSubLayerEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSubLayerGetByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSubLayerGetByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSubLayerGetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSubLayerGetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSubLayerSetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSubLayerSetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSubLayerSubscribeChanges0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSubLayerSubscribeChanges0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSubLayerSubscriptionsGet0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSubLayerSubscriptionsGet0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSystemPortsGet0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSystemPortsGet0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmSystemPortsSubscribe0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmSystemPortsSubscribe0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmTransactionAbort0(std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmTransactionAbort0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmTransactionBegin0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmTransactionBegin0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmTransactionCommit0(std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmTransactionCommit0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmvSwitchEventSubscribe0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmvSwitchEventSubscribe0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmvSwitchEventsGetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmvSwitchEventsGetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(FwpmvSwitchEventsSetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: FwpmvSwitchEventsSetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecDospGetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecDospGetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecDospGetStatistics0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecDospGetStatistics0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecDospSetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecDospSetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecDospStateCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecDospStateCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecDospStateEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecDospStateEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecGetStatistics0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecGetStatistics0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecGetStatistics1(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecGetStatistics1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecKeyManagerAddAndRegister0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecKeyManagerAddAndRegister0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecKeyManagerGetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecKeyManagerGetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecKeyManagerSetSecurityInfoByKey0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecKeyManagerSetSecurityInfoByKey0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecKeyManagersGet0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecKeyManagersGet0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextAddInbound0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextAddInbound0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextAddInbound1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextAddInbound1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextAddOutbound0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextAddOutbound0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextAddOutbound1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextAddOutbound1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextCreate0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextCreate0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextCreate1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextCreate1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextDeleteById0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextDeleteById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextEnum1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextEnum1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextExpire0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextExpire0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextGetById0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextGetById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextGetById1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextGetById1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextGetSpi0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextGetSpi0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextGetSpi1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextGetSpi1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextSetSpi0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80320035, "machine truth: IPsecSaContextSetSpi0 null-shape outcome 0x80320035 exact (ctypes-probed)");
        assert_eq!(IPsecSaContextSubscribe0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextSubscribe0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextSubscriptionsGet0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextSubscriptionsGet0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaContextUpdate0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaContextUpdate0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaDbGetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaDbGetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaDbSetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaDbSetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IPsecSaEnum1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IPsecSaEnum1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextGetStatistics0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextGetStatistics0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextGetStatistics1(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextGetStatistics1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextSaCreateEnumHandle0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextSaCreateEnumHandle0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextSaDbGetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextSaDbGetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextSaDbSetSecurityInfo0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextSaDbSetSecurityInfo0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextSaDeleteById0(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextSaDeleteById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextSaEnum0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextSaEnum0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextSaEnum1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextSaEnum1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextSaEnum2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextSaEnum2 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextSaGetById0(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextSaGetById0 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextSaGetById1(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextSaGetById1 null-shape outcome 0x8032001c exact (ctypes-probed)");
        assert_eq!(IkeextSaGetById2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8032001c, "machine truth: IkeextSaGetById2 null-shape outcome 0x8032001c exact (ctypes-probed)");
    }
}

#[test]
fn wfp_validation_surface_positional() {
    unsafe {
        let vv_fwpmcalloutdestroyenumhandle0 = FwpmCalloutDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmcalloutdestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmcalloutunsubscribechanges0 = FwpmCalloutUnsubscribeChanges0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmcalloutunsubscribechanges0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmconnectiondestroyenumhandle0 = FwpmConnectionDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmconnectiondestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmconnectionunsubscribe0 = FwpmConnectionUnsubscribe0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmconnectionunsubscribe0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmdynamickeywordunsubscribe0 = FwpmDynamicKeywordUnsubscribe0(std::mem::zeroed());
        let _ = vv_fwpmdynamickeywordunsubscribe0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmfilterdestroyenumhandle0 = FwpmFilterDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmfilterdestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmfilterunsubscribechanges0 = FwpmFilterUnsubscribeChanges0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmfilterunsubscribechanges0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmfreememory0 = FwpmFreeMemory0(std::mem::zeroed());
        let _ = vv_fwpmfreememory0; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_fwpmlayerdestroyenumhandle0 = FwpmLayerDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmlayerdestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmneteventdestroyenumhandle0 = FwpmNetEventDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmneteventdestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmneteventunsubscribe0 = FwpmNetEventUnsubscribe0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmneteventunsubscribe0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmprovidercontextdestroyenumhandle0 = FwpmProviderContextDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmprovidercontextdestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmprovidercontextunsubscribechanges0 = FwpmProviderContextUnsubscribeChanges0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmprovidercontextunsubscribechanges0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmproviderdestroyenumhandle0 = FwpmProviderDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmproviderdestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmproviderunsubscribechanges0 = FwpmProviderUnsubscribeChanges0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmproviderunsubscribechanges0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmsessiondestroyenumhandle0 = FwpmSessionDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmsessiondestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmsublayerdestroyenumhandle0 = FwpmSubLayerDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmsublayerdestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmsublayerunsubscribechanges0 = FwpmSubLayerUnsubscribeChanges0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmsublayerunsubscribechanges0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmsystemportsunsubscribe0 = FwpmSystemPortsUnsubscribe0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmsystemportsunsubscribe0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fwpmvswitcheventunsubscribe0 = FwpmvSwitchEventUnsubscribe0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fwpmvswitcheventunsubscribe0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ipsecdospstatedestroyenumhandle0 = IPsecDospStateDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ipsecdospstatedestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ipseckeymanagerunregisteranddelete0 = IPsecKeyManagerUnregisterAndDelete0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ipseckeymanagerunregisteranddelete0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ipsecsacontextdestroyenumhandle0 = IPsecSaContextDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ipsecsacontextdestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ipsecsacontextunsubscribe0 = IPsecSaContextUnsubscribe0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ipsecsacontextunsubscribe0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ipsecsadestroyenumhandle0 = IPsecSaDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ipsecsadestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ikeextsadestroyenumhandle0 = IkeextSaDestroyEnumHandle0(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ikeextsadestroyenumhandle0; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

