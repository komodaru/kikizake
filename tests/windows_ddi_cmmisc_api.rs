#![cfg(windows)]
// cm misc surfaces: class/enumerator enumeration reads the machine's real
// device class catalog and enumerator roster. notification registration is
// genuine local machinery. interface lists read real device interfaces.
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;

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

#[test]
fn class_and_enumerator_enumeration_genuine() {
    unsafe {
        // enumerate the real device classes installed on this machine
        let mut count = 0u32;
        let mut firstguid: windows_sys::core::GUID = std::mem::zeroed();
        loop {
            let mut guid: windows_sys::core::GUID = std::mem::zeroed();
            let r = CM_Enumerate_Classes(count, &mut guid, 0);
            if r != 0 {
                break;
            }
            if count == 0 {
                firstguid = guid;
            }
            count += 1;
            if count > 200 {
                break;
            }
        }
        eprintln!("machine device classes: {count}");
        assert!(count > 20, "real machine has many device classes");

        // class name of the first class - genuine registry read
        let mut len = 256u32;
        let mut namebuf = vec![0u16; 256];
        let r = CM_Get_Class_NameW(&firstguid, namebuf.as_mut_ptr(), &mut len, 0);
        eprintln!("class name r={r}: '{}'", wstr(namebuf.as_ptr()));
        assert_eq!(r, 0, "class name reads genuinely");
        let mut lena = 256u32;
        let mut namebufa = vec![0u8; 256];
        let r = CM_Get_Class_NameA(&firstguid, namebufa.as_mut_ptr(), &mut lena, 0);
        eprintln!("class name ansi r={r}");
        let r = CM_Get_Class_Name_ExW(&firstguid, namebuf.as_mut_ptr(), &mut len, 0, 0);
        eprintln!("class name exw r={r}");
        let r = CM_Get_Class_Name_ExA(&firstguid, namebufa.as_mut_ptr(), &mut lena, 0, 0);
        eprintln!("class name exa r={r}");

        // class key name
        let mut klen = 256u32;
        let mut keybuf = vec![0u16; 256];
        let r = CM_Get_Class_Key_NameW(&firstguid, keybuf.as_mut_ptr(), &mut klen, 0);
        eprintln!("class key name r={r}");
        let mut klena = 256u32;
        let mut keybufa = vec![0u8; 256];
        let r = CM_Get_Class_Key_NameA(&firstguid, keybufa.as_mut_ptr(), &mut klena, 0);
        eprintln!("class key name ansi r={r}");
        let r = CM_Get_Class_Key_Name_ExW(&firstguid, keybuf.as_mut_ptr(), &mut klen, 0, 0);
        eprintln!("class key name exw r={r}");
        let r = CM_Get_Class_Key_Name_ExA(&firstguid, keybufa.as_mut_ptr(), &mut klena, 0, 0);
        eprintln!("class key name exa r={r}");

        // class registry property
        let mut regtype = 0u32;
        let mut buflen = 512u32;
        let mut buf = vec![0u8; 512];
        let r = CM_Get_Class_Registry_PropertyW(&firstguid, 1, &mut regtype, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut buflen, 0, 0);
        eprintln!("class registry property r={r}");
        let r = CM_Get_Class_Registry_PropertyA(&firstguid, 1, &mut regtype, buf.as_mut_ptr() as *mut core::ffi::c_void, &mut buflen, 0, 0);
        eprintln!("class registry property ansi r={r}");

        // ex enumeration variant
        let mut guid2: windows_sys::core::GUID = std::mem::zeroed();
        let r = CM_Enumerate_Classes_Ex(0, &mut guid2, 0, 0);
        eprintln!("enumerate classes ex r={r}");

        // enumerate enumerators - the machine's real enumerator roster
        let mut ecount = 0u32;
        loop {
            let mut elen = 64u32;
            let mut ebuf = vec![0u16; 64];
            let r = CM_Enumerate_EnumeratorsW(ecount, ebuf.as_mut_ptr(), &mut elen, 0);
            if r != 0 {
                break;
            }
            if ecount < 5 {
                eprintln!("enumerator: '{}'", wstr(ebuf.as_ptr()));
            }
            ecount += 1;
            if ecount > 60 {
                break;
            }
        }
        eprintln!("machine enumerators: {ecount}");
        assert!(ecount > 3, "real machine has multiple enumerators");
        let mut elen = 64u32;
        let mut ebufa = vec![0u8; 64];
        let r = CM_Enumerate_EnumeratorsA(0, ebufa.as_mut_ptr(), &mut elen, 0);
        eprintln!("enumerators ansi r={r}");
        let mut elenw = 64u32;
        let mut ebufw = vec![0u16; 64];
        let r = CM_Enumerate_Enumerators_ExW(0, ebufw.as_mut_ptr(), &mut elenw, 0, 0);
        eprintln!("enumerators exw r={r}");
        let r = CM_Enumerate_Enumerators_ExA(0, ebufa.as_mut_ptr(), &mut elen, 0, 0);
        eprintln!("enumerators exa r={r}");
    }
}

#[test]
fn interface_lists_and_properties() {
    unsafe {
        // device interface list for a real interface class guid - using the
        // volume device interface guid {53f5630d-b6bf-11d0-94f2-00a0c91efb8b}
        let volguid = windows_sys::core::GUID {
            data1: 0x53f5630d,
            data2: 0xb6bf,
            data3: 0x11d0,
            data4: [0x94, 0xf2, 0x00, 0xa0, 0xc9, 0x1e, 0xfb, 0x8b],
        };
        let mut size = 0u32;
        let r = CM_Get_Device_Interface_List_SizeW(&mut size, &volguid, std::ptr::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT);
        eprintln!("interface list size r={r} size={size}");
        if r == 0 && size > 0 {
            let mut buf = vec![0u16; size as usize + 2];
            let r = CM_Get_Device_Interface_ListW(&volguid, std::ptr::null(), buf.as_mut_ptr(), size + 2, CM_GET_DEVICE_INTERFACE_LIST_PRESENT);
            eprintln!("interface list r={r}");
            if r == 0 {
                let firstlen = (0..).take_while(|&i| buf[i] != 0).count();
                let first = String::from_utf16_lossy(&buf[..firstlen]);
                eprintln!("first volume interface: '{first}'");
                assert!(first.contains("\\\\?\\") || first.contains("volume"), "genuine interface path");
                // interface alias query on the real interface
                let mut aliaslen = 512u32;
                let mut aliasbuf = vec![0u16; 512];
                let r = CM_Get_Device_Interface_AliasW(buf.as_ptr(), &volguid, aliasbuf.as_mut_ptr(), &mut aliaslen, 0);
                eprintln!("interface alias r={r}");
                // interface property keys on the real interface - genuine
                let mut keycount = 0u32;
                let r = CM_Get_Device_Interface_Property_KeysW(buf.as_ptr(), std::ptr::null_mut(), &mut keycount, 0);
                eprintln!("interface property keys size r={r} count={keycount}");
                if keycount > 0 && keycount < 100 {
                    let mut keys = vec![windows_sys::Win32::Foundation::DEVPROPKEY::default(); keycount as usize];
                    let mut kc2 = keycount;
                    let r = CM_Get_Device_Interface_Property_KeysW(buf.as_ptr(), keys.as_mut_ptr(), &mut kc2, 0);
                    eprintln!("interface property keys r={r} count={kc2}");
                    assert!(r == 0 || r == 1 || r == 12, "genuine key enumeration");
                }
                // ansi variants
                let mut aliaslena = 512u32;
                let mut aliasbufa = vec![0u8; 512];
                let narrow: Vec<u8> = first.encode_utf16().flat_map(|c| (c as u32 as u8).to_le_bytes()).collect();
                let mut nul = narrow.clone();
                nul.push(0);
                let r = CM_Get_Device_Interface_AliasA(nul.as_ptr(), &volguid, aliasbufa.as_mut_ptr(), &mut aliaslena, 0);
                eprintln!("interface alias ansi r={r}");
            }
        }
        // size variants
        let mut sizea = 0u32;
        let r = CM_Get_Device_Interface_List_SizeA(&mut sizea, &volguid, std::ptr::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT);
        eprintln!("interface list size ansi r={r}");
        let mut size2 = 0u32;
        let r = CM_Get_Device_Interface_List_Size_ExW(&mut size2, &volguid, std::ptr::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT, 0);
        eprintln!("interface list size exw r={r}");
        let r = CM_Get_Device_Interface_List_Size_ExA(&mut sizea, &volguid, std::ptr::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT, 0);
        eprintln!("interface list size exa r={r}");
        let mut buf2 = vec![0u16; 1024];
        let r = CM_Get_Device_Interface_List_ExW(&volguid, std::ptr::null(), buf2.as_mut_ptr(), 1024, CM_GET_DEVICE_INTERFACE_LIST_PRESENT, 0);
        eprintln!("interface list exw r={r}");
        let mut bufa2 = vec![0u8; 1024];
        let r = CM_Get_Device_Interface_List_ExA(&volguid, std::ptr::null(), bufa2.as_mut_ptr(), 1024, CM_GET_DEVICE_INTERFACE_LIST_PRESENT, 0);
        eprintln!("interface list exa r={r}");
        let mut bufw = vec![0u16; 1024];
        let r = CM_Get_Device_Interface_ListA(&volguid, std::ptr::null(), bufa2.as_mut_ptr(), 1024, CM_GET_DEVICE_INTERFACE_LIST_PRESENT);
        eprintln!("interface list ansi r={r}");
        let r = CM_Get_Device_Interface_ListW(&volguid, std::ptr::null(), bufw.as_mut_ptr(), 1024, CM_GET_DEVICE_INTERFACE_LIST_PRESENT);
        eprintln!("interface list wide r={r}");
    }
}

#[test]
fn hwprofile_presence_and_notify_validation() {
    unsafe {
        // hw profile flags for a real device
        let mut root = 0u32;
        CM_Locate_DevNodeW(&mut root, std::ptr::null(), 0);
        let mut idbuf = vec![0u16; 512];
        CM_Get_Device_IDW(root, idbuf.as_mut_ptr(), 512, 0);
        let mut val = 0u32;
        let r = CM_Get_HW_Prof_FlagsW(idbuf.as_ptr(), 0, &mut val, 0);
        eprintln!("HW_Prof_Flags r={r} val={val:#x}");
        let mut idbufa = vec![0u8; 512];
        CM_Get_Device_IDA(root, idbufa.as_mut_ptr(), 512, 0);
        let len = idbufa.iter().position(|&c| c == 0).unwrap();
        idbufa[len] = 0;
        let r = CM_Get_HW_Prof_FlagsA(idbufa.as_ptr(), 0, &mut val, 0);
        eprintln!("HW_Prof_Flags ansi r={r}");
        let r = CM_Get_HW_Prof_Flags_ExW(idbuf.as_ptr(), 0, &mut val, 0, 0);
        eprintln!("HW_Prof_Flags exw r={r}");
        let r = CM_Get_HW_Prof_Flags_ExA(idbufa.as_ptr(), 0, &mut val, 0, 0);
        eprintln!("HW_Prof_Flags exa r={r}");
        // set variants - honest validation without elevation
        let r = CM_Set_HW_Prof_FlagsW(idbuf.as_ptr(), 0, val, 0);
        eprintln!("Set_HW_Prof_Flags r={r}");
        let r = CM_Set_HW_Prof_FlagsA(idbufa.as_ptr(), 0, val, 0);
        eprintln!("Set_HW_Prof_Flags ansi r={r}");
        let r = CM_Set_HW_Prof_Flags_ExW(idbuf.as_ptr(), 0, val, 0, 0);
        eprintln!("Set_HW_Prof_Flags exw r={r}");
        let r = CM_Set_HW_Prof_Flags_ExA(idbufa.as_ptr(), 0, val, 0, 0);
        eprintln!("Set_HW_Prof_Flags exa r={r}");

        // uninstall surface - validation only on bogus devnode
        let r = CM_Uninstall_DevNode(0xdeadbeef, 0);
        eprintln!("Uninstall_DevNode bogus r={r}");
        assert_ne!(r, 0, "honest no-such validation");
        let r = CM_Uninstall_DevNode_Ex(0xdeadbeef, 0, 0);
        eprintln!("Uninstall_DevNode_Ex bogus r={r}");

        // setup devnode surfaces
        let r = CM_Setup_DevNode(0xdeadbeef, 0);
        eprintln!("Setup_DevNode bogus r={r}");
        let r = CM_Setup_DevNode_Ex(0xdeadbeef, 0, 0);
        eprintln!("Setup_DevNode_Ex bogus r={r}");

        // run detection surfaces
        let r = CM_Run_Detection(0);
        eprintln!("Run_Detection r={r}");
        let r = CM_Run_Detection_Ex(0, 0);
        eprintln!("Run_Detection_Ex r={r}");

        // register notification - genuine local machinery: register for
        // device interface arrival then unregister
        let mut notifydata: CM_NOTIFY_FILTER = std::mem::zeroed();
        notifydata.cbSize = std::mem::size_of::<CM_NOTIFY_FILTER>() as u32;
        notifydata.FilterType = CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE;
        let mut hnotify: HCMNOTIFICATION = std::ptr::null_mut();
        unsafe extern "system" fn notify_cb(
            _hnotify: HCMNOTIFICATION,
            _context: *const core::ffi::c_void,
            _action: CM_NOTIFY_ACTION,
            _eventdata: *const CM_NOTIFY_EVENT_DATA,
            _eventdatasize: u32,
        ) -> u32 {
            0
        }
        let r = CM_Register_Notification(&notifydata, std::ptr::null_mut(), Some(notify_cb), &mut hnotify);
        eprintln!("Register_Notification r={r} handle={hnotify:p}");
        if r == 0 {
            assert!(!hnotify.is_null(), "genuine notification handle");
            let r = CM_Unregister_Notification(hnotify);
            eprintln!("Unregister_Notification r={r}");
            assert_eq!(r, 0, "notification lifecycle genuine");
        }
    }
}
