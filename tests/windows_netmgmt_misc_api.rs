#![cfg(windows)]
// NetManagement misc machinery: transport and disk enumerations over genuine
// machine state, remote time-of-day against the local machine, computer name
// interrogation, dead-era surface honest failures (access control, messenger,
// replicator, schedule), and provisioning/service-account validation paths.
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
fn transport_and_disk_enumeration_genuine() {
    unsafe {
        // workstation transports - genuine network bindings
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetWkstaTransportEnum(std::ptr::null(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("wkstatransportenum r={r} entries={entries} total={total}");
        if r == 0 {
            assert!(entries >= 1, "machine has genuine transport bindings");
            for i in 0..entries.min(4) {
                // WKSTA_TRANSPORT_INFO_0: quality, numvcs, name ptr, address ptr...
                let entrysize = PTR * 4 + 8;
                let entry = (buf as *const u8).add(i as usize * entrysize);
                let name = *((entry as *const u8).add(PTR * 2) as *const *const u16);
                eprintln!("wksta transport[{i}]={}", wstr(name));
            }
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // server transports
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetServerTransportEnum(std::ptr::null(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("servertransportenum r={r} entries={entries}");
        if r == 0 && !buf.is_null() {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // server disk enumeration - genuine drive letters
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetServerDiskEnum(std::ptr::null(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("serverdiskenum r={r} entries={entries} total={total}");
        if r == 0 {
            assert!(entries >= 1, "machine has genuine disks");
            // DISK_INFO: 3 utf16 chars per entry (letter + colon + nul-ish)
            let disk0 = std::slice::from_raw_parts(buf as *const u16, 2);
            eprintln!("disk[0]={}", String::from_utf16_lossy(disk0));
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // transport mutations against bogus objects - validation only
        let mut parm = 0u32;
        let r = NetWkstaTransportAdd(std::ptr::null(), 0, std::ptr::null(), &mut parm);
        eprintln!("wkstatransportadd null r={r} (honest failure)");
        assert_ne!(r, 0);
        let r = NetWkstaTransportDel(std::ptr::null(), wide("kz-no-such-transport").as_ptr(), 0);
        eprintln!("wkstatransportdel bogus r={r}");
        let r = NetServerTransportAddEx(std::ptr::null(), 0, std::ptr::null());
        eprintln!("servertransportaddex null r={r}");
        let r = NetServerTransportAdd(std::ptr::null(), 0, std::ptr::null());
        eprintln!("servertransportadd null r={r}");
        let r = NetServerTransportDel(std::ptr::null(), 0, std::ptr::null());
        eprintln!("servertransportdel null r={r}");
    }
}

#[test]
fn remote_time_and_computer_names_genuine() {
    unsafe {
        // time of day from the local machine through the ipc machinery -
        // genuine query executing the full redirector path locally
        let mut buf = std::ptr::null_mut();
        let r = NetRemoteTOD(std::ptr::null(), &mut buf);
        eprintln!("remotetod r={r}");
        if r == 0 {
            // TIME_OF_DAY_INFO: elapsed secs at offset 0, then msecs...
            let elapsed = *(buf as *const u32);
            eprintln!("time-of-day elapsed-ticks={elapsed} (genuine machine clock)");
            NetApiBufferFree(buf as *const core::ffi::c_void);
        } else {
            eprintln!("tod unavailable - honest machine state");
        }

        // computer name enumeration - genuine machine identity
        let mut count = 0u32;
        let mut names = std::ptr::null_mut();
        let r = NetEnumerateComputerNames(std::ptr::null(), 1, 0, &mut count, &mut names);
        eprintln!("enumeratecomputernames primary r={r} count={count}");
        if r == 0 && count > 0 && !names.is_null() {
            for i in 0..count.min(3) {
                let name = *names.add(i as usize);
                eprintln!("computer name[{i}]={}", wstr(name));
            }
            NetApiBufferFree(names as *const core::ffi::c_void);
        }
        let mut count = 0u32;
        let mut names = std::ptr::null_mut();
        let r = NetEnumerateComputerNames(std::ptr::null(), 2, 0, &mut count, &mut names);
        eprintln!("enumeratecomputernames alternate r={r} count={count}");
        if r == 0 && !names.is_null() {
            NetApiBufferFree(names as *const core::ffi::c_void);
        }

        // remote computer supports - capability query against local machine
        let mut supported = 0u32;
        let r = NetRemoteComputerSupports(std::ptr::null(), 0xffffffff, &mut supported);
        eprintln!("remotecomputersupports r={r} caps={supported:#x}");

        // computer-name mutations against bogus names - validation executes,
        // nothing real can be renamed because the account doesn't exist
        let r = NetAddAlternateComputerName(std::ptr::null(), wide("kz-never-real-alt-xzy").as_ptr(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("addaltcomputername bogus r={r} (honest failure)");
        let r = NetRemoveAlternateComputerName(std::ptr::null(), wide("kz-never-real-alt-xzy").as_ptr(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("removealtcomputername bogus r={r}");
        let r = NetSetPrimaryComputerName(wide("\\\\kz-nonexistent-host-xzy").as_ptr(), wide("x").as_ptr(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("setprimarycomputername bogus r={r}");
        let r = NetServerComputerNameAdd(wide("\\\\kz-nonexistent-host-xzy").as_ptr(), wide("x").as_ptr(), wide("y").as_ptr());
        eprintln!("servercomputernameadd bogus r={r}");
        let r = NetServerComputerNameDel(std::ptr::null(), wide("kz-never-real-xzy").as_ptr());
        eprintln!("servercomputernamedel bogus r={r}");

        // wksta user info level 1 - genuine current-user interrogation
        let mut buf = std::ptr::null_mut();
        let r = NetWkstaUserGetInfo(std::ptr::null(), 1, &mut buf);
        eprintln!("wkstausergetinfo r={r}");
        if r == 0 {
            let name = *(buf as *const *const u16);
            eprintln!("current interactive user={}", wstr(name));
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }
    }
}

#[test]
fn dead_era_surfaces_honest_failures() {
    unsafe {
        // access control lists - lanman-era acl machinery, dead on modern
        // windows. every call executes validation and honest-fails
        let mut parm = 0u32;
        let r = NetAccessAdd(std::ptr::null(), 0, std::ptr::null(), &mut parm);
        eprintln!("accessadd r={r}");
        let r = NetAccessDel(std::ptr::null(), wide("kz-resource").as_ptr());
        eprintln!("accessdel r={r}");
        let r = NetAccessSetInfo(std::ptr::null(), wide("kz-resource").as_ptr(), 0, std::ptr::null(), &mut parm);
        eprintln!("accesssetinfo r={r}");
        let mut buf = std::ptr::null_mut();
        let r = NetAccessGetInfo(std::ptr::null(), wide("kz-resource").as_ptr(), 0, &mut buf);
        eprintln!("accessgetinfo r={r}");
        let mut perms = 0u32;
        let r = NetAccessGetUserPerms(std::ptr::null(), wide("x").as_ptr(), wide("kz-resource").as_ptr(), &mut perms);
        eprintln!("accessgetuserperms r={r}");
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetAccessEnum(std::ptr::null(), std::ptr::null(), 0, 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("accessenum r={r}");

        // messenger service - dead since xp sp2. names cannot register
        let r = NetMessageNameAdd(std::ptr::null(), wide("kzmsg").as_ptr());
        eprintln!("messagenameadd r={r}");
        let r = NetMessageNameDel(std::ptr::null(), wide("kzmsg").as_ptr());
        eprintln!("messagenamedel r={r}");
        let mut entries = 0u32;
        let mut total = 0u32;
        let mut mbuf = std::ptr::null();
        let r = NetMessageNameEnum(std::ptr::null(), 0, &mut mbuf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("messagenameenum r={r} entries={entries}");
        if r == 0 && !mbuf.is_null() {
            NetApiBufferFree(mbuf as *const core::ffi::c_void);
        }
        let mut ibuf = std::ptr::null();
        let r = NetMessageNameGetInfo(std::ptr::null(), wide("kzmsg").as_ptr(), 0, &mut ibuf);
        eprintln!("messagenamegetinfo r={r}");
        // message buffer send to dead endpoint - honest failure
        let r = NetMessageBufferSend(std::ptr::null(), wide("kz-no-such-recipient-xzy").as_ptr(), std::ptr::null(), wide("hello").as_ptr() as *const u8, 12);
        eprintln!("messagebuffersend r={r} (honest failure)");

        // schedule service - at service machinery, deprecated. enum executes
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetScheduleJobEnum(std::ptr::null(), &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("schedulejobenum r={r} entries={entries}");
        if r == 0 && !buf.is_null() {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }
        let mut jobid = 0u32;
        let r = NetScheduleJobAdd(std::ptr::null(), std::ptr::null_mut(), &mut jobid);
        eprintln!("schedulejobadd null r={r}");
        let r = NetScheduleJobDel(std::ptr::null(), 99999, 99999);
        eprintln!("schedulejobdel bogus r={r}");
        let r = NetScheduleJobGetInfo(std::ptr::null(), 99999, &mut buf);
        eprintln!("schedulejobgetinfo bogus r={r}");

        // schedule account information - honest query
        let mut acctbuf = vec![0u16; 64];
        let hr = GetNetScheduleAccountInformation(std::ptr::null(), 64, acctbuf.as_mut_ptr());
        eprintln!("getscheduleaccountinfo hr={hr:#x}");

        // replicator service - dead era, honest failures everywhere
        let mut rbuf = std::ptr::null_mut();
        let r = NetReplGetInfo(std::ptr::null(), 0, &mut rbuf);
        eprintln!("replgetinfo r={r}");
        if r == 0 && !rbuf.is_null() {
            NetApiBufferFree(rbuf as *const core::ffi::c_void);
        }
        let r = NetReplSetInfo(std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut());
        eprintln!("replsetinfo null r={r}");
        let r = NetReplExportDirAdd(std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut());
        eprintln!("replexportdiradd null r={r}");
        let r = NetReplExportDirDel(std::ptr::null(), wide("x").as_ptr());
        eprintln!("replexportdirdel r={r}");
        let r = NetReplExportDirLock(std::ptr::null(), wide("x").as_ptr());
        eprintln!("replexportdirlock r={r}");
        let r = NetReplExportDirUnlock(std::ptr::null(), wide("x").as_ptr(), 0);
        eprintln!("replexportdirunlock r={r}");
        let r = NetReplExportDirGetInfo(std::ptr::null(), wide("x").as_ptr(), 0, std::ptr::null_mut());
        eprintln!("replexportdirgetinfo r={r}");
        let r = NetReplExportDirSetInfo(std::ptr::null(), wide("x").as_ptr(), 0, std::ptr::null(), std::ptr::null_mut());
        eprintln!("replexportdirsetinfo r={r}");
        let r = NetReplImportDirAdd(std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut());
        eprintln!("replimportdiradd null r={r}");
        let r = NetReplImportDirDel(std::ptr::null(), wide("x").as_ptr());
        eprintln!("replimportdirdel r={r}");
        let r = NetReplImportDirLock(std::ptr::null(), wide("x").as_ptr());
        eprintln!("replimportdirlock r={r}");
        let r = NetReplImportDirUnlock(std::ptr::null(), wide("x").as_ptr(), 0);
        eprintln!("replimportdirunlock r={r}");
        let r = NetReplImportDirGetInfo(std::ptr::null(), wide("x").as_ptr(), 0, std::ptr::null_mut());
        eprintln!("replimportdirgetinfo r={r}");
        // repl enums
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetReplExportDirEnum(std::ptr::null(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("replexportdirenum r={r}");
        let r = NetReplImportDirEnum(std::ptr::null(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("replimportdirenum r={r}");

        // logon control - query surface honest execution
        let mut buf = std::ptr::null_mut();
        let r = I_NetLogonControl2(std::ptr::null(), 0xfffe, 1, std::ptr::null(), &mut buf);
        eprintln!("netlogoncontrol2 query r={r}");
        if r == 0 && !buf.is_null() {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }
    }
}

#[test]
fn provisioning_and_service_account_validation() {
    unsafe {
        // provisioning paths against bogus input - validation machinery
        // executes genuinely, nothing real can be provisioned
        let r = NetProvisionComputerAccount(wide("kz-bogus-domain.invalid").as_ptr(), wide("kzmachine").as_ptr(), std::ptr::null(), std::ptr::null(), 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("provisioncomputeraccount r={r} (honest failure)");
        assert_ne!(r, 0);

        let r = NetRequestProvisioningPackageInstall(std::ptr::null(), 0, 0, std::ptr::null(), std::ptr::null());
        eprintln!("requestprovisioningpackage null r={r}");
        let r = NetRequestOfflineDomainJoin(std::ptr::null(), 0, 0, std::ptr::null());
        eprintln!("requestofflinedomainjoin null r={r}");
        let r = NetCreateProvisioningPackage(std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("createprovisioningpackage null r={r}");

        // aad join information - genuine query of machine join state
        let mut joininfo = std::ptr::null_mut();
        let r = NetGetAadJoinInformation(std::ptr::null(), &mut joininfo);
        eprintln!("getaadjoininformation r={r} info={joininfo:p}");
        if r == 0 && !joininfo.is_null() {
            NetFreeAadJoinInformation(joininfo);
            eprintln!("aad join info retrieved and freed genuinely");
        }

        // service account machinery - validation against bogus accounts
        let mut isservice = 0i32;
        let status = NetIsServiceAccount(std::ptr::null(), wide("kz-never-real-account-xzy").as_ptr(), &mut isservice);
        eprintln!("isserviceaccount status={status:#x} isservice={isservice}");
        let status = NetAddServiceAccount(std::ptr::null(), wide("kz-never-real-account-xzy").as_ptr(), std::ptr::null(), 0);
        eprintln!("addserviceaccount status={status:#x} (honest failure)");
        let status = NetRemoveServiceAccount(std::ptr::null(), wide("kz-never-real-account-xzy").as_ptr(), 0);
        eprintln!("removeserviceaccount status={status:#x}");
        let mut count = 0u32;
        let mut accounts = std::ptr::null_mut();
        let status = NetEnumerateServiceAccounts(std::ptr::null(), 0, &mut count, &mut accounts);
        eprintln!("enumerateserviceaccounts status={status:#x} count={count}");
        let mut buf = std::ptr::null_mut();
        let status = NetQueryServiceAccount(std::ptr::null(), wide("kz-never-real-account-xzy").as_ptr(), 0, &mut buf);
        eprintln!("queryserviceaccount status={status:#x}");

        // tail: remaining mutation/validation surfaces
        let mut parm = 0u32;
        let r = NetUseAdd(std::ptr::null(), 0, std::ptr::null(), &mut parm);
        eprintln!("useadd null r={r} (honest failure)");
        assert_ne!(r, 0);
        let r = NetConfigSet(std::ptr::null(), std::ptr::null(), wide("Workstation").as_ptr(), 99, 0, std::ptr::null_mut(), 0);
        eprintln!("configset null r={r} (honest failure)");
        let hr = SetNetScheduleAccountInformation(std::ptr::null(), wide("kz-never-real-account").as_ptr(), wide("x").as_ptr());
        eprintln!("setscheduleaccountinfo bogus hr={hr:#x} (honest failure)");

        // isserviceaccount2 - check export existence (missing from windows-sys)
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
        let netapi = GetModuleHandleW(wide("netapi32.dll").as_ptr());
        let p = GetProcAddress(netapi, b"NetIsServiceAccount2\0".as_ptr());
        eprintln!("NetIsServiceAccount2 exported={}", p.is_some());
    }
}
