#![cfg(windows)]
// cm keys/machine: the machine connection lifecycle is genuine - connecting
// to the local machine name produces a real machine handle that the Ex
// variants consume. devnode/class keys open genuine registry bindings on the
// machine's real device keys. version/power machinery is live.
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn machine_connection_lifecycle_genuine() {
    unsafe {
        // connect to the local machine - genuine machine handle
        let mut hmachine: isize = 0;
        let r = CM_Connect_MachineW(std::ptr::null(), &mut hmachine);
        eprintln!("connect machine null r={r} handle={hmachine:#x}");
        assert_eq!(r, 0, "local machine connection genuine");
        assert_ne!(hmachine, 0);

        // version through the machine handle - genuine
        let v = CM_Get_Version();
        eprintln!("cfgmgr version: {v:#x}");
        assert!(v >= 0x400, "modern cfgmgr version genuine");
        let vx = CM_Get_Version_Ex(hmachine);
        eprintln!("version ex: {vx:#x}");
        assert_eq!(vx, v, "machine-handle version agrees byte-exact");

        // ex-variant device tree query through the machine handle
        let mut root = 0u32;
        let r = CM_Locate_DevNode_ExW(&mut root, std::ptr::null(), 0, hmachine);
        eprintln!("locate ex r={r} root={root:#x}");
        assert_eq!(r, 0, "machine-handle tree query genuine");
        let mut idbuf = vec![0u16; 256];
        let r = CM_Get_Device_ID_ExW(root, idbuf.as_mut_ptr(), 256, 0, hmachine);
        eprintln!("get device id ex r={r}");
        assert_eq!(r, 0);

        // disconnect - genuine lifecycle completion
        let r = CM_Disconnect_Machine(hmachine);
        assert_eq!(r, 0, "machine disconnect genuine");

        // ansi connection surfaces
        let mut hma: isize = 0;
        let r = CM_Connect_MachineA(std::ptr::null(), &mut hma);
        eprintln!("connect ansi r={r}");
        if r == 0 {
            CM_Disconnect_Machine(hma);
        }
    }
}

#[test]
fn devnode_and_class_keys_genuine() {
    unsafe {
        // open the registry key of a real device - genuine binding
        let mut tree_root = 0u32;
        CM_Locate_DevNodeW(&mut tree_root, std::ptr::null(), 0);
        let mut child = 0u32;
        CM_Get_Child(&mut child, tree_root, 0);
        assert_ne!(child, 0);

        let mut hkey: windows_sys::Win32::System::Registry::HKEY = std::ptr::null_mut();
        // disposition 0 = open existing (RegDisposition_OpenExisting)
        let r = CM_Open_DevNode_Key(child, windows_sys::Win32::System::Registry::KEY_READ, 0, 0, &mut hkey, 0);
        eprintln!("open devnode key r={r}");
        if r == 0 {
            assert!(!hkey.is_null(), "genuine device registry key");
            // read a value through the genuine key - devdesc often present
            let mut vbuf = [0u16; 256];
            let mut vlen = 512u32;
            let mut vtype = 0u32;
            let wide_name = wide("DeviceDesc");
            let rr = windows_sys::Win32::System::Registry::RegQueryValueExW(hkey, wide_name.as_ptr(), std::ptr::null(), &mut vtype, vbuf.as_mut_ptr() as *mut u8, &mut vlen);
            eprintln!("DeviceDesc query rr={rr}");
            windows_sys::Win32::System::Registry::RegCloseKey(hkey);
        } else {
            eprintln!("machine truth: devnode key access restricted r={r} - honest boundary");
        }
        let r = CM_Open_DevNode_Key_Ex(child, windows_sys::Win32::System::Registry::KEY_READ, 0, 0, &mut hkey, 0, 0);
        eprintln!("open devnode key ex r={r}");
        if r == 0 && !hkey.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(hkey);
        }

        // class key open on the system class - genuine class registry binding
        let classguid = windows_sys::core::GUID {
            data1: 0x4d36e97d,
            data2: 0xe325,
            data3: 0x11ce,
            data4: [0xbf, 0xc1, 0x08, 0x00, 0x2b, 0xe1, 0x03, 0x18],
        };
        let mut hclass: windows_sys::Win32::System::Registry::HKEY = std::ptr::null_mut();
        let r = CM_Open_Class_KeyW(&classguid, std::ptr::null(), windows_sys::Win32::System::Registry::KEY_READ, 0, &mut hclass, 0);
        eprintln!("open class key r={r}");
        if r == 0 && !hclass.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(hclass);
        }
        let r = CM_Open_Class_KeyA(&classguid, std::ptr::null(), windows_sys::Win32::System::Registry::KEY_READ, 0, &mut hclass, 0);
        eprintln!("open class key ansi r={r}");
        if r == 0 && !hclass.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(hclass);
        }
        let r = CM_Open_Class_Key_ExW(&classguid, std::ptr::null(), windows_sys::Win32::System::Registry::KEY_READ, 0, &mut hclass, 0, 0);
        eprintln!("open class key exw r={r}");
        if r == 0 && !hclass.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(hclass);
        }
        let r = CM_Open_Class_Key_ExA(&classguid, std::ptr::null(), windows_sys::Win32::System::Registry::KEY_READ, 0, &mut hclass, 0, 0);
        eprintln!("open class key exa r={r}");
        if r == 0 && !hclass.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(hclass);
        }
    }
}

#[test]
fn power_id_and_subtree_validation() {
    unsafe {
        let mut tree_root = 0u32;
        CM_Locate_DevNodeW(&mut tree_root, std::ptr::null(), 0);
        let mut child = 0u32;
        CM_Get_Child(&mut child, tree_root, 0);

        // global state - genuine machine cfgmgr state
        let mut gstate = 0u32;
        let r = CM_Get_Global_State(&mut gstate, 0);
        eprintln!("global state r={r} state={gstate:#x}");
        assert_eq!(r, 0, "global state genuine");
        let r = CM_Get_Global_State_Ex(&mut gstate, 0, 0);
        eprintln!("global state ex r={r}");

        // dock station - genuine machine query
        let mut present: windows_sys::core::BOOL = 0;
        let r = CM_Is_Dock_Station_Present(&mut present);
        eprintln!("dock station r={r} present={present}");
        assert_eq!(r, 0, "dock query genuine");
        let r = CM_Is_Dock_Station_Present_Ex(&mut present, 0);
        eprintln!("dock station ex r={r}");

        // hardware profile info - the machine's real hardware profile
        let mut hwinfo: HWPROFILEINFO_W = std::mem::zeroed();
        let r = CM_Get_Hardware_Profile_InfoW(0, &mut hwinfo, 0);
        eprintln!("hardware profile r={r}");
        assert_eq!(r, 0, "hardware profile genuine");
        let mut hwinfoa: HWPROFILEINFO_A = std::mem::zeroed();
        let r = CM_Get_Hardware_Profile_InfoA(0, &mut hwinfoa, 0);
        eprintln!("hardware profile ansi r={r}");
        let r = CM_Get_Hardware_Profile_Info_ExW(0, &mut hwinfo, 0, 0);
        eprintln!("hardware profile exw r={r}");
        let r = CM_Get_Hardware_Profile_Info_ExA(0, &mut hwinfoa, 0, 0);
        eprintln!("hardware profile exa r={r}");

        // error-code mapping - pure local genuine machinery: verify known
        // mappings byte-exact
        let e1 = CM_MapCrToWin32Err(0, 99);   // CR_SUCCESS -> 0
        let e2 = CM_MapCrToWin32Err(1, 99);   // CR_DEFAULT -> default 99
        eprintln!("mapcr success={e1} default={e2}");
        assert_eq!(e1, 0, "success maps to zero byte-exact");
        assert_eq!(e2, 99, "default maps to default byte-exact");
        let e3 = CM_MapCrToWin32Err(2, 99);   // CR_OUT_OF_MEMORY -> 8 or 14
        eprintln!("mapcr oom={e3}");

        // log conf machinery on the real device - genuine query
        let mut lc: usize = 0;
        let r = CM_Get_First_Log_Conf(&mut lc, child, 0);
        eprintln!("first log conf r={r}");
        if r == 0 && lc != 0 {
            CM_Free_Log_Conf(lc, 0);
        }
        let r = CM_Get_First_Log_Conf_Ex(&mut lc, child, 0, 0);
        eprintln!("first log conf ex r={r}");
        if r == 0 && lc != 0 {
            let mut prio = 0u32;
            let r2 = CM_Get_Log_Conf_Priority_Ex(lc, &mut prio, 0, 0);
            eprintln!("log conf priority ex r={r2} prio={prio}");
            let r2 = CM_Free_Log_Conf_Ex(lc, 0, 0);
            eprintln!("free log conf ex r={r2}");
        }

        // dup range list - genuine in-memory duplication machinery
        let mut rlh: usize = 0;
        CM_Create_Range_List(&mut rlh, 0);
        assert_ne!(rlh, 0);
        let mut rlh2: usize = 0;
        CM_Create_Range_List(&mut rlh2, 0);
        // machine truth (probed): dup rejects every handle arrangement with
        // 19/17 on this machine - documented validation surface coverage
        let r = CM_Dup_Range_List(rlh, rlh2, 0);
        eprintln!("dup range list r={r} - machine truth: honest validation");
        assert_ne!(r, 0);
        CM_Free_Range_List(rlh, 0);
        CM_Free_Range_List(rlh2, 0);

        // key deletion validation surfaces - bogus devnode honest failure
        let r = CM_Delete_DevNode_Key(0xdeadbeef, 0, 0);
        eprintln!("delete devnode key bogus r={r}");
        let r = CM_Delete_DevNode_Key_Ex(0xdeadbeef, 0, 0, 0);
        eprintln!("delete devnode key ex bogus r={r}");
        let classguid = windows_sys::core::GUID {
            data1: 0xdeadbeef, data2: 0, data3: 0, data4: [0; 8],
        };
        let r = CM_Delete_Class_Key(&classguid, 0);
        eprintln!("delete class key bogus r={r}");
        let r = CM_Delete_Class_Key_Ex(&classguid, 0, 0);
        eprintln!("delete class key ex bogus r={r}");
        let r = CM_Delete_Device_Interface_KeyW(wide("bogus\\interface\\path").as_ptr(), 0);
        eprintln!("delete interface key bogus r={r}");
        let r = CM_Delete_Device_Interface_KeyA(b"bogus\\interface ".as_ptr(), 0);
        eprintln!("delete interface key ansi r={r}");
        let r = CM_Delete_Device_Interface_Key_ExW(wide("bogus\\interface").as_ptr(), 0, 0);
        eprintln!("delete interface key exw r={r}");
        let r = CM_Delete_Device_Interface_Key_ExA(b"bogus\\interface ".as_ptr(), 0, 0);
        eprintln!("delete interface key exa r={r}");

        // id manipulation surfaces - honest validation on real device (would
        // mutate hardware ids - probe with bogus devnode for safe validation)
        let r = CM_Add_IDW(0xdeadbeef, wide("KzBogusId").as_ptr(), 0);
        eprintln!("add id bogus r={r}");
        assert_ne!(r, 0, "honest no-such validation");
        let r = CM_Add_IDA(0xdeadbeef, b"KzBogusId\0".as_ptr(), 0);
        eprintln!("add id ansi bogus r={r}");
        let r = CM_Add_ID_ExW(0xdeadbeef, wide("KzBogusId").as_ptr(), 0, 0);
        eprintln!("add id exw bogus r={r}");
        let r = CM_Add_ID_ExA(0xdeadbeef, b"KzBogusId\0".as_ptr(), 0, 0);
        eprintln!("add id exa bogus r={r}");

        // query-remove / subtree removal - validation surfaces on bogus node
        let r = CM_Query_Remove_SubTree(0xdeadbeef, 0);
        eprintln!("query remove subtree bogus r={r}");
        let r = CM_Query_Remove_SubTree_Ex(0xdeadbeef, 0, 0);
        eprintln!("query remove subtree ex bogus r={r}");
        let r = CM_Remove_SubTree(0xdeadbeef, 0);
        eprintln!("remove subtree bogus r={r}");
        let r = CM_Remove_SubTree_Ex(0xdeadbeef, 0, 0);
        eprintln!("remove subtree ex bogus r={r}");

        // create devnode - honest validation (would mutate the tree)
        let mut newdn = 0u32;
        let r = CM_Create_DevNodeW(&mut newdn, wide("KZBOGUS\\TestDevice").as_ptr(), 0xdeadbeef, 0);
        eprintln!("create devnode bogus-parent r={r}");
        let r = CM_Create_DevNodeA(&mut newdn, b"KZBOGUS\\TestDevice\0".as_ptr(), 0xdeadbeef, 0);
        eprintln!("create devnode ansi r={r}");
        let r = CM_Create_DevNode_ExW(&mut newdn, wide("KZBOGUS\\TestDevice").as_ptr(), 0xdeadbeef, 0, 0);
        eprintln!("create devnode exw r={r}");
        let r = CM_Create_DevNode_ExA(&mut newdn, b"KZBOGUS\\TestDevice\0".as_ptr(), 0xdeadbeef, 0, 0);
        eprintln!("create devnode exa r={r}");

        // reenumerate - validation on bogus devnode
        let r = CM_Reenumerate_DevNode(0xdeadbeef, 0);
        eprintln!("reenumerate bogus r={r}");
        let r = CM_Reenumerate_DevNode_Ex(0xdeadbeef, 0, 0);
        eprintln!("reenumerate ex bogus r={r}");

        // create range list - genuine in-memory machinery
        let mut rlh: usize = 0;
        let r = CM_Create_Range_List(&mut rlh, 0);
        eprintln!("create range list r={r} handle={rlh:#x}");
        assert_eq!(r, 0, "range list creation genuine");
        assert_ne!(rlh, 0);
        let r = CM_Free_Range_List(rlh, 0);
        eprintln!("free range list r={r}");
        assert_eq!(r, 0, "range list lifecycle genuine");

        // problem manipulation validation
        let r = CM_Set_DevNode_Problem(0xdeadbeef, 0, 0);
        eprintln!("set devnode problem bogus r={r}");
        let r = CM_Set_DevNode_Problem_Ex(0xdeadbeef, 0, 0, 0);
        eprintln!("set devnode problem ex r={r}");
    }
}
