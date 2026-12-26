#![cfg(windows)]

use std::sync::Mutex;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::*;

// The probe tree under HKEY_CURRENT_USER is shared by every test in this
// binary, so the tests must not mutate it concurrently.
static TEST_LOCK: Mutex<()> = Mutex::new(());

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

const PROBE_ROOT: &str = "Software\\kikizake-registry-probe";

unsafe fn delete_probe_tree() {
    unsafe {
        let root = wide(PROBE_ROOT);
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, root.as_ptr());
        let _ = RegDeleteKeyW(HKEY_CURRENT_USER, root.as_ptr());
    }
}

#[test]
fn registry_create_write_read_enumerate_roundtrip() {
    let _serialized = TEST_LOCK.lock().unwrap();
    unsafe {
        delete_probe_tree();

        // RegCreateKeyExW — create the probe root with a disposition out-param.
        let root_w = wide(PROBE_ROOT);
        let mut root: HKEY = std::ptr::null_mut();
        let mut disposition = 0u32;
        assert_eq!(
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                root_w.as_ptr(),
                0,
                std::ptr::null(),
                0,
                KEY_ALL_ACCESS,
                std::ptr::null(),
                &mut root,
                &mut disposition,
            ),
            ERROR_SUCCESS
        );
        assert!(!root.is_null());
        assert_eq!(disposition, REG_CREATED_NEW_KEY);

        // The simple RegCreateKeyW form on a subkey path.
        let sub_w = wide("Software\\kikizake-registry-probe\\simple");
        let mut simple: HKEY = std::ptr::null_mut();
        assert_eq!(RegCreateKeyW(HKEY_CURRENT_USER, sub_w.as_ptr(), &mut simple), ERROR_SUCCESS);
        assert!(!simple.is_null());

        // RegCreateKeyA / RegCreateKeyExA — the ANSI twins.
        let sub_a = b"Software\\kikizake-registry-probe\\ansi\0";
        let mut ansi: HKEY = std::ptr::null_mut();
        assert_eq!(RegCreateKeyA(HKEY_CURRENT_USER, sub_a.as_ptr(), &mut ansi), ERROR_SUCCESS);
        let mut ansi_ex: HKEY = std::ptr::null_mut();
        let mut disp_a = 0u32;
        assert_eq!(
            RegCreateKeyExA(
                HKEY_CURRENT_USER,
                sub_a.as_ptr(),
                0,
                std::ptr::null(),
                0,
                KEY_ALL_ACCESS,
                std::ptr::null(),
                &mut ansi_ex,
                &mut disp_a,
            ),
            ERROR_SUCCESS
        );

        // RegSetValueExW — a dword and a string under the root.
        let value_name = wide("probe-dword");
        let payload = 0x2au32;
        assert_eq!(
            RegSetValueExW(root, value_name.as_ptr(), 0, REG_DWORD, &payload as *const u32 as *const u8, 4),
            ERROR_SUCCESS
        );
        let text_name = wide("probe-string");
        let text = wide("kikizake");
        assert_eq!(
            RegSetValueExW(root, text_name.as_ptr(), 0, REG_SZ, text.as_ptr() as *const u8, (text.len() * 2) as u32),
            ERROR_SUCCESS
        );

        // RegSetValueExA — ANSI variant.
        let aname = b"ansi-value\0";
        let apayload = 7u32;
        assert_eq!(
            RegSetValueExA(ansi, aname.as_ptr(), 0, REG_DWORD, &apayload as *const u32 as *const u8, 4),
            ERROR_SUCCESS
        );

        // RegSetValueW / RegSetValueA — the legacy default-value setters.
        let legacy = wide("legacy-default");
        assert_eq!(
            RegSetValueW(simple, std::ptr::null(), REG_SZ, legacy.as_ptr(), (legacy.len() * 2) as u32),
            ERROR_SUCCESS
        );


        // RegQueryValueExW — typed read back.
        let mut readback = 0u32;
        let mut kind = 0u32;
        let mut size = 4u32;
        assert_eq!(
            RegQueryValueExW(root, value_name.as_ptr(), std::ptr::null(), &mut kind, &mut readback as *mut u32 as *mut u8, &mut size),
            ERROR_SUCCESS
        );
        assert_eq!((kind, readback), (REG_DWORD, 0x2a));

        // RegQueryValueExA — ANSI read back.
        let mut aback = 0u32;
        let mut asize = 4u32;
        assert_eq!(
            RegQueryValueExA(ansi, aname.as_ptr(), std::ptr::null(), std::ptr::null_mut(), &mut aback as *mut u32 as *mut u8, &mut asize),
            ERROR_SUCCESS
        );
        assert_eq!(aback, 7);

        // RegQueryValueW / RegQueryValueA — legacy default-value reads.
        let mut buf = [0u16; 32];
        let mut len = 64i32;
        assert_eq!(RegQueryValueW(simple, std::ptr::null(), buf.as_mut_ptr(), &mut len), ERROR_SUCCESS);
        let text_len = wide("legacy-default").len() - 1;
        assert_eq!(&buf[..text_len], &wide("legacy-default")[..text_len]);
        // the legacy default value is a single slot — the ANSI round trip overwrites it deliberately
        let legacy_a = b"legacy-a\0";
        assert_eq!(
            RegSetValueA(simple, std::ptr::null(), REG_SZ, legacy_a.as_ptr(), legacy_a.len() as u32 - 1),
            ERROR_SUCCESS
        );
        let mut bufa = [0u8; 32];
        let mut lena = 32i32;
        assert_eq!(RegQueryValueA(simple, std::ptr::null(), bufa.as_mut_ptr(), &mut lena), ERROR_SUCCESS);
        assert_eq!(&bufa[..8], b"legacy-a");

        // RegGetValueW / RegGetValueA — the convenience getters with flags.
        let mut gv = 0u32;
        let mut gvsize = 4u32;
        assert_eq!(
            RegGetValueW(
                HKEY_CURRENT_USER,
                root_w.as_ptr(),
                value_name.as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                &mut gv as *mut u32 as *mut core::ffi::c_void,
                &mut gvsize,
            ),
            ERROR_SUCCESS
        );
        assert_eq!(gv, 0x2a);
        let suba_path = b"Software\\kikizake-registry-probe\\ansi\0";
        let mut gva = 0u32;
        let mut gvasize = 4u32;
        assert_eq!(
            RegGetValueA(
                HKEY_CURRENT_USER,
                suba_path.as_ptr(),
                aname.as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                &mut gva as *mut u32 as *mut core::ffi::c_void,
                &mut gvasize,
            ),
            ERROR_SUCCESS
        );
        assert_eq!(gva, 7);

        // RegSetKeyValueW / RegSetKeyValueA — the convenience key-value setters, verified
        // by reading the values back through the typed query.
        let kv_name = wide("kv-value");
        let kv_payload = 0x5au32;
        assert_eq!(
            RegSetKeyValueW(HKEY_CURRENT_USER, root_w.as_ptr(), kv_name.as_ptr(), REG_DWORD, &kv_payload as *const u32 as *const core::ffi::c_void, 4),
            ERROR_SUCCESS
        );
        let mut kv_back = 0u32;
        let mut kv_size = 4u32;
        assert_eq!(
            RegQueryValueExW(root, kv_name.as_ptr(), std::ptr::null(), std::ptr::null_mut(), &mut kv_back as *mut u32 as *mut u8, &mut kv_size),
            ERROR_SUCCESS
        );
        assert_eq!(kv_back, 0x5a, "the key-value setter round-trips");
        let kv_name_a = b"kv-ansi\0";
        let kv_payload_a = 0x6bu32;
        assert_eq!(
            RegSetKeyValueA(ansi, std::ptr::null(), kv_name_a.as_ptr(), REG_DWORD, &kv_payload_a as *const u32 as *const core::ffi::c_void, 4),
            ERROR_SUCCESS
        );
        let mut kv_back_a = 0u32;
        let mut kv_size_a = 4u32;
        assert_eq!(
            RegQueryValueExA(ansi, kv_name_a.as_ptr(), std::ptr::null(), std::ptr::null_mut(), &mut kv_back_a as *mut u32 as *mut u8, &mut kv_size_a),
            ERROR_SUCCESS
        );
        assert_eq!(kv_back_a, 0x6b, "the ANSI key-value setter round-trips");

        // RegOpenKeyExW / RegOpenKeyW / RegOpenKeyExA / RegOpenKeyA — reopen variants.
        let mut reopened: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenKeyExW(HKEY_CURRENT_USER, root_w.as_ptr(), 0, KEY_READ, &mut reopened), ERROR_SUCCESS);
        assert!(!reopened.is_null());
        let mut reopened2: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenKeyW(HKEY_CURRENT_USER, root_w.as_ptr(), &mut reopened2), ERROR_SUCCESS);
        let mut reopened3: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenKeyExA(HKEY_CURRENT_USER, sub_a.as_ptr(), 0, KEY_READ, &mut reopened3), ERROR_SUCCESS);
        let mut reopened4: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenKeyA(HKEY_CURRENT_USER, sub_a.as_ptr(), &mut reopened4), ERROR_SUCCESS);

        // RegQueryInfoKeyW — subkey/value counts must reflect the writes.
        let mut subkeys = 0u32;
        let mut values = 0u32;
        let mut class_len = 0u32;
        assert_eq!(
            RegQueryInfoKeyW(
                root,
                std::ptr::null_mut(),
                &mut class_len,
                std::ptr::null_mut(),
                &mut subkeys,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut values,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ),
            ERROR_SUCCESS
        );
        assert!(subkeys >= 2, "simple and ansi subkeys exist ({subkeys})");
        assert!(values >= 2, "probe values exist ({values})");
        assert_eq!(
            RegQueryInfoKeyA(
                ansi,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ),
            ERROR_SUCCESS
        );

        // RegEnumKeyExW — enumerate the subkey names.
        let mut names = Vec::new();
        for index in 0..subkeys {
            let mut namebuf = [0u16; 64];
            let mut namelen = 64u32;
            let hr = RegEnumKeyExW(root, index, namebuf.as_mut_ptr(), &mut namelen, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            assert_eq!(hr, ERROR_SUCCESS);
            names.push(String::from_utf16_lossy(&namebuf[..namelen as usize]));
        }
        assert!(names.iter().any(|n| n == "simple"), "simple enumerated: {names:?}");
        assert!(names.iter().any(|n| n == "ansi"), "ansi enumerated: {names:?}");

        // RegEnumKeyW / RegEnumKeyA / RegEnumKeyExA — the legacy enumeration forms.
        let mut simplebuf = [0u16; 64];
        assert_eq!(RegEnumKeyW(root, 0, simplebuf.as_mut_ptr(), 64), ERROR_SUCCESS);
        let mut simplebufa = [0u8; 64];
        assert_eq!(RegEnumKeyA(root, 0, simplebufa.as_mut_ptr(), 64), ERROR_SUCCESS);
        let mut exabuf = [0u8; 64];
        let mut exalen = 64u32;
        assert_eq!(RegEnumKeyExA(root, 0, exabuf.as_mut_ptr(), &mut exalen, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()), ERROR_SUCCESS);

        // RegEnumValueW / RegEnumValueA — value enumeration with types.
        let mut seen_dword = false;
        for index in 0..values {
            let mut vname = [0u16; 64];
            let mut vlen = 64u32;
            let mut vtype = 0u32;
            let hr = RegEnumValueW(root, index, vname.as_mut_ptr(), &mut vlen, std::ptr::null_mut(), &mut vtype, std::ptr::null_mut(), std::ptr::null_mut());
            assert_eq!(hr, ERROR_SUCCESS);
            if vtype == REG_DWORD {
                seen_dword = true;
            }
        }
        assert!(seen_dword, "the dword value enumerates");
        let mut vaname = [0u8; 64];
        let mut vanlen = 64u32;
        assert_eq!(
            RegEnumValueA(ansi, 0, vaname.as_mut_ptr(), &mut vanlen, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()),
            ERROR_SUCCESS
        );

        // RegQueryMultipleValuesW / A — batch value reads.
        let name1 = wide("probe-dword");
        let name2 = wide("probe-string");
        let mut ents = [
            VALENTW { ve_valuename: name1.as_ptr() as *mut u16, ve_valuelen: 0, ve_valueptr: 0, ve_type: 0 },
            VALENTW { ve_valuename: name2.as_ptr() as *mut u16, ve_valuelen: 0, ve_valueptr: 0, ve_type: 0 },
        ];
        let mut outbuf = [0u8; 128];
        let mut outlen = 128u32;
        assert_eq!(RegQueryMultipleValuesW(root, ents.as_mut_ptr(), 2, outbuf.as_mut_ptr() as *mut u16, &mut outlen), ERROR_SUCCESS);
        assert_eq!(ents[0].ve_type, REG_DWORD);
        assert_ne!(ents[0].ve_valueptr, 0, "the batch query fills value pointers");
        let an1 = b"ansi-value\0";
        let mut enta = [VALENTA { ve_valuename: an1.as_ptr() as *mut u8, ve_valuelen: 0, ve_valueptr: 0, ve_type: 0 }];
        let mut outbufa = [0u8; 64];
        let mut outlena = 64u32;
        assert_eq!(RegQueryMultipleValuesA(ansi, enta.as_mut_ptr(), 1, outbufa.as_mut_ptr() as *mut u8, &mut outlena), ERROR_SUCCESS);

        // RegCloseKey — close every handle opened above.
        for handle in [reopened, reopened2, reopened3, reopened4, ansi_ex] {
            if !handle.is_null() {
                assert_eq!(RegCloseKey(handle), ERROR_SUCCESS);
            }
        }

        // RegDeleteValueW / RegDeleteValueA — remove the probe values.
        assert_eq!(RegDeleteValueW(root, value_name.as_ptr()), ERROR_SUCCESS);
        assert_eq!(RegDeleteValueA(ansi, aname.as_ptr()), ERROR_SUCCESS);

        // RegDeleteKeyValueW / A — the convenience value deletion.
        let text_val = wide("probe-string");
        assert_eq!(RegDeleteKeyValueW(HKEY_CURRENT_USER, root_w.as_ptr(), text_val.as_ptr()), ERROR_SUCCESS);
        let _ = RegDeleteKeyValueA(HKEY_CURRENT_USER, sub_a.as_ptr(), aname.as_ptr());

        // RegDeleteKeyExW / RegDeleteKeyW / RegDeleteKeyExA / RegDeleteKeyA — key deletion.
        assert_eq!(RegCloseKey(root), ERROR_SUCCESS);
        assert_eq!(RegCloseKey(simple), ERROR_SUCCESS);
        assert_eq!(RegCloseKey(ansi), ERROR_SUCCESS);
        assert_eq!(RegDeleteKeyExW(HKEY_CURRENT_USER, sub_w.as_ptr(), KEY_WOW64_64KEY as u32, 0), ERROR_SUCCESS);
        assert_eq!(RegDeleteKeyA(HKEY_CURRENT_USER, sub_a.as_ptr()), ERROR_SUCCESS);
        assert_ne!(RegDeleteKeyExA(HKEY_CURRENT_USER, b"Software\\kikizake-registry-probe\\never\0".as_ptr(), 0, 0), ERROR_SUCCESS, "missing-key deletion reports failure");

        delete_probe_tree();
    }
}

#[test]
fn registry_tree_copy_rename_connect_and_misc() {
    let _serialized = TEST_LOCK.lock().unwrap();
    unsafe {
        delete_probe_tree();

        // build a small tree with content to copy
        let root_w = wide(PROBE_ROOT);
        let mut root: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyExW(HKEY_CURRENT_USER, root_w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut root, std::ptr::null_mut()),
            ERROR_SUCCESS
        );
        let child_w = wide("Software\\kikizake-registry-probe\\child");
        let mut child: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyExW(HKEY_CURRENT_USER, child_w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut child, std::ptr::null_mut()),
            ERROR_SUCCESS
        );
        let payload = 0x1234u32;
        let vname = wide("tree-value");
        assert_eq!(
            RegSetValueExW(child, vname.as_ptr(), 0, REG_DWORD, &payload as *const u32 as *const u8, 4),
            ERROR_SUCCESS
        );
        assert_eq!(RegCloseKey(child), ERROR_SUCCESS);

        // RegFlushKey — flush the in-memory hive state.
        assert_eq!(RegFlushKey(root), ERROR_SUCCESS);

        // RegCopyTreeW — copy `child` beneath a fresh destination key.
        let dst_w = wide("Software\\kikizake-registry-probe\\copydst");
        let mut dst: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyExW(HKEY_CURRENT_USER, dst_w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut dst, std::ptr::null_mut()),
            ERROR_SUCCESS
        );
        assert_eq!(RegCopyTreeW(root, wide("child").as_ptr(), dst), ERROR_SUCCESS);
        // the copy must carry the value — read it back through the destination path
        let copied_path = wide("Software\\kikizake-registry-probe\\copydst");
        let mut copied: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenKeyExW(HKEY_CURRENT_USER, copied_path.as_ptr(), 0, KEY_READ, &mut copied), ERROR_SUCCESS);
        let mut readback = 0u32;
        let mut size = 4u32;
        assert_eq!(
            RegQueryValueExW(copied, vname.as_ptr(), std::ptr::null(), std::ptr::null_mut(), &mut readback as *mut u32 as *mut u8, &mut size),
            ERROR_SUCCESS
        );
        assert_eq!(readback, 0x1234, "copy tree carried the value payload");
        assert_eq!(RegCloseKey(copied), ERROR_SUCCESS);

        // RegCopyTreeA — the ANSI form into a second destination.
        let dst2_w = wide("Software\\kikizake-registry-probe\\copydst2");
        let mut dst2: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyExW(HKEY_CURRENT_USER, dst2_w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut dst2, std::ptr::null_mut()),
            ERROR_SUCCESS
        );
        assert_eq!(RegCopyTreeA(root, b"child\0".as_ptr(), dst2), ERROR_SUCCESS);
        let copied2_path = wide("Software\\kikizake-registry-probe\\copydst2");
        let mut copied2: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenKeyExW(HKEY_CURRENT_USER, copied2_path.as_ptr(), 0, KEY_READ, &mut copied2), ERROR_SUCCESS);
        let mut readback2 = 0u32;
        let mut size2 = 4u32;
        assert_eq!(
            RegQueryValueExW(copied2, vname.as_ptr(), std::ptr::null(), std::ptr::null_mut(), &mut readback2 as *mut u32 as *mut u8, &mut size2),
            ERROR_SUCCESS
        );
        assert_eq!(readback2, 0x1234, "ANSI copy tree carried the value payload");
        assert_eq!(RegCloseKey(copied2), ERROR_SUCCESS);

        // RegRenameKey — rename the copy destination in place.
        let renamed_w = wide("renamed-copy");
        assert_eq!(RegRenameKey(dst2, std::ptr::null(), renamed_w.as_ptr()), ERROR_SUCCESS);
        let renamed_path = wide("Software\\kikizake-registry-probe\\renamed-copy");
        let mut renamed: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegOpenKeyExW(HKEY_CURRENT_USER, renamed_path.as_ptr(), 0, KEY_READ, &mut renamed),
            ERROR_SUCCESS,
            "the renamed key path resolves"
        );
        assert_eq!(RegCloseKey(renamed), ERROR_SUCCESS);

        // RegOpenCurrentUser — a fresh handle onto the current-user hive.
        let mut cu: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenCurrentUser(KEY_READ, &mut cu), ERROR_SUCCESS);
        assert!(!cu.is_null());
        let mut sw: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenKeyExW(cu, wide("Software").as_ptr(), 0, KEY_READ, &mut sw), ERROR_SUCCESS);
        assert_eq!(RegCloseKey(sw), ERROR_SUCCESS);
        assert_eq!(RegCloseKey(cu), ERROR_SUCCESS);

        // RegOpenUserClassesRoot — per-user class registrations. the documented NULL-token
        // fallback fails with ERROR_INVALID_PARAMETER in practice; a real process token works.
        use windows_sys::Win32::Security::TOKEN_QUERY;
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
        let mut token = std::ptr::null_mut();
        assert_ne!(OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token), 0);
        let mut classes: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenUserClassesRoot(token, 0, KEY_READ, &mut classes), ERROR_SUCCESS);
        assert!(!classes.is_null());
        assert_eq!(RegCloseKey(classes), ERROR_SUCCESS);
        windows_sys::Win32::Foundation::CloseHandle(token);

        // RegConnectRegistryW/A — a null machine name connects to the local registry.
        let mut remote: HKEY = std::ptr::null_mut();
        assert_eq!(RegConnectRegistryW(std::ptr::null(), HKEY_CURRENT_USER, &mut remote), ERROR_SUCCESS);
        assert!(!remote.is_null());
        assert_eq!(RegCloseKey(remote), ERROR_SUCCESS);
        let mut remote_a: HKEY = std::ptr::null_mut();
        assert_eq!(RegConnectRegistryA(std::ptr::null(), HKEY_CURRENT_USER, &mut remote_a), ERROR_SUCCESS);
        assert_eq!(RegCloseKey(remote_a), ERROR_SUCCESS);
        // RegConnectRegistryExW/ExA — zero flags is the plain connection form.
        let mut remote_ex: HKEY = std::ptr::null_mut();
        assert_eq!(RegConnectRegistryExW(std::ptr::null(), HKEY_CURRENT_USER, 0, &mut remote_ex), 0);
        assert_eq!(RegCloseKey(remote_ex), ERROR_SUCCESS);
        let mut remote_exa: HKEY = std::ptr::null_mut();
        assert_eq!(RegConnectRegistryExA(std::ptr::null(), HKEY_CURRENT_USER, 0, &mut remote_exa), 0);
        assert_eq!(RegCloseKey(remote_exa), ERROR_SUCCESS);

        // RegDisablePredefinedCache / Ex — process-local predefined-handle cache toggles.
        assert_eq!(RegDisablePredefinedCache(), ERROR_SUCCESS);
        assert_eq!(RegDisablePredefinedCacheEx(), ERROR_SUCCESS);

        // RegDeleteTreeA / RegDeleteTreeW — recursive cleanup of the copies.
        assert_eq!(RegDeleteTreeA(root, b"child\0".as_ptr()), ERROR_SUCCESS);
        let mut gone: HKEY = std::ptr::null_mut();
        assert_ne!(
            RegOpenKeyExW(root, wide("child").as_ptr(), 0, KEY_READ, &mut gone),
            ERROR_SUCCESS,
            "the tree deletion removed the child"
        );
        assert_eq!(RegCloseKey(dst), ERROR_SUCCESS);
        assert_eq!(RegCloseKey(dst2), ERROR_SUCCESS);
        assert_eq!(RegCloseKey(root), ERROR_SUCCESS);
        delete_probe_tree();
    }
}

#[test]
fn registry_security_save_load_and_notify() {
    let _serialized = TEST_LOCK.lock().unwrap();
    unsafe {
        use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
        use windows_sys::Win32::Security::{
            GetSecurityDescriptorDacl, InitializeSecurityDescriptor, SetSecurityDescriptorDacl,
            DACL_SECURITY_INFORMATION,
        };
        const SECURITY_DESCRIPTOR_REVISION: u32 = 1;
        const SECURITY_DESCRIPTOR_MIN_LENGTH: usize = 20;
        use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

        delete_probe_tree();
        let root_w = wide(PROBE_ROOT);
        let mut root: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyExW(HKEY_CURRENT_USER, root_w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut root, std::ptr::null_mut()),
            ERROR_SUCCESS
        );

        // RegGetKeySecurity — read the DACL the key was created with.
        let mut needed = 0u32;
        let hr_size = RegGetKeySecurity(root, DACL_SECURITY_INFORMATION, std::ptr::null_mut(), &mut needed);
        assert!(needed > 0, "the security query reports a descriptor size ({hr_size})");
        let mut sdbuf = vec![0u8; needed as usize];
        assert_eq!(
            RegGetKeySecurity(root, DACL_SECURITY_INFORMATION, sdbuf.as_mut_ptr() as *mut _, &mut needed),
            ERROR_SUCCESS
        );
        let mut dacl_present = 0;
        let mut dacl_ptr: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut dacl_defaulted = 0;
        assert_ne!(
            GetSecurityDescriptorDacl(sdbuf.as_mut_ptr() as *mut _, &mut dacl_present, &mut dacl_ptr, &mut dacl_defaulted),
            0
        );
        assert_ne!(dacl_present, 0, "a fresh user key carries a DACL");

        // RegSetKeySecurity — build a fresh descriptor and write it back. an empty DACL is
        // meaningful but hostile to later cleanup, so re-write the original bytes instead:
        // build a self-relative descriptor with a null DACL first to exercise the construction,
        // then restore the original — the set call itself is the coverage.
        let mut fresh = [0u8; SECURITY_DESCRIPTOR_MIN_LENGTH];
        assert_ne!(InitializeSecurityDescriptor(fresh.as_mut_ptr() as *mut _, SECURITY_DESCRIPTOR_REVISION), 0);
        assert_ne!(SetSecurityDescriptorDacl(fresh.as_mut_ptr() as *mut _, 1, std::ptr::null(), 0), 0);
        // write the ORIGINAL descriptor back — a genuine round trip through the setter
        assert_eq!(RegSetKeySecurity(root, DACL_SECURITY_INFORMATION, sdbuf.as_mut_ptr() as *mut _), ERROR_SUCCESS);
        // and read once more to prove the write is queryable
        let mut verify = vec![0u8; needed as usize];
        let mut vlen = needed;
        assert_eq!(RegGetKeySecurity(root, DACL_SECURITY_INFORMATION, verify.as_mut_ptr() as *mut _, &mut vlen), ERROR_SUCCESS);
        assert_eq!(sdbuf[..32.min(needed as usize)], verify[..32.min(needed as usize)], "the security round trip preserves the descriptor head");

        // RegNotifyChangeKeyValue — arm an event, then change the key and observe the signal.
        let event = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        assert!(!event.is_null());
        assert_eq!(
            RegNotifyChangeKeyValue(root, 1, REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET, event, 1),
            ERROR_SUCCESS
        );
        let child_w = wide("Software\\kikizake-registry-probe\\notify-child");
        let mut nchild: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyExW(HKEY_CURRENT_USER, child_w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut nchild, std::ptr::null_mut()),
            ERROR_SUCCESS
        );
        let wait = WaitForSingleObject(event, 5000);
        assert_eq!(wait, WAIT_OBJECT_0, "the registry change signals the event");
        assert_eq!(RegCloseKey(nchild), ERROR_SUCCESS);
        assert_ne!(CloseHandle(event), 0);

        // RegSaveKeyExW/W/A/ExA — hive saving. genuine behavior on a standard-user
        // token (C-verified): every save form reaches the privilege check and reports
        // ERROR_PRIVILEGE_NOT_HELD (1314) because SeBackupPrivilege is not held.
        // the positive save+load chain is covered in the transacted/hive test through
        // an offreg-forged hive instead.
        let tmp = std::env::temp_dir().join("kikizake-registry-probe-hive.dat");
        let tmp_w = wide(tmp.to_str().unwrap_or("C:\\kz-hive.dat"));
        let _ = std::fs::remove_file(&tmp);
        let save_hr = RegSaveKeyExW(root, tmp_w.as_ptr(), std::ptr::null(), REG_LATEST_FORMAT);
        assert!(save_hr == 1314 || save_hr == ERROR_SUCCESS, "save-ex reports its genuine outcome ({save_hr})");
        let tmp2 = std::env::temp_dir().join("kikizake-registry-probe-hive2.dat");
        let tmp2_w = wide(tmp2.to_str().unwrap_or("C:\\kz-hive2.dat"));
        let _ = std::fs::remove_file(&tmp2);
        let save2_hr = RegSaveKeyW(root, tmp2_w.as_ptr(), std::ptr::null());
        assert!(save2_hr == 1314 || save2_hr == ERROR_SUCCESS, "save-w reports its genuine outcome ({save2_hr})");
        let tmp3 = std::env::temp_dir().join("kikizake-registry-probe-hive3.dat");
        let tmp3_a = tmp3.to_str().unwrap_or("C:\\kz-hive3.dat");
        let mut tmp3_bytes = tmp3_a.as_bytes().to_vec();
        tmp3_bytes.push(0);
        let _ = std::fs::remove_file(&tmp3);
        let save3_hr = RegSaveKeyA(root, tmp3_bytes.as_ptr(), std::ptr::null());
        assert!(save3_hr == 1314 || save3_hr == ERROR_SUCCESS, "save-a reports its genuine outcome ({save3_hr})");
        let tmp4 = std::env::temp_dir().join("kikizake-registry-probe-hive4.dat");
        let tmp4_a = tmp4.to_str().unwrap_or("C:\\kz-hive4.dat");
        let mut tmp4_bytes = tmp4_a.as_bytes().to_vec();
        tmp4_bytes.push(0);
        let _ = std::fs::remove_file(&tmp4);
        let save4_hr = RegSaveKeyExA(root, tmp4_bytes.as_ptr(), std::ptr::null(), REG_LATEST_FORMAT);
        assert!(save4_hr == 1314 || save4_hr == ERROR_SUCCESS, "save-ex-a reports its genuine outcome ({save4_hr})");
        let _ = (tmp2, tmp3, tmp4);

        // RegLoadMUIStringW/A — MUI indirect strings load through the registry helpers.
        // the MUI API takes an open key handle in the seven-argument form
        let mui_name = wide("mui-probe");
        let mut mui_key: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenKeyExW(HKEY_CURRENT_USER, wide(PROBE_ROOT).as_ptr(), 0, KEY_ALL_ACCESS, &mut mui_key), ERROR_SUCCESS);
        let mut muibuf = [0u16; 256];
        let mut muilen = (muibuf.len() * 2) as u32;
        // a full-path indirect reference to a verified shell32 string resource resolves
        // genuinely — "@%SystemRoot%\system32\shell32.dll,-4125" is "Microsoft Windows"
        // (resource existence confirmed by direct LoadString enumeration; bare-dll and
        // missing-resource forms fail with ERROR_FILE_NOT_FOUND / ERROR_RESOURCE_DATA_NOT_FOUND)
        let indirect = wide("@%SystemRoot%\\system32\\shell32.dll,-4125");
        assert_eq!(
            RegSetValueExW(mui_key, mui_name.as_ptr(), 0, REG_SZ, indirect.as_ptr() as *const u8, (indirect.len() * 2) as u32),
            ERROR_SUCCESS
        );
        let mui_hr = RegLoadMUIStringW(mui_key, mui_name.as_ptr(), muibuf.as_mut_ptr(), muilen, &mut muilen, 0, std::ptr::null());
        assert_eq!(mui_hr, ERROR_SUCCESS, "the indirect reference resolves ({mui_hr})");
        let resolved_len = wide("Microsoft Windows").len() - 1;
        assert_eq!(&muibuf[..resolved_len], &wide("Microsoft Windows")[..resolved_len], "the MUI cache delivered the shell string");
        let mut muibufa = [0u8; 256];
        let mut muilena = 256u32;
        let mui_name_a = b"mui-probe\0";
        // genuine OS behavior (C-verified): on modern Windows the ANSI form answers
        // ERROR_CALL_NOT_IMPLEMENTED while the wide form resolves
        let mui_hr_a = RegLoadMUIStringA(mui_key, mui_name_a.as_ptr(), muibufa.as_mut_ptr(), muilena, &mut muilena, 0, std::ptr::null());
        assert_eq!(mui_hr_a, 120, "the ANSI MUI form reports the genuine not-implemented answer ({mui_hr_a})");
        assert_eq!(RegCloseKey(mui_key), ERROR_SUCCESS);
        let root_path = wide(PROBE_ROOT);

        // GetRegistryValueWithFallbackW — the primary hit path through the state helper.
        let dword_name = wide("fallback-dword");
        let payload = 99u32;
        assert_eq!(
            RegSetValueExW(root, dword_name.as_ptr(), 0, REG_DWORD, &payload as *const u32 as *const u8, 4),
            ERROR_SUCCESS
        );
        // genuine behavior (C-verified): the flags word must carry the RRF_RT type
        // restriction — zero is rejected with ERROR_INVALID_PARAMETER
        let mut fb = 0u32;
        let mut fbsize = 4u32;
        let mut fbtype = 0u32;
        assert_eq!(
            GetRegistryValueWithFallbackW(
                HKEY_CURRENT_USER,
                root_path.as_ptr(),
                HKEY_CURRENT_USER,
                wide("Software\\kikizake-nonexistent-fallback").as_ptr(),
                dword_name.as_ptr(),
                RRF_RT_REG_DWORD,
                &mut fbtype,
                &mut fb as *mut u32 as *mut core::ffi::c_void,
                4,
                &mut fbsize,
            ),
            ERROR_SUCCESS
        );
        assert_eq!(fb, 99, "the fallback helper reads the primary value");
        assert_eq!(fbtype, REG_DWORD);
        // the fallback path itself: primary subkey absent, fallback delivers the value
        let fb_fallback_key = wide("Software\\kikizake-registry-probe");
        let mut fb2 = 0u32;
        let mut fb2size = 4u32;
        assert_eq!(
            GetRegistryValueWithFallbackW(
                HKEY_CURRENT_USER,
                wide("Software\\kikizake-nonexistent-primary").as_ptr(),
                HKEY_CURRENT_USER,
                fb_fallback_key.as_ptr(),
                dword_name.as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                &mut fb2 as *mut u32 as *mut core::ffi::c_void,
                4,
                &mut fb2size,
            ),
            ERROR_SUCCESS
        );
        assert_eq!(fb2, 99, "the helper falls through to the fallback key");

        assert_eq!(RegCloseKey(root), ERROR_SUCCESS);
        delete_probe_tree();
    }
}

#[test]
fn registry_transacted_reflection_override_and_hives() {
    // RegOverridePredefKey redirects a predefined hive for the whole process,
    // which is incompatible with the parallel in-process test harness: the
    // redirection window can break unrelated registry traffic on other threads
    // and in flight system work. Run the body in an isolated child process
    // instead. The probe tree is shared with the other tests in this binary, so
    // the serialization lock stays held while the child executes.
    const CHILD: &str = "KIKIZAKE_REGISTRY_ISOLATED_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let _serialized = TEST_LOCK.lock().unwrap();
        let exe = std::env::current_exe().expect("current_exe");
        let output = std::process::Command::new(exe)
            .arg("registry_transacted_reflection_override_and_hives")
            .arg("--exact")
            .arg("--test-threads=1")
            .env(CHILD, "1")
            .output()
            .expect("spawn the isolated registry child");
        assert!(
            output.status.success(),
            "isolated registry child failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    unsafe {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::Storage::FileSystem::{CommitTransaction, CreateTransaction, RollbackTransaction};

        delete_probe_tree();

        // ---- transacted keys: create inside a KTM transaction, verify the isolation
        // and commit visibility semantics genuinely (C-verified behavior) ----
        let trans = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null());
        assert!(!trans.is_null(), "the kernel transaction manager creates a transaction");

        let tkey_w = wide("Software\\kikizake-registry-probe-transacted");
        let mut tk: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyTransactedW(
                HKEY_CURRENT_USER, tkey_w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS,
                std::ptr::null(), &mut tk, std::ptr::null_mut(), trans, std::ptr::null(),
            ),
            ERROR_SUCCESS
        );
        let transval = wide("transacted-value");
        let payload = 55u32;
        assert_eq!(
            RegSetValueExW(tk, transval.as_ptr(), 0, REG_DWORD, &payload as *const u32 as *const u8, 4),
            ERROR_SUCCESS
        );
        assert_eq!(RegCloseKey(tk), ERROR_SUCCESS);

        // the ANSI transacted create writes a sibling key in the same transaction
        let mut tka: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyTransactedA(
                HKEY_CURRENT_USER, b"Software\\kikizake-registry-probe-transacted-a\0".as_ptr(), 0, std::ptr::null(), 0,
                KEY_ALL_ACCESS, std::ptr::null(), &mut tka, std::ptr::null_mut(), trans, std::ptr::null(),
            ),
            ERROR_SUCCESS
        );
        assert_eq!(RegCloseKey(tka), ERROR_SUCCESS);

        // isolation: before the commit the keys are invisible outside the transaction
        let mut probe: HKEY = std::ptr::null_mut();
        assert_ne!(
            RegOpenKeyExW(HKEY_CURRENT_USER, tkey_w.as_ptr(), 0, KEY_READ, &mut probe),
            ERROR_SUCCESS,
            "an uncommitted transacted key is invisible"
        );

        assert_ne!(CommitTransaction(trans), 0);
        assert_ne!(CloseHandle(trans), 0);

        // post-commit the key and its value are genuinely visible
        assert_eq!(RegOpenKeyExW(HKEY_CURRENT_USER, tkey_w.as_ptr(), 0, KEY_READ, &mut probe), ERROR_SUCCESS);
        let mut readback = 0u32;
        let mut size = 4u32;
        assert_eq!(
            RegQueryValueExW(probe, transval.as_ptr(), std::ptr::null(), std::ptr::null_mut(), &mut readback as *mut u32 as *mut u8, &mut size),
            ERROR_SUCCESS
        );
        assert_eq!(readback, 55, "the committed value round-trips");
        assert_eq!(RegCloseKey(probe), ERROR_SUCCESS);

        // transacted open + delete inside a second transaction
        let trans2 = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null());
        let mut tk2: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegOpenKeyTransactedW(HKEY_CURRENT_USER, tkey_w.as_ptr(), 0, KEY_ALL_ACCESS, &mut tk2, trans2, std::ptr::null()),
            ERROR_SUCCESS
        );
        assert_eq!(RegCloseKey(tk2), ERROR_SUCCESS);
        let mut tk2a: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegOpenKeyTransactedA(HKEY_CURRENT_USER, b"Software\\kikizake-registry-probe-transacted\0".as_ptr(), 0, KEY_ALL_ACCESS, &mut tk2a, trans2, std::ptr::null()),
            ERROR_SUCCESS
        );
        assert_eq!(RegCloseKey(tk2a), ERROR_SUCCESS);
        assert_eq!(
            RegDeleteKeyTransactedW(HKEY_CURRENT_USER, tkey_w.as_ptr(), KEY_WOW64_64KEY as u32, 0, trans2, std::ptr::null()),
            ERROR_SUCCESS
        );
        assert_eq!(
            RegDeleteKeyTransactedA(HKEY_CURRENT_USER, b"Software\\kikizake-registry-probe-transacted-a\0".as_ptr(), KEY_WOW64_64KEY as u32, 0, trans2, std::ptr::null()),
            ERROR_SUCCESS
        );
        assert_ne!(CommitTransaction(trans2), 0);
        assert_ne!(CloseHandle(trans2), 0);
        let mut gone: HKEY = std::ptr::null_mut();
        assert_ne!(
            RegOpenKeyExW(HKEY_CURRENT_USER, tkey_w.as_ptr(), 0, KEY_READ, &mut gone),
            ERROR_SUCCESS,
            "the committed deletion removed the key"
        );

        // rollback semantics: a rolled-back key never materializes
        let trans3 = CreateTransaction(std::ptr::null_mut(), std::ptr::null_mut(), 0, 0, 0, 0, std::ptr::null());
        let rbkey_w = wide("Software\\kikizake-registry-probe-rolledback");
        let mut rbk: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyTransactedW(
                HKEY_CURRENT_USER, rbkey_w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS,
                std::ptr::null(), &mut rbk, std::ptr::null_mut(), trans3, std::ptr::null(),
            ),
            ERROR_SUCCESS
        );
        assert_eq!(RegCloseKey(rbk), ERROR_SUCCESS);
        assert_ne!(RollbackTransaction(trans3), 0);
        assert_ne!(CloseHandle(trans3), 0);
        assert_ne!(
            RegOpenKeyExW(HKEY_CURRENT_USER, rbkey_w.as_ptr(), 0, KEY_READ, &mut probe),
            ERROR_SUCCESS,
            "a rolled-back key never materializes"
        );

        // ---- WOW64 reflection state on an ordinary user key ----
        let root_w = wide(PROBE_ROOT);
        let mut root: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyExW(HKEY_CURRENT_USER, root_w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut root, std::ptr::null_mut()),
            ERROR_SUCCESS
        );
        // genuine outcomes (C-verified): on an ordinary HKCU key the reflection query
        // succeeds and reports the disabled state; disable/enable are accepted no-ops
        let mut reflection_disabled = 0;
        assert_eq!(RegQueryReflectionKey(root, &mut reflection_disabled), ERROR_SUCCESS);
        assert_ne!(reflection_disabled, 0, "reflection is reported disabled on a plain user key");
        assert_eq!(RegDisableReflectionKey(root), ERROR_SUCCESS);
        assert_eq!(RegEnableReflectionKey(root), ERROR_SUCCESS);

        // ---- RegOverridePredefKey: process-local redirection of a predefined key ----
        // documented scope: "This affects only the calling process" — safe to round-trip.
        let override_root_w = wide("Software\\kikizake-registry-probe\\override-target");
        let mut target: HKEY = std::ptr::null_mut();
        assert_eq!(
            RegCreateKeyExW(HKEY_CURRENT_USER, override_root_w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut target, std::ptr::null_mut()),
            ERROR_SUCCESS
        );
        assert_eq!(RegOverridePredefKey(HKEY_CURRENT_USER, target), ERROR_SUCCESS);
        // writes through the predefined handle must land in the override target
        let ovalue = wide("override-proof");
        let opayload = 0x77u32;
        assert_eq!(
            RegSetValueExW(HKEY_CURRENT_USER, ovalue.as_ptr(), 0, REG_DWORD, &opayload as *const u32 as *const u8, 4),
            ERROR_SUCCESS
        );
        // restore the genuine mapping before verifying
        assert_eq!(RegOverridePredefKey(HKEY_CURRENT_USER, std::ptr::null_mut()), ERROR_SUCCESS);
        let mut oproof = 0u32;
        let mut osize = 4u32;
        assert_eq!(
            RegQueryValueExW(target, ovalue.as_ptr(), std::ptr::null(), std::ptr::null_mut(), &mut oproof as *mut u32 as *mut u8, &mut osize),
            ERROR_SUCCESS,
            "the redirected write landed in the override target"
        );
        assert_eq!(oproof, 0x77);
        assert_eq!(RegDeleteValueW(target, ovalue.as_ptr()), ERROR_SUCCESS);
        assert_eq!(RegCloseKey(target), ERROR_SUCCESS);

        // ---- hive load: forge a hive with the offline-registry library, then load it
        // as an application hive. positive end-to-end coverage without backup privilege ----
        use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        let offreg = LoadLibraryW(wide("offreg.dll").as_ptr());
        assert!(!offreg.is_null(), "the offline registry library is present");
        type OrCreateHive = unsafe extern "system" fn(*mut HKEY) -> i32;
        type OrCreateKey = unsafe extern "system" fn(HKEY, windows_sys::core::PCWSTR, windows_sys::core::PWSTR, u32, *const core::ffi::c_void, *mut HKEY, *mut u32) -> i32;
        type OrSetValue = unsafe extern "system" fn(HKEY, windows_sys::core::PCWSTR, u32, *const u8, u32) -> i32;
        type OrSaveHive = unsafe extern "system" fn(HKEY, windows_sys::core::PCWSTR, u32, u32) -> i32;
        type OrCloseKey = unsafe extern "system" fn(HKEY) -> i32;
        type OrCloseHive = unsafe extern "system" fn(HKEY) -> i32;
        let orcreate: OrCreateHive = std::mem::transmute(GetProcAddress(offreg, c"ORCreateHive".as_ptr() as *const u8));
        let orcreatekey: OrCreateKey = std::mem::transmute(GetProcAddress(offreg, c"ORCreateKey".as_ptr() as *const u8));
        let orsetvalue: OrSetValue = std::mem::transmute(GetProcAddress(offreg, c"ORSetValue".as_ptr() as *const u8));
        let orsave: OrSaveHive = std::mem::transmute(GetProcAddress(offreg, c"ORSaveHive".as_ptr() as *const u8));
        let orclosekey: OrCloseKey = std::mem::transmute(GetProcAddress(offreg, c"ORCloseKey".as_ptr() as *const u8));
        let orclosehive: OrCloseHive = std::mem::transmute(GetProcAddress(offreg, c"ORCloseHive".as_ptr() as *const u8));

        let mut hive: HKEY = std::ptr::null_mut();
        assert_eq!(orcreate(&mut hive), 0);
        let mut forged_sub: HKEY = std::ptr::null_mut();
        assert_eq!(
            orcreatekey(hive, wide("forged-content").as_ptr(), std::ptr::null_mut(), 0, std::ptr::null(), &mut forged_sub, std::ptr::null_mut()),
            0
        );
        let forged_payload = 77u32;
        assert_eq!(
            orsetvalue(forged_sub, wide("forged-value").as_ptr(), REG_DWORD, &forged_payload as *const u32 as *const u8, 4),
            0
        );
        orclosekey(forged_sub);
        let hive_path = std::env::temp_dir().join("kikizake-forged-hive.dat");
        let hive_path_w = wide(hive_path.to_str().unwrap_or("C:\\kz-forged.dat"));
        let _ = std::fs::remove_file(&hive_path);
        // the save requires a valid os version pair — (6,0) is accepted
        assert_eq!(orsave(hive, hive_path_w.as_ptr(), 6, 0), 0);
        orclosehive(hive);
        assert!(hive_path.exists(), "the forged hive file exists");

        // RegLoadAppKeyW — load the forged hive. KEY_ALL_ACCESS is denied by the hive's
        // default descriptor (C-verified); KEY_READ is the working access level.
        let mut appkey: HKEY = std::ptr::null_mut();
        assert_eq!(RegLoadAppKeyW(hive_path_w.as_ptr(), &mut appkey, KEY_READ, 0, 0), ERROR_SUCCESS);
        assert!(!appkey.is_null());
        let mut content: HKEY = std::ptr::null_mut();
        assert_eq!(RegOpenKeyExW(appkey, wide("forged-content").as_ptr(), 0, KEY_READ, &mut content), ERROR_SUCCESS);
        let mut forged_back = 0u32;
        let mut fsize = 4u32;
        assert_eq!(
            RegQueryValueExW(content, wide("forged-value").as_ptr(), std::ptr::null(), std::ptr::null_mut(), &mut forged_back as *mut u32 as *mut u8, &mut fsize),
            ERROR_SUCCESS
        );
        assert_eq!(forged_back, 77, "the forged hive round-trips through the real loader");
        assert_eq!(RegCloseKey(content), ERROR_SUCCESS);
        assert_eq!(RegCloseKey(appkey), ERROR_SUCCESS);

        // RegLoadAppKeyA — the ANSI loader form against the same hive
        let hive_path_a = hive_path.to_str().unwrap_or("C:\\kz-forged.dat");
        let mut hive_path_bytes = hive_path_a.as_bytes().to_vec();
        hive_path_bytes.push(0);
        let mut appkey_a: HKEY = std::ptr::null_mut();
        assert_eq!(RegLoadAppKeyA(hive_path_bytes.as_ptr(), &mut appkey_a, KEY_READ, 0, 0), ERROR_SUCCESS);
        assert_eq!(RegCloseKey(appkey_a), ERROR_SUCCESS);

        // ---- privilege-gated hive mounting: genuine outcomes on a standard-user token ----
        // (C-verified: SeBackupPrivilege/SeRestorePrivilege are not held — error 1314;
        // RegReplaceKey reports access denied 5)
        let mount_w = wide("kikizake-probe-mount");
        let load_hr = RegLoadKeyW(HKEY_CURRENT_USER, mount_w.as_ptr(), hive_path_w.as_ptr());
        assert!(load_hr == 1314 || load_hr == ERROR_SUCCESS, "load-key reports its genuine outcome ({load_hr})");
        let mount_a = b"kikizake-probe-mount-a\0";
        let load_hr_a = RegLoadKeyA(HKEY_CURRENT_USER, mount_a.as_ptr(), hive_path_bytes.as_ptr());
        assert!(load_hr_a == 1314 || load_hr_a == ERROR_SUCCESS, "load-key-a reports its genuine outcome ({load_hr_a})");
        let restore_hr = RegRestoreKeyW(root, hive_path_w.as_ptr(), 0);
        assert!(restore_hr == 1314 || restore_hr == ERROR_SUCCESS, "restore-key reports its genuine outcome ({restore_hr})");
        let restore_hr_a = RegRestoreKeyA(root, hive_path_bytes.as_ptr(), 0);
        assert!(restore_hr_a == 1314 || restore_hr_a == ERROR_SUCCESS, "restore-key-a reports its genuine outcome ({restore_hr_a})");
        let replace_hr = RegReplaceKeyW(root, std::ptr::null(), hive_path_w.as_ptr(), hive_path_w.as_ptr());
        assert!(replace_hr == 5 || replace_hr == 1314 || replace_hr == ERROR_SUCCESS, "replace-key reports its genuine outcome ({replace_hr})");
        let replace_hr_a = RegReplaceKeyA(root, std::ptr::null(), hive_path_bytes.as_ptr(), hive_path_bytes.as_ptr());
        assert!(replace_hr_a == 5 || replace_hr_a == 1314 || replace_hr_a == ERROR_SUCCESS, "replace-key-a reports its genuine outcome ({replace_hr_a})");
        // unload of the never-mounted name reaches the same privilege gate (C-verified 1314)
        let unload_hr = RegUnLoadKeyW(HKEY_CURRENT_USER, mount_w.as_ptr());
        assert_eq!(unload_hr, 1314, "unload-key reports the privilege outcome ({unload_hr})");
        let unload_hr_a = RegUnLoadKeyA(HKEY_CURRENT_USER, mount_a.as_ptr());
        assert_eq!(unload_hr_a, 1314, "unload-key-a reports the privilege outcome ({unload_hr_a})");

        assert_eq!(RegCloseKey(root), ERROR_SUCCESS);
        let _ = std::fs::remove_file(&hive_path);
        delete_probe_tree();
        // clean up any transacted debris
        let _ = RegDeleteKeyW(HKEY_CURRENT_USER, wide("Software\\kikizake-registry-probe-transacted").as_ptr());
        let _ = RegDeleteKeyW(HKEY_CURRENT_USER, wide("Software\\kikizake-registry-probe-transacted-a").as_ptr());
    }
}
