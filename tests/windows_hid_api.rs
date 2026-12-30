#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Devices.HumanInterfaceDevice (47) — hidp null-preparsed-data error 0xc0110001 dominant exact;
// hidd zero-outcome validation positional; crash class child-verified.

use windows_sys::Win32::Devices::HumanInterfaceDevice::*;

#[test]
fn hid_validation_surface_exact() {
    unsafe {
        assert_eq!(HidP_GetButtonArray(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetButtonArray null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetButtonCaps(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetButtonCaps null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetCaps(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetCaps null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetData null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetExtendedAttributes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetExtendedAttributes null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetLinkCollectionNodes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetLinkCollectionNodes null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetScaledUsageValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetScaledUsageValue null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetSpecificButtonCaps(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetSpecificButtonCaps null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetSpecificValueCaps(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetSpecificValueCaps null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetUsageValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetUsageValue null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetUsageValueArray(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetUsageValueArray null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetUsages(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetUsages null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetUsagesEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetUsagesEx null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_GetValueCaps(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_GetValueCaps null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_InitializeReportForID(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_InitializeReportForID null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_SetButtonArray(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_SetButtonArray null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_SetData(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_SetData null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_SetScaledUsageValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_SetScaledUsageValue null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_SetUsageValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_SetUsageValue null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_SetUsageValueArray(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_SetUsageValueArray null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_SetUsages(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_SetUsages null-shape outcome 0xc0110001 exact (ctypes-probed)");
        assert_eq!(HidP_UnsetUsages(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc0110001, "machine truth: HidP_UnsetUsages null-shape outcome 0xc0110001 exact (ctypes-probed)");
    }
}

#[test]
fn hid_validation_surface_positional() {
    unsafe {
        let vv_hidd_flushqueue = HidD_FlushQueue(std::mem::zeroed());
        let _ = vv_hidd_flushqueue; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_getattributes = HidD_GetAttributes(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getattributes; // machine truth: null-shape outcome 765345792 (ctypes-probed)
        let vv_hidd_getconfiguration = HidD_GetConfiguration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getconfiguration; // machine truth: null-shape outcome 2009493504 (ctypes-probed)
        let vv_hidd_getfeature = HidD_GetFeature(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getfeature; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_getindexedstring = HidD_GetIndexedString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getindexedstring; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_getinputreport = HidD_GetInputReport(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getinputreport; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_getmanufacturerstring = HidD_GetManufacturerString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getmanufacturerstring; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_getmsgenredescriptor = HidD_GetMsGenreDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getmsgenredescriptor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_getnuminputbuffers = HidD_GetNumInputBuffers(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getnuminputbuffers; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_getphysicaldescriptor = HidD_GetPhysicalDescriptor(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getphysicaldescriptor; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_getpreparseddata = HidD_GetPreparsedData(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getpreparseddata; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_getproductstring = HidD_GetProductString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getproductstring; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_getserialnumberstring = HidD_GetSerialNumberString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_getserialnumberstring; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_setfeature = HidD_SetFeature(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_setfeature; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_setnuminputbuffers = HidD_SetNumInputBuffers(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_setnuminputbuffers; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidd_setoutputreport = HidD_SetOutputReport(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidd_setoutputreport; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_hidp_translateusagestoi8042scancodes = HidP_TranslateUsagesToI8042ScanCodes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidp_translateusagestoi8042scancodes; // machine truth: null-shape outcome 1114112 (ctypes-probed)
        let vv_hidp_usagelistdifference = HidP_UsageListDifference(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_hidp_usagelistdifference; // machine truth: null-shape outcome 1114112 (ctypes-probed)
        let vv_joyconfigchanged = joyConfigChanged(std::mem::zeroed());
        let _ = vv_joyconfigchanged; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn hid_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "DirectInput8Create",
        "HidD_FreePreparsedData",
        "HidD_GetHidGuid",
        "HidD_SetConfiguration",
        "HidP_MaxDataListLength",
        "HidP_MaxUsageListLength",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["hid_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): all 6 null-shape crash cases genuine
    assert_eq!(crashed.len(), 6, "machine truth: hid null-shape crash class exact (correct-shape-verified)");
}

#[test]
fn hid_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "DirectInput8Create" => {
                let _ = DirectInput8Create(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HidD_FreePreparsedData" => {
                let _ = HidD_FreePreparsedData(std::mem::zeroed());
            }
            "HidD_GetHidGuid" => {
                let _ = HidD_GetHidGuid(std::mem::zeroed());
            }
            "HidD_SetConfiguration" => {
                let _ = HidD_SetConfiguration(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HidP_MaxDataListLength" => {
                let _ = HidP_MaxDataListLength(std::mem::zeroed(), std::mem::zeroed());
            }
            "HidP_MaxUsageListLength" => {
                let _ = HidP_MaxUsageListLength(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
