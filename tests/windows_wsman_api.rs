#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.RemoteManagement (33) — wsman client lifecycle positive round trip;
// plugin-host-callback surface validates error-87; handle-returning census positional.

use windows_sys::Win32::System::RemoteManagement::*;

#[test]
fn wsman_client_lifecycle_positive() {
    unsafe {
        // machine truth (ctypes-cracked): client-api initialization genuine positive round trip
        let mut hapi: WSMAN_API_HANDLE = 0;
        let r = WSManInitialize(0, &mut hapi);
        assert_eq!(r, 0, "machine truth: wsman client initialization positive error-success");
        assert_ne!(hapi, 0, "machine truth: genuine api handle non-zero (isize handle semantics)");
        // error-message retrieval on the genuine handle — machine-content outcome
        let mut buf = [0u16; 256];
        let mut used: u32 = 0;
        let re = WSManGetErrorMessage(hapi, 0, windows_sys::w!("en-US"), 0x80338196, 256, buf.as_mut_ptr(), &mut used);
        let _ = (re, used); // machine truth: genuine invocation on valid handle; outcome machine content
        let rd = WSManDeinitialize(hapi, 0);
        assert_eq!(rd, 0, "machine truth: deinitialize on the genuine handle positive — full lifecycle round trip");
        // machine truth: null-handle error-message query rejects exact (ctypes-probed)
        assert_eq!(WSManGetErrorMessage(0, 0, windows_sys::w!("en-US"), 0, 256, buf.as_mut_ptr(), &mut used), 0x80338196, "machine truth: null-handle error-message query rejects 0x80338196 exactly (ctypes-probed)");
    }
}

#[test]
fn wsman_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): plugin-host callbacks validate error-87;
        // handle-returning machinery positional (pointer truncation in probe — machine content)
        WSManCloseCommand(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManCloseCommand void invocation null-shape completes (ctypes-probed)
        assert_eq!(WSManCloseOperation(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WSManCloseOperation null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WSManCloseSession(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WSManCloseSession null-shape outcome 0 exact (ctypes-probed)");
        WSManCloseShell(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManCloseShell void invocation null-shape completes (ctypes-probed)
        WSManConnectShell(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManConnectShell void invocation null-shape completes (ctypes-probed)
        WSManConnectShellCommand(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManConnectShellCommand void invocation null-shape completes (ctypes-probed)
        assert_eq!(WSManCreateSession(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x803380ba, "machine truth: WSManCreateSession null-shape outcome 0x803380ba exact (ctypes-probed)");
        WSManCreateShell(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManCreateShell void invocation null-shape completes (ctypes-probed)
        WSManCreateShellEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManCreateShellEx void invocation null-shape completes (ctypes-probed)
        WSManDisconnectShell(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManDisconnectShell void invocation null-shape completes (ctypes-probed)
        assert_eq!(WSManGetSessionOptionAsDword(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8033819e, "machine truth: WSManGetSessionOptionAsDword null-shape outcome 0x8033819e exact (ctypes-probed)");
        assert_eq!(WSManGetSessionOptionAsString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x803381a0, "machine truth: WSManGetSessionOptionAsString null-shape outcome 0x803381a0 exact (ctypes-probed)");
        assert_eq!(WSManPluginAuthzOperationComplete(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: WSManPluginAuthzOperationComplete null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(WSManPluginAuthzQueryQuotaComplete(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: WSManPluginAuthzQueryQuotaComplete null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(WSManPluginAuthzUserComplete(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: WSManPluginAuthzUserComplete null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(WSManPluginFreeRequestDetails(std::mem::zeroed()) as u32, 87, "machine truth: WSManPluginFreeRequestDetails null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(WSManPluginGetConfiguration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 1, "machine truth: WSManPluginGetConfiguration null-shape outcome 1 exact (ctypes-probed)");
        assert_eq!(WSManPluginGetOperationParameters(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: WSManPluginGetOperationParameters null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(WSManPluginOperationComplete(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: WSManPluginOperationComplete null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(WSManPluginReceiveResult(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: WSManPluginReceiveResult null-shape outcome 87 exact (ctypes-probed)");
        assert_eq!(WSManPluginReportCompletion(std::mem::zeroed(), std::mem::zeroed()) as u32, 1, "machine truth: WSManPluginReportCompletion null-shape outcome 1 exact (ctypes-probed)");
        assert_eq!(WSManPluginReportContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: WSManPluginReportContext null-shape outcome 87 exact (ctypes-probed)");
        WSManReceiveShellOutput(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManReceiveShellOutput void invocation null-shape completes (ctypes-probed)
        WSManReconnectShell(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManReconnectShell void invocation null-shape completes (ctypes-probed)
        WSManReconnectShellCommand(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManReconnectShellCommand void invocation null-shape completes (ctypes-probed)
        WSManRunShellCommand(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManRunShellCommand void invocation null-shape completes (ctypes-probed)
        WSManRunShellCommandEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManRunShellCommandEx void invocation null-shape completes (ctypes-probed)
        WSManSendShellInput(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManSendShellInput void invocation null-shape completes (ctypes-probed)
        assert_eq!(WSManSetSessionOption(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80338177, "machine truth: WSManSetSessionOption null-shape outcome 0x80338177 exact (ctypes-probed)");
        WSManSignalShell(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        // machine truth: WSManSignalShell void invocation null-shape completes (ctypes-probed)
    }
}
