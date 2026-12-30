#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security.EnterpriseData (13) — enterprise-data-protection validation exact:
// invalid-param 0x80070057 dominant 7 / srp state tier 0x8007139f.

use windows_sys::Win32::Security::EnterpriseData::*;

#[test]
fn edp_validation_surface_exact() {
    unsafe {
        assert_eq!(ProtectFileToEnterpriseIdentity(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ProtectFileToEnterpriseIdentity null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SrpCloseThreadNetworkContext(std::mem::zeroed()) as u32, 0x80070057, "machine truth: SrpCloseThreadNetworkContext null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SrpCreateThreadNetworkContext(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SrpCreateThreadNetworkContext null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SrpDisablePermissiveModeFileEncryption() as u32, 0x8007139f, "machine truth: SrpDisablePermissiveModeFileEncryption null-shape outcome 0x8007139f exact (ctypes-probed)");
        assert_eq!(SrpDoesPolicyAllowAppExecution(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SrpDoesPolicyAllowAppExecution null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SrpEnablePermissiveModeFileEncryption(std::mem::zeroed()) as u32, 0x8007139f, "machine truth: SrpEnablePermissiveModeFileEncryption null-shape outcome 0x8007139f exact (ctypes-probed)");
        assert_eq!(SrpGetEnterpriseIds(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SrpGetEnterpriseIds null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SrpGetEnterprisePolicy(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SrpGetEnterprisePolicy null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(SrpIsTokenService(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0000008, "machine truth: SrpIsTokenService null-shape outcome 0xc0000008 exact (ctypes-probed)");
        assert_eq!(SrpSetTokenEnterpriseId(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SrpSetTokenEnterpriseId null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(UnprotectFile(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706f4, "machine truth: UnprotectFile null-shape outcome 0x800706f4 exact (ctypes-probed)");
    }
}

#[test]
fn edp_validation_surface_positional() {
    unsafe {
        let vv_srphostinginitialize = SrpHostingInitialize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_srphostinginitialize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_srphostingterminate = SrpHostingTerminate(std::mem::zeroed());
        let _ = vv_srphostingterminate; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
    }
}

