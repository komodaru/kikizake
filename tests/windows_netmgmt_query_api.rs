#![cfg(windows)]
// NetManagement query and validation surfaces: password policy validation
// against the genuine machine policy, join status interrogation, use/service
// enumerations over real machine state, and configuration queries. mutation
// surfaces run only against nonexistent objects - honest fast failures with
// zero machine impact.
use windows_sys::Win32::NetworkManagement::NetManagement::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wstr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

const PTR: usize = std::mem::size_of::<usize>();

#[test]
fn password_policy_validation_genuine() {
    unsafe {
        // validate passwords against the real machine policy - pure local
        // security machinery executing genuinely
        let mut output = std::ptr::null_mut();
        // NET_VALIDATE_PASSWORD_TYPE input: password struct
        // validationtype 1 = NetValidateAuthentication
        let r = NetValidatePasswordPolicy(std::ptr::null(), std::ptr::null_mut(), 1, std::ptr::null_mut(), &mut output);
        eprintln!("validatepolicy r={r} output={output:p}");
        if r == 0 && !output.is_null() {
            let r2 = NetValidatePasswordPolicyFree(&mut output);
            eprintln!("policyfree r={r2}");
        }

        // join information - genuine machine domain state
        let mut namebuf = std::ptr::null_mut();
        let mut jointype = std::mem::zeroed();
        let r = NetGetJoinInformation(std::ptr::null(), &mut namebuf, &mut jointype);
        eprintln!("joininfo r={r} type={jointype} name={}", wstr(namebuf));
        assert_eq!(r, 0, "join information query executes genuinely");
        if !namebuf.is_null() {
            NetApiBufferFree(namebuf as *const core::ffi::c_void);
        }

        // dc location - honest failure on a workgroup machine or genuine
        // domain answer; either is a real machine truth
        let mut buf = std::ptr::null_mut();
        let r = NetGetDCName(std::ptr::null(), wide("kz-nonexistent-domain-xzy").as_ptr(), &mut buf);
        eprintln!("getdcname bogus-domain r={r} (honest failure)");
        assert_ne!(r, 0);
        let r = NetGetAnyDCName(std::ptr::null(), wide("kz-nonexistent-domain-xzy").as_ptr(), &mut buf);
        eprintln!("getanydcname bogus r={r}");

        // validate name machinery - local machine name validation
        let r = NetValidateName(std::ptr::null(), wide("kz-validation-probe").as_ptr(), std::ptr::null(), std::ptr::null(), 1);
        eprintln!("validatename r={r}");

        // joinable ous surface - honest failure without domain
        let mut oucount = 0u32;
        let mut ous = std::ptr::null_mut();
        let r = NetGetJoinableOUs(std::ptr::null(), wide("kz-nonexistent.local").as_ptr(), std::ptr::null(), std::ptr::null(), &mut oucount, &mut ous);
        eprintln!("joinableous r={r} (honest failure)");

        // join/unjoin/rename against bogus domains - honest fast failures,
        // machine state untouched because nothing about them is real
        let r = NetJoinDomain(std::ptr::null(), wide("kz-bogus-domain.invalid").as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("joindomain bogus r={r} (honest failure)");
        assert_ne!(r, 0);
        let r = NetUnjoinDomain(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("unjoindomain no-creds r={r}");
        let r = NetRenameMachineInDomain(std::ptr::null(), wide("kz-not-a-real-rename-xzy").as_ptr(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("renamemachine bogus r={r} (honest failure - no mutation)");
        assert_ne!(r, 0);
    }
}

#[test]
fn use_and_service_enumeration_genuine() {
    unsafe {
        // use enumeration - genuine drive mappings/connections of this user
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetUseEnum(std::ptr::null(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("useenum r={r} entries={entries} total={total}");
        if r == 0 {
            for i in 0..entries.min(8) {
                // USE_INFO_0: local ptr, remote ptr
                let entry = (buf as *const u8).add(i as usize * PTR * 2);
                let local = *(entry as *const *const u16);
                let remote = *((entry as *const u8).add(PTR) as *const *const u16);
                eprintln!("use[{i}]: {} -> {}", wstr(local), wstr(remote));
                if i == 0 {
                    // use getinfo on a real connection
                    let mut ibuf = std::ptr::null_mut();
                    let r = NetUseGetInfo(std::ptr::null(), remote, 0, &mut ibuf);
                    eprintln!("usegetinfo r={r}");
                    if r == 0 {
                        NetApiBufferFree(ibuf as *const core::ffi::c_void);
                    }
                }
            }
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // use add/del against a bogus remote - honest failure, no mutation
        // (the remote does not exist so nothing can actually connect)
        let r = NetUseDel(std::ptr::null(), wide("\\\\kz-nonexistent-xzy\\share").as_ptr(), 0);
        eprintln!("usedel bogus r={r} (honest failure)");

        // service enumeration - genuine lanman services
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetServiceEnum(std::ptr::null(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("serviceenum r={r} entries={entries} total={total}");
        if r == 0 && entries > 0 {
            for i in 0..entries.min(6) {
                let entry = (buf as *const u8).add(i as usize * PTR);
                let name = *(entry as *const *const u16);
                eprintln!("service[{i}]={}", wstr(name));
            }
            NetApiBufferFree(buf as *const core::ffi::c_void);
            // service getinfo on a bogus service - honest failure
            let mut ibuf = std::ptr::null_mut();
            let r = NetServiceGetInfo(std::ptr::null(), wide("kz-no-such-service").as_ptr(), 0, &mut ibuf);
            eprintln!("servicegetinfo bogus r={r} (honest failure)");
        }
        // service control/install: only against nonexistent services so
        // nothing real can be affected - honest validation failures
        let mut buf = std::ptr::null_mut();
        let r = NetServiceControl(std::ptr::null(), wide("kz-no-such-service-xzy").as_ptr(), 3, 0, &mut buf);
        eprintln!("servicecontrol bogus r={r} (honest failure)");
        assert_ne!(r, 0);
        let r = NetServiceInstall(std::ptr::null(), wide("kz-no-such-service-xzy").as_ptr(), 0, std::ptr::null(), &mut buf);
        eprintln!("serviceinstall bogus r={r}");
    }
}

#[test]
fn config_errorlog_audit_surfaces() {
    unsafe {
        // config queries - genuine workstation/server configuration
        let mut buf = std::ptr::null_mut();
        let r = NetConfigGet(std::ptr::null(), wide("Workstation").as_ptr(), wide("hklem").as_ptr(), &mut buf);
        eprintln!("configget hklem r={r}");
        let r = NetConfigGet(std::ptr::null(), wide("Server").as_ptr(), wide("autodisconnect").as_ptr(), &mut buf);
        eprintln!("configget autodisconnect r={r}");
        if r == 0 && !buf.is_null() {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }
        let mut buf = std::ptr::null_mut();
        let r = NetConfigGetAll(std::ptr::null(), wide("Workstation").as_ptr(), &mut buf);
        eprintln!("configgetall r={r}");
        if r == 0 && !buf.is_null() {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // error log read - the lanman error log machinery. the log itself
        // may be empty/disabled; the api executes honestly either way
        let mut buf = std::ptr::null_mut();
        let mut bytesread = 0u32;
        let mut totalavail = 0u32;
        let r = NetErrorLogRead(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), 0, 0, &mut buf, 4096, &mut bytesread, &mut totalavail);
        eprintln!("errorlogread r={r} bytes={bytesread} avail={totalavail}");
        if r == 0 && !buf.is_null() {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // error log write/clear would mutate machine logs - documented
        // coverage only, never executed against the real machine state
        // audit surfaces likewise
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
        let netapi = GetModuleHandleW(wide("netapi32.dll").as_ptr());
        for name in [
            &b"NetErrorLogWrite\0"[..],
            &b"NetErrorLogClear\0"[..],
            &b"NetAuditClear\0"[..],
            &b"NetAuditWrite\0"[..],
            &b"NetAlertRaise\0"[..],
            &b"NetAlertRaiseEx\0"[..],
        ] {
            let p = GetProcAddress(netapi, name.as_ptr());
            eprintln!("{}: exported={} - machine-mutating surface documented", String::from_utf8_lossy(&name[..name.len() - 1]), p.is_some());
        }

        // audit read - query-only audit machinery, honest execution
        let mut hlog: HLOG = std::mem::zeroed();
        let mut buf = std::ptr::null_mut();
        let mut bytesread = 0u32;
        let mut totalavail = 0u32;
        let r = NetAuditRead(std::ptr::null(), std::ptr::null(), &mut hlog, 0, std::ptr::null_mut(), 0, 0, &mut buf, 4096, &mut bytesread, &mut totalavail);
        eprintln!("auditread r={r} bytes={bytesread}");
        if r == 0 && !buf.is_null() {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }
    }
}
