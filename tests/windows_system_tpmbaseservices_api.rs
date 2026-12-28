#![cfg(windows)]

use std::mem::size_of;
use std::ptr;

use windows_sys::Win32::System::TpmBaseServices::*;

// Key creation and attestation revocation mutate persistent TPM state. They are
// kept reference-only, as with the session-changing shutdown APIs.
#[test]
fn tpm_base_service_state_changing_bindings_are_available() {
    let _ = (Tbsi_Create_Windows_Key, Tbsi_Revoke_Attestation);
}

#[test]
fn tpm_base_service_queries_and_context_error_paths_execute() {
    unsafe {
        let present = Tbsi_Is_Tpm_Present();
        assert!(
            present == 0 || present == 1,
            "unexpected boolean encoding {present}"
        );

        let mut info = TPM_DEVICE_INFO::default();
        let info_result =
            Tbsi_GetDeviceInfo(size_of::<TPM_DEVICE_INFO>() as u32, (&raw mut info).cast());
        eprintln!(
            "Tbsi_GetDeviceInfo result {info_result} version {} type {} revision {}",
            info.tpmVersion, info.tpmInterfaceType, info.tpmImpRevision
        );

        let mut id = [0u8; 1];
        let mut id_len = 0;
        let mut protected = 0;
        let id_result = GetDeviceID(id.as_mut_ptr(), 0, &raw mut id_len, &raw mut protected);
        eprintln!("GetDeviceID result {id_result:#x} len {id_len} protected {protected}");

        let mut id_string = [0u16; 1];
        let mut id_string_len = 0;
        let string_result = GetDeviceIDString(
            id_string.as_mut_ptr(),
            0,
            &raw mut id_string_len,
            &raw mut protected,
        );
        eprintln!("GetDeviceIDString result {string_result:#x} len {id_string_len}");

        let params = TBS_CONTEXT_PARAMS {
            version: TBS_CONTEXT_VERSION_ONE,
        };
        let mut context = ptr::null_mut();
        let create_result = Tbsi_Context_Create(&raw const params, &raw mut context);
        if create_result != TBS_SUCCESS {
            assert!(
                context.is_null(),
                "a failed context creation must not produce a handle"
            );
            eprintln!("Tbsi_Context_Create result {create_result:#x}");
            return;
        }
        assert!(!context.is_null());

        let mut output = [0u8; 16];
        let mut output_len = output.len() as u32;
        let owner_result =
            Tbsi_Get_OwnerAuth(context, u32::MAX, output.as_mut_ptr(), &raw mut output_len);
        assert_ne!(
            owner_result, TBS_SUCCESS,
            "invalid owner-auth type must not succeed"
        );

        output_len = 0;
        let log_result = Tbsi_Get_TCG_Log(context, output.as_mut_ptr(), &raw mut output_len);
        eprintln!("Tbsi_Get_TCG_Log result {log_result:#x} len {output_len}");
        let log_ex_result = Tbsi_Get_TCG_Log_Ex(u32::MAX, output.as_mut_ptr(), &raw mut output_len);
        assert_ne!(
            log_ex_result, TBS_SUCCESS,
            "invalid TCG log type must not succeed"
        );

        let command = [0u8];
        let mut result_len = output.len() as u32;
        let submit_result = Tbsip_Submit_Command(
            context,
            TBS_COMMAND_LOCALITY_ZERO,
            TBS_COMMAND_PRIORITY_NORMAL,
            command.as_ptr(),
            command.len() as u32,
            output.as_mut_ptr(),
            &raw mut result_len,
        );
        assert_ne!(
            submit_result, TBS_SUCCESS,
            "a malformed TPM command must not succeed"
        );

        let presence_result = Tbsi_Physical_Presence_Command(
            context,
            command.as_ptr(),
            command.len() as u32,
            output.as_mut_ptr(),
            &raw mut result_len,
        );
        assert_ne!(
            presence_result, TBS_SUCCESS,
            "a malformed physical-presence command must not succeed"
        );

        let cancel_result = Tbsip_Cancel_Commands(context);
        eprintln!("Tbsip_Cancel_Commands result {cancel_result:#x}");
        assert_eq!(Tbsip_Context_Close(context), TBS_SUCCESS);
    }
}
