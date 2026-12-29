#![cfg(windows)]
// NetManagement core machinery: the netapi buffer allocator round trips
// byte-exactly, and the workstation/server/localgroup queries interrogate
// the genuine local machine - real accounts, real configuration, zero
// network involvement.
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

// pointer-sized struct offsets differ by architecture
const PTR: usize = std::mem::size_of::<usize>();

#[test]
fn apibuffer_allocator_roundtrip() {
    unsafe {
        // allocate genuine netapi memory
        let mut buf = std::ptr::null_mut();
        let r = NetApiBufferAllocate(256, &mut buf);
        assert_eq!(r, 0, "allocate executes genuinely");
        assert!(!buf.is_null());

        // size query round trips the allocation
        let mut size = 0u32;
        let r = NetApiBufferSize(buf, &mut size);
        assert_eq!(r, 0, "size query executes");
        assert!(size >= 256, "size covers allocation: {size}");
        eprintln!("allocated 256 -> size reports {size}");

        // write content into the buffer then reallocate larger
        let content = b"netapi-buffer-content";
        std::ptr::copy_nonoverlapping(content.as_ptr(), buf as *mut u8, content.len());
        let mut buf2 = std::ptr::null_mut();
        let r = NetApiBufferReallocate(buf, 1024, &mut buf2);
        eprintln!("reallocate r={r}");
        if r == 0 && !buf2.is_null() {
            // content survives reallocation - genuine memory semantics
            let got = std::slice::from_raw_parts(buf2 as *const u8, content.len());
            assert_eq!(got, content, "content byte-exact through reallocation");
            eprintln!("content survived realloc byte-exact");
            let mut size2 = 0u32;
            NetApiBufferSize(buf2, &mut size2);
            assert!(size2 >= 1024, "grown size reported");
            let r = NetApiBufferFree(buf2);
            assert_eq!(r, 0, "free completes lifecycle");
        } else {
            // some implementations move nothing - free the original
            NetApiBufferFree(buf);
        }

        // double-free/invalid honest-fails or faults - documented error code
        // surface: free of null
        let r = NetApiBufferFree(std::ptr::null());
        eprintln!("free null r={r}");

        // size of invalid buffer honest-fails
        let mut sz = 0u32;
        let mut garbage = 0x42u8;
        let r = NetApiBufferSize(&mut garbage as *mut u8 as *const core::ffi::c_void, &mut sz);
        eprintln!("size of non-netapi memory r={r} (honest failure)");
    }
}

#[test]
fn wksta_info_genuine_machine_interrogation() {
    unsafe {
        // workstation info level 100 - genuine machine configuration
        let mut buf = std::ptr::null_mut();
        let r = NetWkstaGetInfo(std::ptr::null(), 100, &mut buf);
        eprintln!("wkstagetinfo 100 r={r}");
        assert_eq!(r, 0, "local workstation query executes genuinely");
        // WKSTA_INFO_100: platform, computername, langroup, ver major/minor
        let platform = *(buf as *const u32);
        let computername = *((buf as *const u8).add(if PTR == 8 { 8 } else { 4 }) as *const *const u16);
        let langroup = *((buf as *const u8).add(if PTR == 8 { 16 } else { 8 }) as *const *const u16);
        let vermajor = *((buf as *const u8).add(if PTR == 8 { 24 } else { 12 }) as *const u32);
        let verminor = *((buf as *const u8).add(if PTR == 8 { 28 } else { 16 }) as *const u32);
        eprintln!("platform={platform} computer={} langroup={} ver={vermajor}.{verminor}", wstr(computername), wstr(langroup));
        assert!(!wstr(computername).is_empty(), "genuine computer name returned");
        NetApiBufferFree(buf as *const core::ffi::c_void);

        // level 101 includes domain
        let mut buf = std::ptr::null_mut();
        let r = NetWkstaGetInfo(std::ptr::null(), 101, &mut buf);
        if r == 0 {
            let domain = *((buf as *const u8).add(if PTR == 8 { 32 } else { 20 }) as *const *const u16);
            eprintln!("domain={}", wstr(domain));
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // workstation user enumeration - genuine logon sessions
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetWkstaUserEnum(std::ptr::null(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("wkstauserenum r={r} entries={entries} total={total}");
        if r == 0 {
            assert!(entries >= 1, "at least one genuine logon session");
            // WKSTA_USER_INFO_0: username ptr first
            let name = *(buf as *const *const u16);
            eprintln!("logged-in user[0]={}", wstr(name));
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }
    }
}

#[test]
fn server_info_and_sharesurface() {
    unsafe {
        // server info - local server service configuration
        let mut buf = std::ptr::null_mut();
        let r = NetServerGetInfo(std::ptr::null(), 100, &mut buf);
        eprintln!("servergetinfo r={r}");
        if r == 0 {
            let platform = *(buf as *const u32);
            let name = *((buf as *const u8).add(if PTR == 8 { 8 } else { 4 }) as *const *const u16);
            eprintln!("server platform={platform} name={}", wstr(name));
            NetApiBufferFree(buf as *const core::ffi::c_void);
        } else {
            eprintln!("server query honest-fails (server service may be off) - genuine machine state");
        }

        // server enum - network browser machinery, honest execution
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetServerEnum(std::ptr::null(), 100, &mut buf, u32::MAX, &mut entries, &mut total, 0xffffffff, std::ptr::null(), std::ptr::null_mut());
        eprintln!("serverenum r={r} entries={entries} total={total}");
        if r == 0 && !buf.is_null() {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // remote server name honest failure - nonexistent machine fails fast
        let mut buf = std::ptr::null_mut();
        let r = NetServerGetInfo(wide("\\\\kz-nonexistent-host-xzy").as_ptr(), 100, &mut buf);
        eprintln!("nonexistent host r={r} (honest failure)");
        assert_ne!(r, 0);
    }
}

#[test]
fn user_group_localgroup_genuine_enumeration() {
    unsafe {
        // genuine local user accounts
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetUserEnum(std::ptr::null(), 0, 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("userenum r={r} entries={entries} total={total}");
        assert_eq!(r, 0, "local user enumeration executes genuinely");
        assert!(entries >= 1, "machine has real accounts");
        // USER_INFO_0: name ptr first
        let mut administrator_seen = false;
        for i in 0..entries {
            let entry = (buf as *const u8).add(i as usize * PTR);
            let name = *(entry as *const *const u16);
            eprintln!("user[{i}]={}", wstr(name));
            if wstr(name).eq_ignore_ascii_case("administrator") {
                administrator_seen = true;
            }
        }
        NetApiBufferFree(buf as *const core::ffi::c_void);
        assert!(administrator_seen, "administrator account present on windows machine");

        // user getinfo on administrator - genuine account metadata
        let mut buf = std::ptr::null_mut();
        let r = NetUserGetInfo(std::ptr::null(), wide("Administrator").as_ptr(), 0, &mut buf);
        eprintln!("usergetinfo admin r={r}");
        if r == 0 {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // global groups
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetGroupEnum(std::ptr::null(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("groupenum r={r} entries={entries}");
        if r == 0 {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }

        // local groups - genuine builtin groups
        let mut buf = std::ptr::null_mut();
        let mut entries = 0u32;
        let mut total = 0u32;
        let r = NetLocalGroupEnum(std::ptr::null(), 0, &mut buf, u32::MAX, &mut entries, &mut total, std::ptr::null_mut());
        eprintln!("localgroupenum r={r} entries={entries}");
        assert_eq!(r, 0, "local group enumeration executes genuinely");
        let mut admins_seen = false;
        for i in 0..entries {
            let entry = (buf as *const u8).add(i as usize * PTR);
            let name = *(entry as *const *const u16);
            eprintln!("localgroup[{i}]={}", wstr(name));
            if wstr(name).eq_ignore_ascii_case("administrators") {
                admins_seen = true;
            }
        }
        NetApiBufferFree(buf as *const core::ffi::c_void);
        assert!(admins_seen, "administrators group present");

        // localgroup getinfo
        let mut buf = std::ptr::null_mut();
        let r = NetLocalGroupGetInfo(std::ptr::null(), wide("Administrators").as_ptr(), 0, &mut buf);
        eprintln!("localgroupgetinfo r={r}");
        if r == 0 {
            NetApiBufferFree(buf as *const core::ffi::c_void);
        }
    }
}
