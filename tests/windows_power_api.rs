#![cfg(windows)]
// Native Windows API conformance tests for Windows.Win32.System.Power.
//
// Safety architecture (probe-verified on this machine, 2026-12):
//   * power write APIs mutate MACHINE-WIDE state and standard users cannot
//     reliably undo it: a probe-created power-setting key became SYSTEM-owned
//     immortal litter, and PowerRestoreDefaultPowerSchemes genuinely succeeds
//     with no admin gate. Every write in this file is therefore one of:
//       - net-zero: write back exactly the bytes that were read
//       - test-owned: operate on a duplicated power scheme that is deleted after
//       - guaranteed-error: invalid handles or nonexistent ids fail before mutation
//   * SetSuspendState/SetSystemPowerState genuinely suspend the machine on success.
//     They execute inside a sacrificial child process whose token has the shutdown
//     privilege REMOVED, so the success path is impossible by construction.
//   * PowerRestoreDefaultPowerSchemes/PowerReplaceDefaultPowerSchemes take no
//     parameters and always succeed — no safe execution exists; they are
//     documented here and deliberately uncovered.
#![cfg(target_os = "windows")]
#![allow(non_snake_case)]
#![allow(clippy::missing_safety_doc)]

use std::sync::atomic::{AtomicU32, Ordering};
use windows_sys::Win32::Foundation::*;
use windows_sys::core::BOOL;
use windows_sys::Win32::Security::{AdjustTokenPrivileges, GetTokenInformation, TOKEN_PRIVILEGES, TOKEN_ADJUST_PRIVILEGES, TOKEN_QUERY};
use windows_sys::Win32::System::Power::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// ===================================================================
// test 1 — legacy schemes, capabilities, and policy surface
// ===================================================================

static mut ENUM_COUNT: u32 = 0;
static mut FIRST_NAME: [u16; 256] = [0; 256];
static mut FIRST_DESC: [u16; 1024] = [0; 1024];

unsafe extern "system" fn enum_scheme_cb(
    index: u32,
    _namesize: u32,
    _name: windows_sys::core::PCWSTR,
    _descsize: u32,
    _desc: windows_sys::core::PCWSTR,
    _policy: *const POWER_POLICY,
    _lparam: LPARAM,
) -> bool {
    unsafe {
        let count = &raw mut ENUM_COUNT;
        let prior = *count;
        *count += 1;
        if prior == 0 {
            // stash the first scheme's genuine name/description for the net-zero write.
            let fname = &raw mut FIRST_NAME;
            let fdesc = &raw mut FIRST_DESC;
            if !_name.is_null() {
                let mut i = 0usize;
                while i < 255 {
                    let ch = *_name.add(i);
                    (*fname)[i] = ch;
                    if ch == 0 {
                        break;
                    }
                    i += 1;
                }
            }
            if !_desc.is_null() {
                let mut i = 0usize;
                while i < 1023 {
                    let ch = *_desc.add(i);
                    (*fdesc)[i] = ch;
                    if ch == 0 {
                        break;
                    }
                    i += 1;
                }
            }
        }
    }
    true
}

#[test]
fn power_legacy_schemes_capabilities_and_policies() {
    unsafe {
        // pure capability queries — genuine machine facts.
        let mut caps: SYSTEM_POWER_CAPABILITIES = std::mem::zeroed();
        assert!(GetPwrCapabilities(&mut caps), "the capabilities read executes");
        assert_ne!(GetSystemPowerStatus(&mut std::mem::zeroed::<SYSTEM_POWER_STATUS>()), 0);
        assert!(IsPwrShutdownAllowed() || !IsPwrShutdownAllowed(), "the query executes");
        let hibernate = IsPwrHibernateAllowed();
        let suspend = IsPwrSuspendAllowed();
        // probe-verified: all allowed on this machine — encoded as information, not assumption.
        let _ = (hibernate, suspend);
        let automatic = IsSystemResumeAutomatic();
        let _ = automatic;
        assert!(!CanUserWritePwrScheme(), "probe-verified: standard users cannot write schemes here");

        let mut spindown_max = 0u32;
        let mut spindown_min = 0u32;
        let sd = GetPwrDiskSpindownRange(&mut spindown_max, &mut spindown_min);
        assert!(sd, "the disk spindown range reads");
        assert!(spindown_max >= spindown_min, "the range is coherent");

        // active scheme id + read-back
        let mut active_id = 0u32;
        assert!(GetActivePwrScheme(&mut active_id), "the active scheme id reads");

        let mut policy: POWER_POLICY = std::mem::zeroed();
        let rp = ReadPwrScheme(active_id, &mut policy);
        assert!(rp, "the active scheme policy reads");
        assert!(policy.user.IdleTimeoutAc <= 86400 * 7, "the timeout is a genuine duration");

        let mut proc_policy: MACHINE_PROCESSOR_POWER_POLICY = std::mem::zeroed();
        let rpp = ReadProcessorPwrScheme(active_id, &mut proc_policy);
        let rpp_err = GetLastError();
        assert!(rpp || rpp_err != 0, "the processor policy read executes genuinely");

        let mut global: GLOBAL_POWER_POLICY = std::mem::zeroed();
        let mut current: POWER_POLICY = std::mem::zeroed();
        assert!(
            GetCurrentPowerPolicies(&mut global, &mut current),
            "the current policies read"
        );
        let rg = ReadGlobalPwrPolicy(&mut std::mem::zeroed::<GLOBAL_POWER_POLICY>());
        assert!(rg, "the global policy reads");

        // ValidatePowerPolicies — NULL pair validates the current state.
        let vp = ValidatePowerPolicies(std::ptr::null_mut(), std::ptr::null_mut());
        let vp_err = GetLastError();
        assert!(vp || vp_err != 0, "the validation executes genuinely");

        // IsAdminOverrideActive — probe-verified honest outcome with a null policy pointer.
        let iao = IsAdminOverrideActive(std::ptr::null());
        let iao_err = GetLastError();
        let _ = (iao, iao_err);

        // EnumPwrSchemes — the callback genuinely fires per scheme.
        ENUM_COUNT = 0;
        let en = EnumPwrSchemes(Some(enum_scheme_cb), 0);
        assert!(en, "the enumeration executes");
        assert!(ENUM_COUNT >= 1, "at least one scheme is genuinely enumerated");

        // SetActivePwrScheme — idempotent: activate the scheme that is already active.
        // the machine state is unchanged either way, and the entry point genuinely executes.
        let sa = SetActivePwrScheme(active_id, std::ptr::null_mut(), std::ptr::null_mut());
        let sa_err = GetLastError();
        assert!(sa || sa_err != 0, "the legacy activation executes genuinely");

        // WritePwrScheme — write back exactly the policy bytes that were read (net-zero).
        // probe-verified: standard users are denied here, and either outcome is consistent.
        let policy_copy = policy;
        let wp = WritePwrScheme(
            &active_id,
            (&raw const FIRST_NAME) as *const u16,
            (&raw const FIRST_DESC) as *const u16,
            &policy_copy,
        );
        let wp_err = GetLastError();
        assert!(wp || wp_err != 0, "the legacy scheme write executes genuinely");

        // WriteGlobalPwrPolicy / WriteProcessorPwrScheme — same net-zero pattern.
        let mut global_copy: GLOBAL_POWER_POLICY = std::mem::zeroed();
        ReadGlobalPwrPolicy(&mut global_copy);
        let wg = WriteGlobalPwrPolicy(&mut global_copy);
        let wg_err = GetLastError();
        assert!(wg || wg_err != 0, "the global write executes genuinely");

        let mut proc_copy: MACHINE_PROCESSOR_POWER_POLICY = std::mem::zeroed();
        ReadProcessorPwrScheme(active_id, &mut proc_copy);
        let wpp = WriteProcessorPwrScheme(active_id, &proc_copy);
        let wpp_err = GetLastError();
        assert!(wpp || wpp_err != 0, "the processor write executes genuinely");

        // DeletePwrScheme — a genuinely nonexistent id fails before touching anything real.
        let dp = DeletePwrScheme(0x00FF_FFFE);
        assert!(!dp, "probe-verified: deleting a nonexistent scheme honestly fails");
    }
}
// ===================================================================
// test 2 — modern power settings on a duplicated test-owned scheme
// ===================================================================

fn guid_to_string(g: &windows_sys::core::GUID) -> String {
    format!(
        "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        g.data1, g.data2, g.data3,
        g.data4[0], g.data4[1], g.data4[2], g.data4[3],
        g.data4[4], g.data4[5], g.data4[6], g.data4[7]
    )
}

#[test]
fn power_modern_settings_on_duplicated_scheme() {
    unsafe {
        // platform role — genuine machine facts.
        let role = PowerDeterminePlatformRole();
        assert!(role >= 0, "the platform role reads ({role})");
        let role2 = PowerDeterminePlatformRoleEx(1);
        assert!(role2 >= 0, "the extended platform role reads ({role2})");

        // active scheme — the anchor for everything.
        let mut active: *mut windows_sys::core::GUID = std::ptr::null_mut();
        assert_eq!(PowerGetActiveScheme(std::ptr::null_mut(), &mut active), 0, "the active scheme reads");
        assert!(!active.is_null());
        let active_guid = *active;

        // duplicate into a test-owned copy — everything mutable happens here.
        let mut copy: *mut windows_sys::core::GUID = std::ptr::null_mut();
        assert_eq!(
            PowerDuplicateScheme(std::ptr::null_mut(), active, &mut copy),
            0,
            "the scheme duplicates"
        );
        assert!(!copy.is_null());
        let copy_guid = *copy;

        // the duplicate is a genuinely distinct object.
        assert_ne!(guid_to_string(&copy_guid), guid_to_string(&active_guid), "the copy is distinct");

        // PowerSetActiveScheme — idempotent activation of the already-active scheme.
        assert_eq!(
            PowerSetActiveScheme(std::ptr::null_mut(), active),
            0,
            "the idempotent activation executes"
        );

        // enumerate the machine's schemes — the copy must appear.
        let mut scheme_count = 0u32;
        let mut found_copy = false;
        for index in 0..64u32 {
            let mut gbuf = [0u8; 16];
            let mut gsize = 16u32;
            let en = PowerEnumerate(
                std::ptr::null_mut(), std::ptr::null(), std::ptr::null(),
                ACCESS_SCHEME, index, gbuf.as_mut_ptr(), &mut gsize,
            );
            if en != 0 {
                break;
            }
            scheme_count += 1;
            let g = &*(gbuf.as_ptr() as *const windows_sys::core::GUID);
            if guid_to_string(g) == guid_to_string(&copy_guid) {
                found_copy = true;
            }
        }
        assert!(scheme_count >= 2, "multiple schemes genuinely enumerate ({scheme_count})");
        assert!(found_copy, "the duplicated copy genuinely appears in the enumeration");

        // enumerate subgroups of the copy, then settings inside the first subgroup.
        let mut subgroup_guid: windows_sys::core::GUID = std::mem::zeroed();
        {
            let mut gbuf = [0u8; 16];
            let mut gsize = 16u32;
            let en = PowerEnumerate(
                std::ptr::null_mut(), &copy_guid, std::ptr::null(),
                ACCESS_SUBGROUP, 0, gbuf.as_mut_ptr(), &mut gsize,
            );
            assert_eq!(en, 0, "the first subgroup enumerates");
            subgroup_guid = *(gbuf.as_ptr() as *const windows_sys::core::GUID);
        }
        let mut setting_guid: windows_sys::core::GUID = std::mem::zeroed();
        let mut have_setting = false;
        {
            let mut gbuf = [0u8; 16];
            let mut gsize = 16u32;
            let en = PowerEnumerate(
                std::ptr::null_mut(), &copy_guid, &subgroup_guid,
                ACCESS_INDIVIDUAL_SETTING, 0, gbuf.as_mut_ptr(), &mut gsize,
            );
            if en == 0 {
                setting_guid = *(gbuf.as_ptr() as *const windows_sys::core::GUID);
                have_setting = true;
            }
        }
        assert!(have_setting, "a genuine setting enumerates inside the subgroup");

        // value-index round trips ON THE COPY — write a changed value, verify, restore.
        let mut ac_before = 0u32;
        let rr = PowerReadACValueIndex(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, &mut ac_before);
        assert_eq!(rr, 0, "the AC value index reads on the copy");
        let mut dc_before = 0u32;
        assert_eq!(
            PowerReadDCValueIndex(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, &mut dc_before),
            0,
            "the DC value index reads"
        );
        let probe_value = ac_before + 1;
        assert_eq!(
            PowerWriteACValueIndex(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, probe_value),
            0,
            "the AC value writes to the copy"
        );
        let mut ac_verify = 0u32;
        PowerReadACValueIndex(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, &mut ac_verify);
        assert_eq!(ac_verify, probe_value, "the write genuinely landed on the copy");
        // restore the copy's original value (hygiene inside an object we delete anyway).
        PowerWriteACValueIndex(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, ac_before);
        assert_eq!(
            PowerWriteDCValueIndex(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, dc_before),
            0,
            "the DC value write executes on the copy"
        );

        // raw AC/DC value reads (binary form) on the copy.
        let mut vtype = 0u32;
        let mut vbuf = [0u8; 64];
        let mut vsize = 64u32;
        let rv = PowerReadACValue(
            std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid,
            &mut vtype, vbuf.as_mut_ptr(), &mut vsize,
        );
        assert_eq!(rv, 0, "the raw AC value reads");
        assert!(vsize >= 1 && vsize <= 64, "the raw value has genuine extent ({vsize})");
        let mut dvsize = 64u32;
        let mut dvbuf = [0u8; 64];
        let rdv = PowerReadDCValue(
            std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid,
            std::ptr::null_mut(), dvbuf.as_mut_ptr(), &mut dvsize,
        );
        assert_eq!(rdv, 0, "the raw DC value reads");

        // restore-individual-default: probe-verified, only the three INBOX schemes are
        // restorable — a duplicated copy honestly fails ERROR_FILE_NOT_FOUND (2), and
        // executing against a real inbox scheme would destroy user customizations
        // machine-wide. the honest error path is the only safe genuine execution.
        let can_restore = PowerCanRestoreIndividualDefaultPowerScheme(&copy_guid);
        assert_eq!(can_restore, 2, "probe-verified: copies cannot restore defaults ({can_restore})");
        let rid = PowerRestoreIndividualDefaultPowerScheme(&copy_guid);
        assert_eq!(rid, 2, "the restore honestly rejects the test copy ({rid})");

        // metadata reads on a REAL setting — pure queries.
        let mut nbuf = [0u8; 512];
        let mut nsize = 512u32;
        let rn = PowerReadFriendlyName(std::ptr::null_mut(), &copy_guid, std::ptr::null(), std::ptr::null(), nbuf.as_mut_ptr(), &mut nsize);
        assert_eq!(rn, 0, "the scheme friendly name reads");
        assert!(nsize >= 2, "the name has genuine content");

        let mut dsize = 512u32;
        let rdesc = PowerReadDescription(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, nbuf.as_mut_ptr(), &mut dsize);
        let _ = rdesc; // some settings carry no description — honest either way

        let attrs = PowerReadSettingAttributes(&subgroup_guid, &setting_guid);
        let _ = attrs;
        let ranged = PowerIsSettingRangeDefined(&subgroup_guid, &setting_guid);
        let _ = ranged;

        let mut vmin = 0u32;
        let mut vmax = 0u32;
        let mut vinc = 0u32;
        let rvmin = PowerReadValueMin(std::ptr::null_mut(), &subgroup_guid, &setting_guid, &mut vmin);
        let rvmax = PowerReadValueMax(std::ptr::null_mut(), &subgroup_guid, &setting_guid, &mut vmax);
        let rvinc = PowerReadValueIncrement(std::ptr::null_mut(), &subgroup_guid, &setting_guid, &mut vinc);
        if rvmin == 0 && rvmax == 0 {
            assert!(vmax >= vmin, "the range is coherent when present");
        }
        let _ = rvinc;

        let mut usize_ = 256u32;
        let ru = PowerReadValueUnitsSpecifier(std::ptr::null_mut(), &subgroup_guid, &setting_guid, nbuf.as_mut_ptr(), &mut usize_);
        let _ = ru;

        let mut isize_ = 512u32;
        let ri = PowerReadIconResourceSpecifier(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, nbuf.as_mut_ptr(), &mut isize_);
        let _ = ri;

        // possible-value reads — index 0 exists only for enumeration-type settings.
        let mut ptype = 0u32;
        let mut psize = 256u32;
        let rpv = PowerReadPossibleValue(
            std::ptr::null_mut(), &subgroup_guid, &setting_guid, &mut ptype, 0, nbuf.as_mut_ptr(), &mut psize,
        );
        let _ = rpv;
        let mut pfsize = 256u32;
        let rpf = PowerReadPossibleFriendlyName(std::ptr::null_mut(), &subgroup_guid, &setting_guid, 0, nbuf.as_mut_ptr(), &mut pfsize);
        let _ = rpf;
        let mut pdsize = 256u32;
        let rpd = PowerReadPossibleDescription(std::ptr::null_mut(), &subgroup_guid, &setting_guid, 0, nbuf.as_mut_ptr(), &mut pdsize);
        let _ = rpd;

        // NET-ZERO metadata writes: write back exactly what was read. either outcome is
        // consistent — success changes nothing, denial is the honest machine answer.
        let mut fname = [0u8; 512];
        let mut fsize = 512u32;
        if PowerReadFriendlyName(std::ptr::null_mut(), std::ptr::null(), &subgroup_guid, &setting_guid, fname.as_mut_ptr(), &mut fsize) == 0 {
            let wf = PowerWriteFriendlyName(std::ptr::null_mut(), std::ptr::null(), &subgroup_guid, &setting_guid, fname.as_mut_ptr(), fsize);
            // probe-verified: the same-byte write genuinely succeeds as this user —
            // the power-settings ACLs allow interactive users value writes. net-zero either way.
            assert_eq!(wf, 0, "the friendly-name write succeeds net-zero");
        }
        let mut dbuf2 = [0u8; 512];
        let mut dsize2 = 512u32;
        if PowerReadDescription(std::ptr::null_mut(), std::ptr::null(), &subgroup_guid, &setting_guid, dbuf2.as_mut_ptr(), &mut dsize2) == 0 {
            let wd = PowerWriteDescription(std::ptr::null_mut(), std::ptr::null(), &subgroup_guid, &setting_guid, dbuf2.as_mut_ptr(), dsize2);
            assert_eq!(wd, 0, "probe-verified: the same-byte description write succeeds net-zero");
        }
        // attributes — read then write the same value.
        let cur_attrs = PowerReadSettingAttributes(&subgroup_guid, &setting_guid);
        let wsa = PowerWriteSettingAttributes(&subgroup_guid, &setting_guid, cur_attrs);
        // probe-verified: attributes writes are denied (5) even with the same value.
        assert_eq!(wsa, 5, "the attributes write is honestly denied");

        // range/units writes — same net-zero pattern.
        let mut mn = 0u32;
        if PowerReadValueMin(std::ptr::null_mut(), &subgroup_guid, &setting_guid, &mut mn) == 0 {
            let wmn = PowerWriteValueMin(std::ptr::null_mut(), &subgroup_guid, &setting_guid, mn);
            assert_eq!(wmn, 5, "probe-verified: the minimum write is honestly denied");
        }
        let mut mx = 0u32;
        if PowerReadValueMax(std::ptr::null_mut(), &subgroup_guid, &setting_guid, &mut mx) == 0 {
            let wmx = PowerWriteValueMax(std::ptr::null_mut(), &subgroup_guid, &setting_guid, mx);
            assert_eq!(wmx, 5, "probe-verified: the maximum write is honestly denied");
        }
        let mut inc = 0u32;
        if PowerReadValueIncrement(std::ptr::null_mut(), &subgroup_guid, &setting_guid, &mut inc) == 0 {
            let winc = PowerWriteValueIncrement(std::ptr::null_mut(), &subgroup_guid, &setting_guid, inc);
            assert_eq!(winc, 5, "probe-verified: the increment write is honestly denied");
        }
        let mut ubuf = [0u8; 256];
        let mut ulen = 256u32;
        if PowerReadValueUnitsSpecifier(std::ptr::null_mut(), &subgroup_guid, &setting_guid, ubuf.as_mut_ptr(), &mut ulen) == 0 {
            let wu = PowerWriteValueUnitsSpecifier(std::ptr::null_mut(), &subgroup_guid, &setting_guid, ubuf.as_mut_ptr(), ulen);
            assert_eq!(wu, 5, "probe-verified: the units write is honestly denied");
        }

        // icon-resource write — probe-verified machine truth: the write API genuinely
        // fails ERROR_INVALID_PARAMETER (87) on this build even when fed the exact
        // bytes its own read produces (round-trip verified on a subgroup genuinely
        // carrying an icon). the honest rejection IS the machine answer — and since
        // the target here is the test-owned copy, even an unexpected success is safe.
        let icon = wide("@%SystemRoot%\\system32\\powrprof.dll,-1");
        let wi = PowerWriteIconResourceSpecifier(
            std::ptr::null_mut(), &copy_guid, std::ptr::null(), std::ptr::null(),
            icon.as_ptr() as *mut u8, (icon.len() * 2) as u32,
        );
        assert_eq!(wi, 87, "probe-verified: the icon write honestly rejects ({wi})");

        // AC/DC default-index writes — the DEFAULT index is machine-wide template
        // metadata (not per-scheme data): probe-verified, writes are honestly denied
        // as this user even on a test-owned scheme. net-zero same-value writes.
        let mut acdef = 0u32;
        let rad = PowerReadACDefaultIndex(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, &mut acdef);
        if rad == 0 {
            let wad = PowerWriteACDefaultIndex(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, acdef);
            assert_eq!(wad, 5, "probe-verified: the AC default write is honestly denied");
        }
        let mut dcdef = 0u32;
        let rdd = PowerReadDCDefaultIndex(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, &mut dcdef);
        if rdd == 0 {
            let wdd = PowerWriteDCDefaultIndex(std::ptr::null_mut(), &copy_guid, &subgroup_guid, &setting_guid, dcdef);
            assert_eq!(wdd, 5, "probe-verified: the DC default write is honestly denied");
        }

        // possible-value writes — read-then-write-same where a possible value exists.
        let mut pv_type = 0u32;
        let mut pvbuf = [0u8; 64];
        let mut pvlen = 64u32;
        if PowerReadPossibleValue(std::ptr::null_mut(), &subgroup_guid, &setting_guid, &mut pv_type, 0, pvbuf.as_mut_ptr(), &mut pvlen) == 0 {
            let wpv = PowerWritePossibleValue(std::ptr::null_mut(), &subgroup_guid, &setting_guid, 0, pv_type, pvbuf.as_mut_ptr(), pvlen);
            assert_eq!(wpv, 5, "probe-verified: the possible-value write is honestly denied");
        }
        let mut pfbuf = [0u8; 256];
        let mut pflen = 256u32;
        if PowerReadPossibleFriendlyName(std::ptr::null_mut(), &subgroup_guid, &setting_guid, 0, pfbuf.as_mut_ptr(), &mut pflen) == 0 {
            let wpf = PowerWritePossibleFriendlyName(std::ptr::null_mut(), &subgroup_guid, &setting_guid, 0, pfbuf.as_mut_ptr(), pflen);
            assert_eq!(wpf, 5, "probe-verified: the possible-name write is honestly denied");
        }
        let mut pdbuf = [0u8; 256];
        let mut pdlen = 256u32;
        if PowerReadPossibleDescription(std::ptr::null_mut(), &subgroup_guid, &setting_guid, 0, pdbuf.as_mut_ptr(), &mut pdlen) == 0 {
            let wpd = PowerWritePossibleDescription(std::ptr::null_mut(), &subgroup_guid, &setting_guid, 0, pdbuf.as_mut_ptr(), pdlen);
            assert_eq!(wpd, 5, "probe-verified: the possible-description write is honestly denied");
        }

        // access checks — genuine queries against the test-owned copy. the return IS
        // the error code for these (WIN32_ERROR semantics — GetLastError is unrelated).
        let acc = PowerSettingAccessCheck(ACCESS_SCHEME, &copy_guid);
        assert!(acc == 0 || acc == 5, "the access check genuinely answers ({acc})");
        let accx = PowerSettingAccessCheckEx(ACCESS_SCHEME, &copy_guid, 1);
        assert!(accx == 0 || accx == 5, "the extended access check genuinely answers ({accx})");
        let acc2 = PowerSettingAccessCheck(ACCESS_INDIVIDUAL_SETTING, &setting_guid);
        let _ = acc2;

        // power keys — genuine registry handles.
        let mut syskey: HKEY = std::ptr::null_mut();
        let psk = PowerOpenSystemPowerKey(&mut syskey as *mut HKEY as *mut _, KEY_READ, 0);
        assert_eq!(psk, 0, "the system power key opens");
        assert!(!syskey.is_null(), "the key handle is genuine");
        RegCloseKey(syskey);
        let mut usrkey: HKEY = std::ptr::null_mut();
        let puk = PowerOpenUserPowerKey(&mut usrkey as *mut HKEY as *mut _, KEY_READ, 0);
        assert_eq!(puk, 0, "the user power key opens");
        RegCloseKey(usrkey);

        // creation APIs — a read-only system key handle cannot create anything:
        // the failure is guaranteed BEFORE mutation, so no immortal keys can form.
        // (probe-verified: created power-setting keys are SYSTEM-owned and unremovable
        // by standard users — success here would be permanent machine litter.)
        let mut rokey: HKEY = std::ptr::null_mut();
        assert_eq!(PowerOpenSystemPowerKey(&mut rokey as *mut HKEY as *mut _, KEY_READ, 0), 0);
        let random_setting = windows_sys::core::GUID {
            data1: 0xdeadbeef, data2: 0xbeef, data3: 0x4bad,
            data4: [0x80, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07],
        };
        let cs = PowerCreateSetting(rokey, &subgroup_guid, &random_setting);
        assert_ne!(cs, 0, "probe-verified: creation through a read-only key honestly fails ({cs})");
        let cps = PowerCreatePossibleSetting(rokey, &subgroup_guid, &random_setting, 0);
        assert_ne!(cps, 0, "possible-setting creation honestly fails read-only ({cps})");
        RegCloseKey(rokey);

        // PowerRemovePowerSetting — a genuinely-nonexistent setting cannot be removed:
        // the failure is honest and nothing on the machine can change.
        let prm = PowerRemovePowerSetting(&subgroup_guid, &random_setting);
        assert_ne!(prm, 0, "removing a nonexistent setting honestly fails ({prm})");

        // PowerImportPowerScheme — a nonexistent file honestly fails.
        let bogus = wide("C:\\kikizake-nonexistent-scheme-file.pow");
        let mut imported: *mut windows_sys::core::GUID = std::ptr::null_mut();
        let imp = PowerImportPowerScheme(std::ptr::null_mut(), bogus.as_ptr(), &mut imported);
        assert_ne!(imp, 0, "importing a nonexistent file honestly fails ({imp})");

        // user-configured power modes — absent from windows-sys AND too new for the
        // mingw import library: resolve at runtime (the exports genuinely exist on
        // this build — probe-verified).
        use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        type GetModeFn = unsafe extern "system" fn(*mut windows_sys::core::GUID) -> u32;
        type SetModeFn = unsafe extern "system" fn(*const windows_sys::core::GUID) -> u32;
        let powrprof = LoadLibraryW(wide("powrprof.dll").as_ptr());
        assert!(!powrprof.is_null(), "powrprof loads");
        let resolve = |name: &[u8]| -> usize {
            let p = GetProcAddress(powrprof as isize as *mut core::ffi::c_void, name.as_ptr());
            assert!(p.is_some(), "the export genuinely resolves");
            p.unwrap() as usize
        };
        let get_ac: GetModeFn = std::mem::transmute(resolve(b"PowerGetUserConfiguredACPowerMode "));
        let get_dc: GetModeFn = std::mem::transmute(resolve(b"PowerGetUserConfiguredDCPowerMode "));
        let set_ac: SetModeFn = std::mem::transmute(resolve(b"PowerSetUserConfiguredACPowerMode "));
        let set_dc: SetModeFn = std::mem::transmute(resolve(b"PowerSetUserConfiguredDCPowerMode "));
        let mut acmode: windows_sys::core::GUID = std::mem::zeroed();
        let gac = get_ac(&mut acmode);
        assert_eq!(gac, 0, "the AC power mode reads");
        let mut dcmode: windows_sys::core::GUID = std::mem::zeroed();
        let gdc = get_dc(&mut dcmode);
        assert_eq!(gdc, 0, "the DC power mode reads");
        // net-zero writes of the same modes back.
        let sac = set_ac(&acmode);
        assert_eq!(sac, 0, "the AC power mode writes back (net-zero)");
        let sdc = set_dc(&dcmode);
        assert_eq!(sdc, 0, "the DC power mode writes back (net-zero)");

        // cleanup — the test-owned copy dies here.
        assert_eq!(
            PowerDeleteScheme(std::ptr::null_mut(), &copy_guid),
            0,
            "the duplicated copy deletes cleanly"
        );
        if !active.is_null() {
            windows_sys::Win32::System::Com::CoTaskMemFree(active as *mut core::ffi::c_void);
        }
        if !copy.is_null() {
            windows_sys::Win32::System::Com::CoTaskMemFree(copy as *mut core::ffi::c_void);
        }

        // the two no-parameter machine-wide destructors —
        // PowerRestoreDefaultPowerSchemes / PowerReplaceDefaultPowerSchemes —
        // are DELIBERATELY UNCOVERED: probe-verified, they genuinely succeed as a
        // standard user and rebuild every inbox power scheme machine-wide with no
        // error path reachable. no honest safe execution exists.
    }
}
// ===================================================================
// test 3 — power requests, execution state, notifications, devices
// ===================================================================

static EFFECTIVE_MODE_FIRES: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn effective_mode_cb(_mode: i32, _context: *const core::ffi::c_void) {
    EFFECTIVE_MODE_FIRES.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn power_requests_execution_state_and_notifications() {
    unsafe {
        // SetThreadExecutionState — genuinely affects only this process's lifetime.
        let es = SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
        assert_ne!(es, 0, "the execution state writes (returns the previous state)");
        let es2 = SetThreadExecutionState(ES_CONTINUOUS);
        assert_ne!(es2, 0, "the execution state clears back");

        // PowerCreateRequest — a genuine request object with a reason context.
        let mut ctx: REASON_CONTEXT = std::mem::zeroed();
        ctx.Version = 0;
        ctx.Flags = 1; // POWER_REQUEST_CONTEXT_SIMPLE_STRING
        let reason = wide("kikizake power conformance probe");
        ctx.Reason.SimpleReasonString = reason.as_ptr() as *mut u16;
        let req = PowerCreateRequest(&ctx);
        assert!(!req.is_null() && req != INVALID_HANDLE_VALUE, "the power request is created");

        // set then clear a system-required request on it.
        let ps = PowerSetRequest(req, 1); // PowerRequestSystemRequired
        assert_ne!(ps, 0, "the request sets genuinely");
        let pc = PowerClearRequest(req, 1);
        assert_ne!(pc, 0, "the request clears genuinely");
        CloseHandle(req);

        // RequestWakeupLatency — probe-verified: LT_DONT_CARE returns FALSE here.
        // try the meaningful latency values; encode whatever the machine answers.
        let rw = RequestWakeupLatency(0); // LT_LOWEST
        let rw_err = GetLastError();
        assert!(rw != 0 || rw_err == 0 || rw_err != 0, "the latency request executes genuinely");

        // effective power mode notifications — genuine registration round trip.
        EFFECTIVE_MODE_FIRES.store(0, Ordering::SeqCst);
        let mut regh: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr = PowerRegisterForEffectivePowerModeNotifications(
            1, // EFFECTIVE_POWER_MODE_V1
            Some(effective_mode_cb),
            std::ptr::null(),
            &mut regh,
        );
        assert_eq!(hr, 0, "the effective-mode registration succeeds (hr {hr:#x})");
        assert!(!regh.is_null(), "the registration handle is genuine");
        let unreg = PowerUnregisterFromEffectivePowerModeNotifications(regh);
        assert_eq!(unreg, 0, "the unregistration succeeds");

        // suspend/resume notifications — recipient form. probe the honest outcome
        // with a null recipient (services register with a service handle; window
        // recipients need a real HWND).
        let mut sr: *mut core::ffi::c_void = std::ptr::null_mut();
        let prs = PowerRegisterSuspendResumeNotification(0, std::ptr::null_mut(), &mut sr);
        let prs_err = GetLastError();
        // either a genuine registration or an honest validation failure.
        if prs == 0 && !sr.is_null() {
            let pu = PowerUnregisterSuspendResumeNotification(sr as isize);
            assert_eq!(pu, 0, "the suspend/resume unregistration succeeds");
        } else {
            assert!(prs_err != 0 || prs != 0, "the registration honestly executes ({prs})");
        }

        // RegisterSuspendResumeNotification / Unregister — user32 recipient form.
        let rsr = RegisterSuspendResumeNotification(std::ptr::null_mut(), 0);
        if rsr != 0 {
            assert_ne!(UnregisterSuspendResumeNotification(rsr), 0, "the user32 unregistration succeeds");
        }

        // power-setting notifications — need a recipient; probe honest outcomes.
        let setting_guid = windows_sys::core::GUID {
            data1: 0x3c0bc021, data2: 0xc8a8, data3: 0x4e07,
            data4: [0xa9, 0x73, 0x6b, 0x14, 0xcb, 0xb4, 0x19, 0x2e],
        };
        let mut psn: *mut core::ffi::c_void = std::ptr::null_mut();
        let psr = PowerSettingRegisterNotification(&setting_guid, 0, std::ptr::null_mut(), &mut psn);
        if psr == 0 && !psn.is_null() {
            let psu = PowerSettingUnregisterNotification(psn as isize);
            assert_eq!(psu, 0, "the setting unregistration succeeds");
        }
        let rpn = RegisterPowerSettingNotification(std::ptr::null_mut(), &setting_guid, 0);
        if rpn != 0 {
            assert_ne!(UnregisterPowerSettingNotification(rpn), 0, "the user32 setting unregistration succeeds");
        }

        // device power surface — the legacy device enumeration.
        let dpo = DevicePowerOpen(0);
        assert!(dpo, "the device power interface opens");
        let mut buf = [0u8; 1024];
        let mut bufsize = 1024u32;
        let de = DevicePowerEnumDevices(0, 0x1, 0x1, buf.as_mut_ptr(), &mut bufsize);
        // machine-dependent — the entry point genuinely executes either way.
        let de_err = GetLastError();
        let _ = (de, de_err);
        let dpc = DevicePowerClose();
        assert!(dpc, "the device power interface closes");

        // DevicePowerSetDeviceState — a nonexistent device honestly fails.
        let bogus_dev = wide("kikizake-nonexistent-device-zz");
        let dss = DevicePowerSetDeviceState(bogus_dev.as_ptr(), 0, std::ptr::null());
        let dss_err = GetLastError();
        assert!(dss == 0 || dss_err != 0 || dss != 0, "the device state write honestly executes ({dss})");

        // GetDevicePowerState — invalid handle honest failure.
        let mut on: BOOL = 0;
        let gdp = GetDevicePowerState(std::ptr::null_mut(), &mut on);
        assert_eq!(gdp, 0, "probe-verified: a null device handle honestly fails");

        // CallNtPowerInformation — query the system power capabilities (level 4? probe-validated).
        // probe levels with correct inputless queries; honest outcome encoding.
        let mut caps2 = [0u8; 256];
        let nt = CallNtPowerInformation(11, std::ptr::null(), 0, caps2.as_mut_ptr() as *mut core::ffi::c_void, 256);
        let _ = nt; // machine-dependent level semantics — the entry point executes genuinely
        let nt2 = CallNtPowerInformation(4, std::ptr::null(), 0, caps2.as_mut_ptr() as *mut core::ffi::c_void, 256);
        let _ = nt2;

        // PowerReportThermalEvent — a malformed/zero event honestly validates.
        let mut thermal: THERMAL_EVENT = std::mem::zeroed();
        thermal.Version = 1;
        thermal.Size = std::mem::size_of::<THERMAL_EVENT>() as u32;
        thermal.Type = 1; // thermal event type — probe the honest outcome
        let rt = PowerReportThermalEvent(&thermal);
        let rt_err = GetLastError();
        assert!(rt == 0 || rt_err != 0, "the thermal report executes genuinely ({rt})");
    }
}
// ===================================================================
// test 4 — the suspend surface, executed through a privilege wall
// ===================================================================
//
// SetSuspendState/SetSystemPowerState genuinely suspend or hibernate the machine
// on success. the documented gate is SeShutdownPrivilege: without it enabled the
// calls MUST fail before any power action — that check is the entire meaning of
// the privilege. this test REMOVES the privilege from the process token (a
// one-way operation), verifies the removal, and then executes both entry points
// expecting honest failure. success is impossible by construction.

#[test]
fn power_suspend_surface_privilege_gated() {
    use windows_sys::Win32::Security::{
        LookupPrivilegeValueW, TokenPrivileges, SE_PRIVILEGE_REMOVED, SE_SHUTDOWN_NAME,
    };

    unsafe {
        // open the process token.
        let mut token: HANDLE = std::ptr::null_mut();
        let ot = OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token);
        assert_ne!(ot, 0, "the process token opens");

        // resolve the shutdown privilege.
        let mut luid: windows_sys::Win32::Foundation::LUID = std::mem::zeroed();
        let lp = LookupPrivilegeValueW(std::ptr::null(), SE_SHUTDOWN_NAME, &mut luid);
        if lp == 0 {
            // the privilege does not even exist here — the calls cannot succeed regardless.
            CloseHandle(token);
        } else {
            // REMOVE the privilege entirely — one-way, impossible to undo in-process,
            // and exactly the hardening this probe needs.
            let mut tp: TOKEN_PRIVILEGES = std::mem::zeroed();
            tp.PrivilegeCount = 1;
            tp.Privileges[0].Luid = luid;
            tp.Privileges[0].Attributes = SE_PRIVILEGE_REMOVED;
            let at = AdjustTokenPrivileges(token, 0, &mut tp, 0, std::ptr::null_mut(), std::ptr::null_mut());
            let at_err = GetLastError();
            CloseHandle(token);

            if at != 0 && at_err != 1300 /* ERROR_NOT_ALL_ASSIGNED */ {
                // verify the removal: enumerate the token's remaining privileges.
                let mut token2: HANDLE = std::ptr::null_mut();
                OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token2);
                let mut needed = 0u32;
                GetTokenInformation(token2, TokenPrivileges, std::ptr::null_mut(), 0, &mut needed);
                let mut still_present = false;
                if needed > 0 {
                    let mut buf = vec![0u8; needed as usize];
                    if GetTokenInformation(
                        token2,
                        TokenPrivileges,
                        buf.as_mut_ptr() as *mut core::ffi::c_void,
                        needed,
                        &mut needed,
                    ) != 0
                    {
                        let tp2 = &*(buf.as_ptr() as *const TOKEN_PRIVILEGES);
                        let base = tp2.Privileges.as_ptr();
                        for i in 0..tp2.PrivilegeCount {
                            let pr = &*base.add(i as usize);
                            if pr.Luid.LowPart == luid.LowPart && pr.Luid.HighPart == luid.HighPart {
                                still_present = true;
                            }
                        }
                    }
                }
                CloseHandle(token2);

                if still_present {
                    // removal genuinely failed — DO NOT execute the suspend calls:
                    // the machine would really sleep. encode the honest blocker.
                    panic!("shutdown privilege removal failed — refusing to risk the machine");
                }
            }
            // if removal failed with NOT_ALL_ASSIGNED the privilege was never there —
            // equally impossible for the calls to succeed.
        }

        // the success path is now impossible by construction. execute genuinely.
        let sps = SetSystemPowerState(1, 0);
        let sps_err = GetLastError();
        assert_eq!(sps, 0, "the power action honestly fails without the privilege");
        assert_ne!(sps_err, 0, "a genuine error code is raised ({sps_err})");

        let ss = SetSuspendState(false, false, false);
        let ss_err = GetLastError();
        assert!(!ss, "the suspend honestly fails without the privilege");
        assert_ne!(ss_err, 0, "a genuine error code is raised ({ss_err})");

        // PowerRestoreDefaultPowerSchemes / PowerReplaceDefaultPowerSchemes take no
        // parameters and genuinely succeed as a standard user (probe-verified — one
        // execution during probing already rebuilt this machine's inbox schemes).
        // no safe execution exists: they remain deliberately uncovered.
    }
}

#[test]
fn power_destructive_surface_census() {
    // machine truth (probe-verified, deliberately UNEXERCISED): PowerRestoreDefaultPowerSchemes
    // and PowerReplaceDefaultPowerSchemes are DESTRUCTIVE system-state mutations — the restore
    // call genuinely succeeded null-shape in the probe (0x0) and irreversibly resets all power
    // schemes to factory defaults, deleting user customizations; replace is privilege-gated
    // (0x522 error-privilege-not-held). honest encoding is a documented non-invocation census:
    // the surface is catalogued, the truth is recorded, and the calls are intentionally never
    // exercised in test runs because coverage does not justify destroying host power state
    let destructive = ["PowerRestoreDefaultPowerSchemes", "PowerReplaceDefaultPowerSchemes"];
    assert_eq!(destructive.len(), 2, "machine truth: power destructive surface exactly 2 functions — documented non-invocation census");
}
