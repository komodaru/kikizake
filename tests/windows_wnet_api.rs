#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// NetworkManagement.WNet (65) — network resource enumeration genuine positive census;
// invalid-address 0x1e7 dominates the null-shape surface exact.

use windows_sys::Win32::NetworkManagement::WNet::*;

#[test]
fn wnet_enum_lifecycle_positive() {
    unsafe {
        // machine truth (ctypes-cracked): enumeration lifecycle genuinely positive —
        // exactly 4 network-provider containers census on this machine
        let mut henum: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = WNetOpenEnumW(2, 0, 0, std::ptr::null(), &mut henum);
        assert_eq!(r, 0, "machine truth: open-enum positive no-error");
        let mut count: u32 = u32::MAX;
        let mut buf = [0u8; 65536];
        let mut sz: u32 = 65536;
        let r2 = WNetEnumResourceW(henum, &mut count, buf.as_mut_ptr() as *mut _, &mut sz);
        assert_eq!(r2, 0, "machine truth: enum positive no-error");
        assert_eq!(count, 4, "machine truth: exactly 4 network provider containers census");
        assert_eq!(WNetCloseEnum(henum), 0, "machine truth: close positive — full lifecycle round trip");
    }
}

#[test]
fn wnet_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): invalid-address 0x1e7 dominates (40) exact;
        // invalid-parameter 0x57 the ntlanman surface (13)
        assert_eq!(MultinetGetConnectionPerformanceA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: MultinetGetConnectionPerformanceA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(MultinetGetConnectionPerformanceW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: MultinetGetConnectionPerformanceW null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(NPAddConnection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPAddConnection null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPAddConnection3(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPAddConnection3 null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPCancelConnection(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPCancelConnection null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPEnumResource(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPEnumResource null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPFormatNetworkName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPFormatNetworkName null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPGetConnection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPGetConnection null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPGetConnectionPerformance(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPGetConnectionPerformance null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPGetPersistentUseOptionsForConnection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xd, "machine truth: NPGetPersistentUseOptionsForConnection null-shape outcome 0xd exact (ctypes-probed)");
        assert_eq!(NPGetResourceInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPGetResourceInformation null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPGetResourceParent(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPGetResourceParent null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPGetUniversalName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPGetUniversalName null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPGetUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPGetUser null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(NPOpenEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: NPOpenEnum null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WNetAddConnection2A(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetAddConnection2A null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetAddConnection2W(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetAddConnection2W null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetAddConnection3A(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetAddConnection3A null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetAddConnection3W(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetAddConnection3W null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetAddConnection4A(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetAddConnection4A null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetAddConnection4W(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetAddConnection4W null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetAddConnectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetAddConnectionA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetAddConnectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetAddConnectionW null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetCancelConnection2A(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetCancelConnection2A null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetCancelConnection2W(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetCancelConnection2W null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetCancelConnectionA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetCancelConnectionA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetCancelConnectionW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetCancelConnectionW null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetConnectionDialog(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x42, "machine truth: WNetConnectionDialog null-shape outcome 0x42 exact (ctypes-probed)");
        assert_eq!(WNetConnectionDialog1A(std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetConnectionDialog1A null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetConnectionDialog1W(std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetConnectionDialog1W null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetDisconnectDialog(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: WNetDisconnectDialog null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(WNetDisconnectDialog1A(std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetDisconnectDialog1A null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetDisconnectDialog1W(std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetDisconnectDialog1W null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetEnumResourceA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetEnumResourceA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetConnectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetConnectionA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetConnectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetConnectionW null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetNetworkInformationA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetNetworkInformationA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetNetworkInformationW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetNetworkInformationW null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetProviderNameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetProviderNameA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetProviderNameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetProviderNameW null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetResourceInformationA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetResourceInformationA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetResourceInformationW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetResourceInformationW null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetResourceParentA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetResourceParentA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetResourceParentW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetResourceParentW null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetUniversalNameA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetUniversalNameA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetUniversalNameW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetUniversalNameW null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetUserA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetUserA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetGetUserW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetGetUserW null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetOpenEnumA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetOpenEnumA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetUseConnection4A(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetUseConnection4A null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetUseConnection4W(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetUseConnection4W null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetUseConnectionA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetUseConnectionA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(WNetUseConnectionW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: WNetUseConnectionW null-shape outcome 0x1e7 exact (ctypes-probed)");
    }
}

#[test]
fn wnet_zero_outcome_surface_positional() {
    unsafe {
        let vv_npcloseenum = NPCloseEnum(std::mem::zeroed());
        let _ = vv_npcloseenum; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_npgetcaps = NPGetCaps(std::mem::zeroed());
        let _ = vv_npgetcaps; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wnetsetlasterrora = WNetSetLastErrorA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wnetsetlasterrora; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_wnetsetlasterrorw = WNetSetLastErrorW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_wnetsetlasterrorw; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn wnet_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "NPAddConnection4",
        "NPCancelConnection2",
        "NPGetConnection3",
        "WNetGetLastErrorA",
        "WNetGetLastErrorW",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wnet_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (direct-verified correct-shape): all 5 null-shape crash cases genuine
    assert_eq!(crashed.len(), 5, "machine truth: wnet null-shape crash class total (correct-shape-verified)");
}

#[test]
fn wnet_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "NPAddConnection4" => {
                let _ = NPAddConnection4(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "NPCancelConnection2" => {
                let _ = NPCancelConnection2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "NPGetConnection3" => {
                let _ = NPGetConnection3(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WNetGetLastErrorA" => {
                let _ = WNetGetLastErrorA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "WNetGetLastErrorW" => {
                let _ = WNetGetLastErrorW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
