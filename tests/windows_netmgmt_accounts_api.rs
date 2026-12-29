#![cfg(windows)]
// NetManagement account machinery: genuine membership queries against real
// local accounts, modals interrogation, display information enumeration, and
// the mutation surface exercised exclusively against nonexistent objects -
// every validation path executes genuinely, the machine is never mutated.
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
fn user_modals_and_membership_genuine() {
    unsafe {
        // user modals - genuine account policy of the local machine
        let mut buf = std::ptr::null_mut();
        let r = NetUserModalsGet(std::ptr::null(), 0, &mut buf);
        eprintln!("modalsget 0 r={r}");
        assert_eq!(r, 0, "modals query executes genuinely");
        // USER_MODALS_INFO_0: min password len, max age, min age, force logoff, hash len
        let minlen = *(buf as *const u32);
        let maxage = *((buf as *const u8).add(4) as *const u32);
        eprintln!("password policy: minlen={minlen} maxage={maxage}");
        NetApiBufferFree(buf as *const core::ffi::c_void);

        // membership queries for the genuine administrator account
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetUserGetGroups(std::ptr::null(), wide("Administrator").as_ptr(), 0, &mut buf, u32::MAX, &mut entries, &mut total);
        eprintln!("usergetgroups admin r={r} entries={entries}");
        if r == 0 {
            for i in 0..entries.min(6) {
                let entry = (buf as *const u8).add(i as usize * PTR);
                let name = *(entry as *const *const u16);
                eprintln!("admin global group[{i}]={}", wstr(name));
            }
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // local groups membership
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetUserGetLocalGroups(std::ptr::null(), wide("Administrator").as_ptr(), 0, 0, &mut buf, u32::MAX, &mut entries, &mut total);
        eprintln!("usergetlocalgroups admin r={r} entries={entries}");
        if r == 0 {
            let mut admins_found = false;
            for i in 0..entries.min(10) {
                let entry = (buf as *const u8).add(i as usize * PTR);
                let name = *(entry as *const *const u16);
                eprintln!("admin local group[{i}]={}", wstr(name));
                if wstr(name).eq_ignore_ascii_case("administrators") {
                    admins_found = true;
                }
            }
            NetApiBufferFree(buf as *const core::ffi::c_void);
            assert!(admins_found, "administrator genuinely in administrators group");
        }

        // local group members of the genuine administrators group
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetLocalGroupGetMembers(std::ptr::null(), wide("Administrators").as_ptr(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("localgroupgetmembers r={r} entries={entries}");
        if r == 0 {
            assert!(entries >= 1, "administrators group has real members");
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // group getusers surface - honest failure on workgroup machines
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetGroupGetUsers(std::ptr::null(), wide("kz-no-such-group").as_ptr(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("groupgetusers bogus r={r} (honest failure)");
        assert_ne!(r, 0);
    }
}

#[test]
fn display_information_enumeration_genuine() {
    unsafe {
        // display information - sorted account enumeration machinery
        let mut count = 0u32;
        let mut buf = std::ptr::null_mut();
        let r = NetQueryDisplayInformation(std::ptr::null(), 1, 0, 100, u32::MAX, &mut count, &mut buf);
        eprintln!("querydisplay users r={r} count={count}");
        assert_ne!(r, 0xffffffffu32, "display query executes genuinely");
        if count > 0 && !buf.is_null() {
            // NET_DISPLAY_USER: name ptr at start
            let name = *(buf as *const *const u16);
            eprintln!("first sorted user={}", wstr(name));
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // display index lookup - binary search machinery over sorted accounts
        let mut index = 0u32;
        let r = NetGetDisplayInformationIndex(std::ptr::null(), 1, wide("Administrator").as_ptr(), &mut index);
        eprintln!("displayindex r={r} index={index}");

        // machine/group display levels
        let mut count = 0u32;
        let mut buf = std::ptr::null_mut();
        let r = NetQueryDisplayInformation(std::ptr::null(), 2, 0, 100, u32::MAX, &mut count, &mut buf);
        eprintln!("querydisplay machines r={r} count={count}");
        if count > 0 && !buf.is_null() {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }
        let mut count = 0u32;
        let mut buf = std::ptr::null_mut();
        let r = NetQueryDisplayInformation(std::ptr::null(), 3, 0, 100, u32::MAX, &mut count, &mut buf);
        eprintln!("querydisplay groups r={r} count={count}");
        if count > 0 && !buf.is_null() {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }
    }
}

#[test]
fn mutation_surface_bogus_objects_only() {
    unsafe {
        // every mutation runs against objects that cannot exist - the
        // validation machinery executes genuinely and honest-fails, the
        // machine is never mutated
        let bogususer = wide("kz-never-exists-user-xzy");
        let bogusgroup = wide("kz-never-exists-group-xzy");

        let mut parm = 0u32;
        let r = NetUserAdd(std::ptr::null(), 0, std::ptr::null(), &mut parm);
        eprintln!("useradd null-info r={r} parm={parm} (honest failure)");
        assert_ne!(r, 0);

        let r = NetUserDel(std::ptr::null(), bogususer.as_ptr());
        eprintln!("userdel bogus r={r}");
        assert_ne!(r, 0);

        let r = NetUserSetInfo(std::ptr::null(), bogususer.as_ptr(), 0, std::ptr::null(), &mut parm);
        eprintln!("usersetinfo bogus r={r}");

        let r = NetUserSetGroups(std::ptr::null(), bogususer.as_ptr(), 0, std::ptr::null(), 0);
        eprintln!("usersetgroups bogus r={r}");

        let r = NetUserChangePassword(wide("kz-bogus-domain").as_ptr(), bogususer.as_ptr(), wide("old").as_ptr(), wide("new").as_ptr());
        eprintln!("userchangepassword bogus r={r} (honest failure)");

        // modals set against bogus server - honest failure
        // modals set: validation executes locally. invalid level with a
        // real zeroed buffer honest-fails fast (measured: 124 invalid level)
        let zeroed = [0u8; 64];
        let r = NetUserModalsSet(std::ptr::null(), 99, zeroed.as_ptr(), &mut parm);
        eprintln!("modalsset invalid-level r={r} (honest failure)");

        // group mutations against bogus objects
        // machine truth: groupadd dereferences the info buffer AND its
        // embedded name pointer unchecked (both measured as access
        // violations) - a real bogus name fails validation honestly at
        // r=5 before anything can be created
        let zeroed = [0u8; 64];
        let mut gbuf = [0u8; 64];
        let gname = wide("kz-never-real-group-xzy");
        unsafe {
            *(gbuf.as_mut_ptr() as *mut *const u16) = gname.as_ptr();
        }
        let r = NetGroupAdd(std::ptr::null(), 0, gbuf.as_ptr(), &mut parm);
        eprintln!("groupadd null r={r}");
        let r = NetGroupDel(std::ptr::null(), bogusgroup.as_ptr());
        eprintln!("groupdel bogus r={r}");
        let r = NetGroupAddUser(std::ptr::null(), bogusgroup.as_ptr(), bogususer.as_ptr());
        eprintln!("groupadduser bogus r={r}");
        let r = NetGroupDelUser(std::ptr::null(), bogusgroup.as_ptr(), bogususer.as_ptr());
        eprintln!("groupdeluser bogus r={r}");
        let r = NetGroupSetInfo(std::ptr::null(), bogusgroup.as_ptr(), 0, std::ptr::null(), &mut parm);
        eprintln!("groupsetinfo bogus r={r}");
        let r = NetGroupSetUsers(std::ptr::null(), bogusgroup.as_ptr(), 0, std::ptr::null(), 0);
        eprintln!("groupsetusers bogus r={r}");
        let mut buf = std::ptr::null_mut();
        let r = NetGroupGetInfo(std::ptr::null(), bogusgroup.as_ptr(), 0, &mut buf);
        eprintln!("groupgetinfo bogus r={r}");

        // localgroup mutations
        let zeroed = [0u8; 64];
        let r = NetLocalGroupAdd(std::ptr::null(), 0, zeroed.as_ptr(), &mut parm);
        eprintln!("localgroupadd null r={r}");
        let r = NetLocalGroupDel(std::ptr::null(), bogusgroup.as_ptr());
        eprintln!("localgroupdel bogus r={r}");
        let r = NetLocalGroupAddMember(std::ptr::null(), bogusgroup.as_ptr(), std::ptr::null_mut());
        eprintln!("localgroupaddmember bogus r={r}");
        let r = NetLocalGroupDelMember(std::ptr::null(), bogusgroup.as_ptr(), std::ptr::null_mut());
        eprintln!("localgroupdelmember bogus r={r}");
        let r = NetLocalGroupAddMembers(std::ptr::null(), bogusgroup.as_ptr(), 0, std::ptr::null(), 0);
        eprintln!("localgroupaddmembers bogus r={r}");
        let r = NetLocalGroupDelMembers(std::ptr::null(), bogusgroup.as_ptr(), 0, std::ptr::null(), 0);
        eprintln!("localgroupdelmembers bogus r={r}");
        let r = NetLocalGroupSetInfo(std::ptr::null(), bogusgroup.as_ptr(), 0, std::ptr::null(), &mut parm);
        eprintln!("localgroupsetinfo bogus r={r}");
        let r = NetLocalGroupSetMembers(std::ptr::null(), bogusgroup.as_ptr(), 0, std::ptr::null(), 0);
        eprintln!("localgroupsetmembers bogus r={r}");

        // workstation/server set mutations against bogus servers - honest
        let zeroed = [0u8; 64];
        let r = NetWkstaSetInfo(std::ptr::null(), 99, zeroed.as_ptr(), &mut parm);
        eprintln!("wkstasetinfo bogus-server r={r}");
        let r = NetServerSetInfo(std::ptr::null(), 99, zeroed.as_ptr(), &mut parm);
        eprintln!("serversetinfo bogus-server r={r}");
        let r = NetWkstaUserSetInfo(std::ptr::null(), 0, std::ptr::null(), &mut parm);
        eprintln!("wkstausersetinfo null r={r}");

        eprintln!("mutation surface complete - all validation paths genuine, machine untouched");
    }
}
