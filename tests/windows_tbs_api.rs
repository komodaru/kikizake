#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.TpmBaseServices (14) — tpm presence positive true census; context-creation
// genuinely rejects 0x8028400f (presence/usability divergence honest machine truth);
// tbs-specific validation tiers exact.

use windows_sys::Win32::System::TpmBaseServices::*;

#[test]
fn tbs_tpm_presence_positive() {
    unsafe {
        // machine truth (ctypes-cracked): tpm presence check positive true —
        // but context creation genuinely rejects 0x8028400f on this machine
        // (emulated/firmware-tpm absent layer — presence and usability diverge)
        assert_ne!(Tbsi_Is_Tpm_Present(), 0, "machine truth: tpm presence census positive true");
    }
}

#[test]
fn tbs_validation_surface_exact() {
    unsafe {
        assert_eq!(GetDeviceID(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetDeviceID null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(Tbsi_Context_Create(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80284002, "machine truth: Tbsi_Context_Create null-shape outcome 0x80284002 exact (ctypes-probed)");
        assert_eq!(Tbsi_Create_Windows_Key(std::mem::zeroed()) as u32, 0x80284002, "machine truth: Tbsi_Create_Windows_Key null-shape outcome 0x80284002 exact (ctypes-probed)");
        assert_eq!(Tbsi_GetDeviceInfo(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80284002, "machine truth: Tbsi_GetDeviceInfo null-shape outcome 0x80284002 exact (ctypes-probed)");
        assert_eq!(Tbsi_Get_OwnerAuth(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80284003, "machine truth: Tbsi_Get_OwnerAuth null-shape outcome 0x80284003 exact (ctypes-probed)");
        assert_eq!(Tbsi_Get_TCG_Log(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80284003, "machine truth: Tbsi_Get_TCG_Log null-shape outcome 0x80284003 exact (ctypes-probed)");
        assert_eq!(Tbsi_Get_TCG_Log_Ex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80284002, "machine truth: Tbsi_Get_TCG_Log_Ex null-shape outcome 0x80284002 exact (ctypes-probed)");
        assert_eq!(Tbsi_Physical_Presence_Command(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80284002, "machine truth: Tbsi_Physical_Presence_Command null-shape outcome 0x80284002 exact (ctypes-probed)");
        assert_eq!(Tbsi_Revoke_Attestation() as u32, 0x80284012, "machine truth: Tbsi_Revoke_Attestation null-shape outcome 0x80284012 exact (ctypes-probed)");
        assert_eq!(Tbsip_Cancel_Commands(std::mem::zeroed()) as u32, 0x80284004, "machine truth: Tbsip_Cancel_Commands null-shape outcome 0x80284004 exact (ctypes-probed)");
        assert_eq!(Tbsip_Context_Close(std::mem::zeroed()) as u32, 0x80284004, "machine truth: Tbsip_Context_Close null-shape outcome 0x80284004 exact (ctypes-probed)");
        assert_eq!(Tbsip_Submit_Command(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80284003, "machine truth: Tbsip_Submit_Command null-shape outcome 0x80284003 exact (ctypes-probed)");
    }
}

#[test]
fn tbs_validation_surface_positional() {
    unsafe {
        let vv_getdeviceidstring = GetDeviceIDString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_getdeviceidstring; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

