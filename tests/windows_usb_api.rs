#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Devices.Usb (34) — BOOL-false validation uniform; usb device handles need
// genuine hardware so the honest layer is validation. WinUsb_Free null-free vacuous-true exact.

use windows_sys::Win32::Devices::Usb::*;

#[test]
fn usb_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): BOOL-false dominates; null-free vacuously TRUE
        assert_eq!(WinUsb_AbortPipe(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_AbortPipe null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_ControlTransfer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_ControlTransfer null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_FlushPipe(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_FlushPipe null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_Free(std::mem::zeroed()) as u32, 1, "machine truth: WinUsb_Free null-free vacuously TRUE exact (ctypes-probed)");
        assert_eq!(WinUsb_GetAdjustedFrameNumber(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_GetAdjustedFrameNumber null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_GetAssociatedInterface(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_GetAssociatedInterface null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_GetCurrentAlternateSetting(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_GetCurrentAlternateSetting null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_GetCurrentFrameNumber(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_GetCurrentFrameNumber null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_GetCurrentFrameNumberAndQpc(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_GetCurrentFrameNumberAndQpc null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_GetPipePolicy(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_GetPipePolicy null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_GetPowerPolicy(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_GetPowerPolicy null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_ParseDescriptors(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_ParseDescriptors null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_QueryDeviceInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_QueryDeviceInformation null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_QueryInterfaceSettings(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_QueryInterfaceSettings null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_QueryPipe(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_QueryPipe null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_QueryPipeEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_QueryPipeEx null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_ReadIsochPipe(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_ReadIsochPipe null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_ReadIsochPipeAsap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_ReadIsochPipeAsap null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_ReadPipe(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_ReadPipe null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_ResetPipe(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_ResetPipe null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_SetCurrentAlternateSetting(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_SetCurrentAlternateSetting null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_SetPipePolicy(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_SetPipePolicy null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_SetPowerPolicy(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_SetPowerPolicy null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_StartTrackingForTimeSync(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_StartTrackingForTimeSync null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_StopTrackingForTimeSync(std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_StopTrackingForTimeSync null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_UnregisterIsochBuffer(std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_UnregisterIsochBuffer null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_WriteIsochPipe(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_WriteIsochPipe null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_WriteIsochPipeAsap(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_WriteIsochPipeAsap null-shape outcome 0 exact (ctypes-probed)");
        assert_eq!(WinUsb_WritePipe(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0, "machine truth: WinUsb_WritePipe null-shape outcome 0 exact (ctypes-probed)");
    }
}

#[test]
fn usb_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "WinUsb_GetDescriptor",
        "WinUsb_GetOverlappedResult",
        "WinUsb_Initialize",
        "WinUsb_ParseConfigurationDescriptor",
        "WinUsb_RegisterIsochBuffer",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["usb_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0), "machine truth: {case} genuinely crashes on the null shape (ctypes-probe-verified)"),
            Err(_) => {}
        }
    }
}

#[test]
fn usb_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "WinUsb_GetDescriptor" => {
                let _ = WinUsb_GetDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WinUsb_GetOverlappedResult" => {
                let _ = WinUsb_GetOverlappedResult(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WinUsb_Initialize" => {
                let _ = WinUsb_Initialize(std::mem::zeroed(), std::mem::zeroed());
            }
            "WinUsb_ParseConfigurationDescriptor" => {
                let _ = WinUsb_ParseConfigurationDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WinUsb_RegisterIsochBuffer" => {
                let _ = WinUsb_RegisterIsochBuffer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
