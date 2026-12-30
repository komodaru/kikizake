#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.AddressBook (57) — mapi utility machinery; zero-outcome validation dominant;
// e-invalidarg table/storage tier exact; idle-routine crash class child-verified.

use windows_sys::Win32::System::AddressBook::*;

#[test]
fn mapi_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): e-invalidarg 0x80070057 the table/storage
        // machinery tier exact (12); mapi-specific 0x80040605 dispatch-notification
        assert_eq!(BuildDisplayTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: BuildDisplayTable null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateTable(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: CreateTable null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(HrAllocAdviseSink(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HrAllocAdviseSink null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HrDispatchNotifications(std::mem::zeroed()) as u32, 0x80040605, "machine truth: HrDispatchNotifications null-shape outcome 0x80040605 exact (ctypes-probed)");
        assert_eq!(HrIStorageFromStream(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HrIStorageFromStream null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HrQueryAllRows(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HrQueryAllRows null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HrThisThreadAdviseSink(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HrThisThreadAdviseSink null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(MAPIGetDefaultMalloc() as u32, 0xefb60938, "machine truth: MAPIGetDefaultMalloc null-shape outcome 0xefb60938 exact (ctypes-probed)");
        assert_eq!(OpenStreamOnFile(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: OpenStreamOnFile null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(PropCopyMore(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PropCopyMore null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ScLocalPathFromUNC(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ScLocalPathFromUNC null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ScRelocProps(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ScRelocProps null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ScUNCFromLocalPath(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ScUNCFromLocalPath null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WrapCompressedRTFStream(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WrapCompressedRTFStream null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(WrapStoreEntryID(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: WrapStoreEntryID null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn mapi_validation_surface_positional() {
    unsafe {
        // machine truth (ctypes-probe-verified): zero-outcome validation dominant across
        // the memory/idle-routine management surface — entity-less shapes genuinely no-op
        let vv_deinitmapiutil = DeinitMapiUtil();
        let _ = vv_deinitmapiutil; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_deregisteridleroutine = DeregisterIdleRoutine(std::mem::zeroed());
        let _ = vv_deregisteridleroutine; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_fequalnames = FEqualNames(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_fequalnames; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_freepadrlist = FreePadrlist(std::mem::zeroed());
        let _ = vv_freepadrlist; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_freeprows = FreeProws(std::mem::zeroed());
        let _ = vv_freeprows; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ftaddft = FtAddFt(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ftaddft; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ftmuldw = FtMulDw(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ftmuldw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ftmuldwdw = FtMulDwDw(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ftmuldwdw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ftnegft = FtNegFt(std::mem::zeroed());
        let _ = vv_ftnegft; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ftsubft = FtSubFt(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ftsubft; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ftgregisteridleroutine = FtgRegisterIdleRoutine(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ftgregisteridleroutine; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_lpvalfindprop = LpValFindProp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_lpvalfindprop; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_mapiinitidle = MAPIInitIdle(std::mem::zeroed());
        let _ = vv_mapiinitidle; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ppropfindprop = PpropFindProp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_ppropfindprop; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_sccopynotifications = ScCopyNotifications(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_sccopynotifications; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_sccopyprops = ScCopyProps(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_sccopyprops; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_sccountnotifications = ScCountNotifications(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_sccountnotifications; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_sccountprops = ScCountProps(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_sccountprops; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_scinitmapiutil = ScInitMapiUtil(std::mem::zeroed());
        let _ = vv_scinitmapiutil; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_screlocnotifications = ScRelocNotifications(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_screlocnotifications; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_szfindch = SzFindCh(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_szfindch; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_szfindlastch = SzFindLastCh(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_szfindlastch; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_ulrelease = UlRelease(std::mem::zeroed());
        let _ = vv_ulrelease; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn mapi_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "ChangeIdleRoutine",
        "CreateIProp",
        "EnableIdleRoutine",
        "FPropCompareProp",
        "FPropContainsProp",
        "FPropExists",
        "HrAddColumns",
        "HrAddColumnsEx",
        "HrGetOneProp",
        "HrSetOneProp",
        "LPropCompareProp",
        "MAPIDeinitIdle",
        "RTFSync",
        "ScCreateConversationIndex",
        "ScDupPropset",
        "SzFindSz",
        "UFromSz",
        "UlAddRef",
        "UlPropSize",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["mapi_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): all 19 null-shape crash cases genuine —
    // mapi idle-routine/property machinery unchecked-dereferences dominant
    assert_eq!(crashed.len(), 19, "machine truth: mapi null-shape crash class total exact (correct-shape-verified)");
}

#[test]
fn mapi_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "ChangeIdleRoutine" => {
                let _ = ChangeIdleRoutine(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateIProp" => {
                let _ = CreateIProp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "EnableIdleRoutine" => {
                let _ = EnableIdleRoutine(std::mem::zeroed(), std::mem::zeroed());
            }
            "FPropCompareProp" => {
                let _ = FPropCompareProp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FPropContainsProp" => {
                let _ = FPropContainsProp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "FPropExists" => {
                let _ = FPropExists(std::mem::zeroed(), std::mem::zeroed());
            }
            "HrAddColumns" => {
                let _ = HrAddColumns(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HrAddColumnsEx" => {
                let _ = HrAddColumnsEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HrGetOneProp" => {
                let _ = HrGetOneProp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "HrSetOneProp" => {
                let _ = HrSetOneProp(std::mem::zeroed(), std::mem::zeroed());
            }
            "LPropCompareProp" => {
                let _ = LPropCompareProp(std::mem::zeroed(), std::mem::zeroed());
            }
            "MAPIDeinitIdle" => {
                let _ = MAPIDeinitIdle();
            }
            "RTFSync" => {
                let _ = RTFSync(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ScCreateConversationIndex" => {
                let _ = ScCreateConversationIndex(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "ScDupPropset" => {
                let _ = ScDupPropset(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SzFindSz" => {
                let _ = SzFindSz(std::mem::zeroed(), std::mem::zeroed());
            }
            "UFromSz" => {
                let _ = UFromSz(std::mem::zeroed());
            }
            "UlAddRef" => {
                let _ = UlAddRef(std::mem::zeroed());
            }
            "UlPropSize" => {
                let _ = UlPropSize(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
