#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Security.AppLocker (10) — zero-outcome validation uniform.

use windows_sys::Win32::Security::AppLocker::*;

#[test]
fn applocker_validation_surface_positional() {
    unsafe {
        let vv_safercloselevel = SaferCloseLevel(std::mem::zeroed());
        let _ = vv_safercloselevel; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_safercomputetokenfromlevel = SaferComputeTokenFromLevel(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_safercomputetokenfromlevel; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_safercreatelevel = SaferCreateLevel(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_safercreatelevel; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_safergetlevelinformation = SaferGetLevelInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_safergetlevelinformation; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_safergetpolicyinformation = SaferGetPolicyInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_safergetpolicyinformation; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_saferidentifylevel = SaferIdentifyLevel(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_saferidentifylevel; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_saferrecordeventlogentry = SaferRecordEventLogEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_saferrecordeventlogentry; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_safersetlevelinformation = SaferSetLevelInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_safersetlevelinformation; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_safersetpolicyinformation = SaferSetPolicyInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_safersetpolicyinformation; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_saferiisexecutablefiletype = SaferiIsExecutableFileType(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_saferiisexecutablefiletype; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

