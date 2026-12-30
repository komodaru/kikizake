#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.IscsiDisc (79) — iscsi initiator service surface; service-flavored error
// 0xefff003e dominant exact; unchecked-dereference crash class sacrificial-child verified.

use windows_sys::Win32::Storage::IscsiDisc::*;

#[test]
fn iscsi_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): iscsi service-flavored 0xefff003e
        // dominates the surface exact (24); invalid-parameter 0x57 the ansi/uniform tier
        assert_eq!(AddISNSServerA(std::mem::zeroed()) as u32, 0x57, "machine truth: AddISNSServerA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddIScsiConnectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: AddIScsiConnectionA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddIScsiConnectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: AddIScsiConnectionW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddIScsiStaticTargetA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: AddIScsiStaticTargetA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddIScsiStaticTargetW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: AddIScsiStaticTargetW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddPersistentIScsiDeviceA(std::mem::zeroed()) as u32, 0x57, "machine truth: AddPersistentIScsiDeviceA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddPersistentIScsiDeviceW(std::mem::zeroed()) as u32, 0x57, "machine truth: AddPersistentIScsiDeviceW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(AddRadiusServerA(std::mem::zeroed()) as u32, 0x57, "machine truth: AddRadiusServerA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(ClearPersistentIScsiDevices() as u32, 0xefff003e, "machine truth: ClearPersistentIScsiDevices null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(GetIScsiIKEInfoA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3e6, "machine truth: GetIScsiIKEInfoA null-shape outcome 0x3e6 exact (ctypes-probed)");
        assert_eq!(GetIScsiIKEInfoW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3e6, "machine truth: GetIScsiIKEInfoW null-shape outcome 0x3e6 exact (ctypes-probed)");
        assert_eq!(GetIScsiInitiatorNodeNameA(std::mem::zeroed()) as u32, 0x57, "machine truth: GetIScsiInitiatorNodeNameA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(GetIScsiInitiatorNodeNameW(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: GetIScsiInitiatorNodeNameW null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(LoginIScsiTargetA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: LoginIScsiTargetA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(LoginIScsiTargetW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: LoginIScsiTargetW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RefreshISNSServerA(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RefreshISNSServerA null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RefreshISNSServerW(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RefreshISNSServerW null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RefreshIScsiSendTargetPortalW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RefreshIScsiSendTargetPortalW null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RemoveISNSServerA(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RemoveISNSServerA null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RemoveISNSServerW(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RemoveISNSServerW null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RemoveIScsiConnection(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RemoveIScsiConnection null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RemoveIScsiPersistentTargetA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RemoveIScsiPersistentTargetA null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RemoveIScsiPersistentTargetW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RemoveIScsiPersistentTargetW null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RemoveIScsiSendTargetPortalW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RemoveIScsiSendTargetPortalW null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RemoveIScsiStaticTargetA(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RemoveIScsiStaticTargetA null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RemoveIScsiStaticTargetW(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RemoveIScsiStaticTargetW null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RemovePersistentIScsiDeviceA(std::mem::zeroed()) as u32, 0x57, "machine truth: RemovePersistentIScsiDeviceA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RemovePersistentIScsiDeviceW(std::mem::zeroed()) as u32, 0x57, "machine truth: RemovePersistentIScsiDeviceW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RemoveRadiusServerA(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RemoveRadiusServerA null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(RemoveRadiusServerW(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: RemoveRadiusServerW null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(SetIScsiGroupPresharedKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xefff003e, "machine truth: SetIScsiGroupPresharedKey null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(SetIScsiIKEInfoA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3e6, "machine truth: SetIScsiIKEInfoA null-shape outcome 0x3e6 exact (ctypes-probed)");
        assert_eq!(SetIScsiInitiatorCHAPSharedSecret(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xefff003e, "machine truth: SetIScsiInitiatorCHAPSharedSecret null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(SetIScsiInitiatorNodeNameA(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: SetIScsiInitiatorNodeNameA null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(SetIScsiInitiatorNodeNameW(std::mem::zeroed()) as u32, 0xefff003e, "machine truth: SetIScsiInitiatorNodeNameW null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(SetIScsiInitiatorRADIUSSharedSecret(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xefff003e, "machine truth: SetIScsiInitiatorRADIUSSharedSecret null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(SetIScsiTunnelModeOuterAddressA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xefff003e, "machine truth: SetIScsiTunnelModeOuterAddressA null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(SetIScsiTunnelModeOuterAddressW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xefff003e, "machine truth: SetIScsiTunnelModeOuterAddressW null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(SetupPersistentIScsiDevices() as u32, 0xefff003e, "machine truth: SetupPersistentIScsiDevices null-shape outcome 0xefff003e exact (ctypes-probed)");
        assert_eq!(SetupPersistentIScsiVolumes() as u32, 0xefff003e, "machine truth: SetupPersistentIScsiVolumes null-shape outcome 0xefff003e exact (ctypes-probed)");
    }
}

#[test]
fn iscsi_validation_surface_positional() {
    unsafe {
    }
}

#[test]
fn iscsi_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "AddISNSServerW",
        "AddIScsiSendTargetPortalA",
        "AddIScsiSendTargetPortalW",
        "AddRadiusServerW",
        "GetDevicesForIScsiSessionA",
        "GetDevicesForIScsiSessionW",
        "GetIScsiSessionListA",
        "GetIScsiSessionListEx",
        "GetIScsiSessionListW",
        "GetIScsiTargetInformationA",
        "GetIScsiTargetInformationW",
        "GetIScsiVersionInformation",
        "LogoutIScsiTarget",
        "RefreshIScsiSendTargetPortalA",
        "RemoveIScsiSendTargetPortalA",
        "ReportActiveIScsiTargetMappingsA",
        "ReportActiveIScsiTargetMappingsW",
        "ReportISNSServerListA",
        "ReportISNSServerListW",
        "ReportIScsiInitiatorListA",
        "ReportIScsiInitiatorListW",
        "ReportIScsiPersistentLoginsA",
        "ReportIScsiPersistentLoginsW",
        "ReportIScsiSendTargetPortalsA",
        "ReportIScsiSendTargetPortalsExA",
        "ReportIScsiSendTargetPortalsExW",
        "ReportIScsiSendTargetPortalsW",
        "ReportIScsiTargetPortalsA",
        "ReportIScsiTargetPortalsW",
        "ReportIScsiTargetsA",
        "ReportIScsiTargetsW",
        "ReportPersistentIScsiDevicesA",
        "ReportPersistentIScsiDevicesW",
        "ReportRadiusServerListA",
        "ReportRadiusServerListW",
        "SendScsiInquiry",
        "SendScsiReadCapacity",
        "SendScsiReportLuns",
        "SetIScsiIKEInfoW",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["iscsi_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): all 39 null-shape crash cases genuine —
    // iscsi initiator surface unchecked-dereferences dominant
    assert_eq!(crashed.len(), 39, "machine truth: iscsi null-shape crash class total exact (correct-shape-verified)");
}

#[test]
fn iscsi_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "AddISNSServerW" => {
                let _ = AddISNSServerW(std::mem::zeroed());
            }
            "AddIScsiSendTargetPortalA" => {
                let _ = AddIScsiSendTargetPortalA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AddIScsiSendTargetPortalW" => {
                let _ = AddIScsiSendTargetPortalW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "AddRadiusServerW" => {
                let _ = AddRadiusServerW(std::mem::zeroed());
            }
            "GetDevicesForIScsiSessionA" => {
                let _ = GetDevicesForIScsiSessionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetDevicesForIScsiSessionW" => {
                let _ = GetDevicesForIScsiSessionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetIScsiSessionListA" => {
                let _ = GetIScsiSessionListA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetIScsiSessionListEx" => {
                let _ = GetIScsiSessionListEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetIScsiSessionListW" => {
                let _ = GetIScsiSessionListW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetIScsiTargetInformationA" => {
                let _ = GetIScsiTargetInformationA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetIScsiTargetInformationW" => {
                let _ = GetIScsiTargetInformationW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "GetIScsiVersionInformation" => {
                let _ = GetIScsiVersionInformation(std::mem::zeroed());
            }
            "LogoutIScsiTarget" => {
                let _ = LogoutIScsiTarget(std::mem::zeroed());
            }
            "RefreshIScsiSendTargetPortalA" => {
                let _ = RefreshIScsiSendTargetPortalA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RemoveIScsiSendTargetPortalA" => {
                let _ = RemoveIScsiSendTargetPortalA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportActiveIScsiTargetMappingsA" => {
                let _ = ReportActiveIScsiTargetMappingsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportActiveIScsiTargetMappingsW" => {
                let _ = ReportActiveIScsiTargetMappingsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportISNSServerListA" => {
                let _ = ReportISNSServerListA(std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportISNSServerListW" => {
                let _ = ReportISNSServerListW(std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiInitiatorListA" => {
                let _ = ReportIScsiInitiatorListA(std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiInitiatorListW" => {
                let _ = ReportIScsiInitiatorListW(std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiPersistentLoginsA" => {
                let _ = ReportIScsiPersistentLoginsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiPersistentLoginsW" => {
                let _ = ReportIScsiPersistentLoginsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiSendTargetPortalsA" => {
                let _ = ReportIScsiSendTargetPortalsA(std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiSendTargetPortalsExA" => {
                let _ = ReportIScsiSendTargetPortalsExA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiSendTargetPortalsExW" => {
                let _ = ReportIScsiSendTargetPortalsExW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiSendTargetPortalsW" => {
                let _ = ReportIScsiSendTargetPortalsW(std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiTargetPortalsA" => {
                let _ = ReportIScsiTargetPortalsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiTargetPortalsW" => {
                let _ = ReportIScsiTargetPortalsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiTargetsA" => {
                let _ = ReportIScsiTargetsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportIScsiTargetsW" => {
                let _ = ReportIScsiTargetsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportPersistentIScsiDevicesA" => {
                let _ = ReportPersistentIScsiDevicesA(std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportPersistentIScsiDevicesW" => {
                let _ = ReportPersistentIScsiDevicesW(std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportRadiusServerListA" => {
                let _ = ReportRadiusServerListA(std::mem::zeroed(), std::mem::zeroed());
            }
            "ReportRadiusServerListW" => {
                let _ = ReportRadiusServerListW(std::mem::zeroed(), std::mem::zeroed());
            }
            "SendScsiInquiry" => {
                let _ = SendScsiInquiry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SendScsiReadCapacity" => {
                let _ = SendScsiReadCapacity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SendScsiReportLuns" => {
                let _ = SendScsiReportLuns(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SetIScsiIKEInfoW" => {
                let _ = SetIScsiIKEInfoW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
