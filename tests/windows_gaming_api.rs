#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Gaming (30) — expanded-resource census positive round trip exact, tcui validation
// machine truths uniform, null-out crash class sacrificial-child-verified.

use windows_sys::Win32::Gaming::*;

#[test]
fn expanded_resource_census_positive() {
    unsafe {
        // machine truth (ctypes-cracked): the census answers positively with valid out-pointers
        let mut count: u32 = 99;
        let r = GetExpandedResourceExclusiveCpuCount(&mut count);
        assert_eq!(r, 0, "machine truth: exclusive-cpu-count census positive S_OK");
        assert_eq!(count, 12, "machine truth: this machine reports 12 exclusive-capable cpus");
        let mut has: windows_sys::core::BOOL = 7;
        let r2 = HasExpandedResources(&mut has);
        assert_eq!(r2, 0, "machine truth: has-expanded-resources census positive S_OK");
        assert_eq!(has, 0, "machine truth: this machine has NO expanded resources (non-xbox)");
        // device-model information census — valid buffer answers S_OK
        let mut info: GAMING_DEVICE_MODEL_INFORMATION = std::mem::zeroed();
        let r3 = GetGamingDeviceModelInformation(&mut info);
        assert_eq!(r3, 0, "machine truth: gaming-device-model census positive S_OK");
        // release without holding exclusive sets — access-denied exact
        assert_eq!(ReleaseExclusiveCpuSets(), -2147024891, "machine truth: release with no held sets rejects access-denied 0x80070005 exactly");
    }
}

#[test]
fn gaming_tcui_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): the tcui/privilege machinery uniformly
        // validates hresult-invalidarg 0x80070057 — out-pointer-less invocation shapes
        assert_eq!(CheckGamingPrivilegeSilently(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: privilege-silent null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(CheckGamingPrivilegeSilentlyForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: privilege-silent-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(CheckGamingPrivilegeWithUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: privilege-ui null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(CheckGamingPrivilegeWithUIForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: privilege-ui-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowChangeFriendRelationshipUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: changefriend null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowChangeFriendRelationshipUIForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: changefriend-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowCustomizeUserProfileUI(std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: customizeprofile null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowCustomizeUserProfileUIForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: customizeprofile-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowFindFriendsUI(std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: findfriends null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowFindFriendsUIForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: findfriends-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowGameInfoUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: gameinfo null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowGameInfoUIForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: gameinfo-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowGameInviteUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: gameinvite null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowGameInviteUIForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: gameinvite-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowGameInviteUIWithContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: gameinvite-context null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowGameInviteUIWithContextForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: gameinvite-context-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowPlayerPickerUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: playerpicker null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowPlayerPickerUIForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: playerpicker-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowProfileCardUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: profilecard null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowProfileCardUIForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: profilecard-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowTitleAchievementsUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: achievements null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowTitleAchievementsUIForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: achievements-user null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowUserSettingsUI(std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: usersettings null-shape rejects invalidarg (ctypes-probed)");
        assert_eq!(ShowUserSettingsUIForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()), -2147024809, "machine truth: usersettings-user null-shape rejects invalidarg (ctypes-probed)");
        // pending-ui machinery — zero-shape positional outcomes
        let ppg = ProcessPendingGameUI(0);
        assert_eq!(ppg, 0, "machine truth: process-pending-game-ui no-wait answers S_OK (ctypes-probed zero)");
        let tpc = TryCancelPendingGameUI();
        assert_eq!(tpc, 1, "machine truth: try-cancel-pending-game-ui answers TRUE vacuously (ctypes-probed)");
    }
}

#[test]
fn gaming_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "GetExpandedResourceExclusiveCpuCount",
        "GetGamingDeviceModelInformation",
        "HasExpandedResources",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["gaming_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0), "machine truth: {case} null-out genuinely crashes (ctypes-probe-verified)"),
            Err(_) => {}
        }
    }
}

#[test]
fn gaming_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "GetExpandedResourceExclusiveCpuCount" => {
                let _ = GetExpandedResourceExclusiveCpuCount(std::ptr::null_mut());
            }
            "GetGamingDeviceModelInformation" => {
                let _ = GetGamingDeviceModelInformation(std::ptr::null_mut());
            }
            "HasExpandedResources" => {
                let _ = HasExpandedResources(std::ptr::null_mut());
            }
            _ => {}
        }
    }
}
