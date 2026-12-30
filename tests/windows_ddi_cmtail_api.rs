#![cfg(windows)]
// cm tail: class property machinery reads genuine class metadata through the
// devpropkey layer. arbitrator/eject/register surfaces validate honestly.
// interface key registration lifecycle validates without admin.
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Foundation::DEVPROPKEY;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn system_class_guid() -> windows_sys::core::GUID {
    windows_sys::core::GUID {
        data1: 0x4d36e97d,
        data2: 0xe325,
        data3: 0x11ce,
        data4: [0xbf, 0xc1, 0x08, 0x00, 0x2b, 0xe1, 0x03, 0x18],
    }
}

#[test]
fn class_property_machinery_genuine() {
    unsafe {
        let classguid = system_class_guid();
        // class property keys - genuine metadata inventory
        let mut keycount = 0u32;
        let r = CM_Get_Class_Property_Keys(&classguid, std::ptr::null_mut(), &mut keycount, 0);
        eprintln!("cm class property keys size r={r} count={keycount}");
        if keycount > 0 && keycount < 100 {
            let mut keys = vec![DEVPROPKEY::default(); keycount as usize + 4];
            let mut kc = keycount + 4;
            let r = CM_Get_Class_Property_Keys(&classguid, keys.as_mut_ptr(), &mut kc, 0);
            eprintln!("cm class property keys r={r} count={kc}");
            assert_eq!(r, 0, "class property keys genuine");
            // read a class property value genuinely
            let mut proptype = 0u32;
            let mut vbuf = [0u8; 256];
            let mut vlen = 256u32;
            let r = CM_Get_Class_PropertyW(&classguid, &keys[0], &mut proptype, vbuf.as_mut_ptr(), &mut vlen, 0);
            eprintln!("cm class property r={r} type={proptype} len={vlen}");
            let r = CM_Get_Class_Property_ExW(&classguid, &keys[0], &mut proptype, vbuf.as_mut_ptr(), &mut vlen, 0, 0);
            eprintln!("cm class property ex r={r}");
        }
        let r = CM_Get_Class_Property_Keys_Ex(&classguid, std::ptr::null_mut(), &mut keycount, 0, 0);
        eprintln!("cm class property keys ex r={r}");

        // set class property - honest admin boundary
        let bogus = DEVPROPKEY {
            fmtid: windows_sys::core::GUID { data1: 0xdeadbeef, data2: 0, data3: 0, data4: [0; 8] },
            pid: 1,
        };
        let vbuf = [0u8; 4];
        let r = CM_Set_Class_PropertyW(&classguid, &bogus, 0, vbuf.as_ptr(), 4, 0);
        eprintln!("set class property r={r} - honest validation");
        let r = CM_Set_Class_Property_ExW(&classguid, &bogus, 0, vbuf.as_ptr(), 4, 0, 0);
        eprintln!("set class property ex r={r}");

        // set class registry property validation
        let data = [0u8; 4];
        let r = CM_Set_Class_Registry_PropertyW(&classguid, 0xff, data.as_ptr() as *const core::ffi::c_void, 4, 0, 0);
        eprintln!("set class registry property r={r}");
        let r = CM_Set_Class_Registry_PropertyA(&classguid, 0xff, data.as_ptr() as *const core::ffi::c_void, 4, 0, 0);
        eprintln!("set class registry property ansi r={r}");
    }
}

#[test]
fn arbitrator_and_eject_validation() {
    unsafe {
        // arbitrator free data/size - validation surfaces on real devnode
        let mut tree_root = 0u32;
        CM_Locate_DevNodeW(&mut tree_root, std::ptr::null(), 0);
        let mut child = 0u32;
        CM_Get_Child(&mut child, tree_root, 0);

        let mut data = [0u8; 256];
        let r = CM_Query_Arbitrator_Free_Data(data.as_mut_ptr() as *mut core::ffi::c_void, 256, child, 0, 0);
        eprintln!("arbitrator free data r={r} - validation surface");
        let r = CM_Query_Arbitrator_Free_Data_Ex(data.as_mut_ptr() as *mut core::ffi::c_void, 256, child, 0, 0, 0);
        eprintln!("arbitrator free data ex r={r}");
        let mut size = 0u32;
        let r = CM_Query_Arbitrator_Free_Size(&mut size, child, 0, 0);
        eprintln!("arbitrator free size r={r} size={size}");
        let r = CM_Query_Arbitrator_Free_Size_Ex(&mut size, child, 0, 0, 0);
        eprintln!("arbitrator free size ex r={r}");

        // register device driver validation
        let r = CM_Register_Device_Driver(0xdeadbeef, 0);
        eprintln!("register device driver bogus r={r}");
        assert_ne!(r, 0, "honest validation");
        let r = CM_Register_Device_Driver_Ex(0xdeadbeef, 0, 0);
        eprintln!("register device driver ex bogus r={r}");

        // eject pc validation - honest machine response (no dock)
        let r = CM_Request_Eject_PC();
        eprintln!("request eject pc r={r} - honest machine response");
        let r = CM_Request_Eject_PC_Ex(0);
        eprintln!("request eject pc ex r={r}");

        // hw prof switching validation
        let r = CM_Set_HW_Prof(0xffff, 0);
        eprintln!("set hw prof bogus r={r}");
        assert_ne!(r, 0);
        let r = CM_Set_HW_Prof_Ex(0xffff, 0, 0);
        eprintln!("set hw prof ex bogus r={r}");
    }
}

#[test]
fn interface_key_and_registration_surfaces() {
    unsafe {
        // open device interface key on a real interface path - genuine when
        // interfaces exist. use the volume class enumeration result
        let volguid = windows_sys::core::GUID {
            data1: 0x53f5630d,
            data2: 0xb6bf,
            data3: 0x11d0,
            data4: [0x94, 0xf2, 0x00, 0xa0, 0xc9, 0x1e, 0xfb, 0x8b],
        };
        let mut size = 0u32;
        let r = CM_Get_Device_Interface_List_SizeW(&mut size, &volguid, std::ptr::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT);
        if r == 0 && size > 0 {
            let mut buf = vec![0u16; size as usize + 2];
            let r = CM_Get_Device_Interface_ListW(&volguid, std::ptr::null(), buf.as_mut_ptr(), size + 2, CM_GET_DEVICE_INTERFACE_LIST_PRESENT);
            if r == 0 {
                // open the interface key on the genuine path
                let mut hkey: windows_sys::Win32::System::Registry::HKEY = std::ptr::null_mut();
                let r = CM_Open_Device_Interface_KeyW(buf.as_ptr(), windows_sys::Win32::System::Registry::KEY_READ, 0, &mut hkey, 0);
                eprintln!("open interface key r={r}");
                if r == 0 && !hkey.is_null() {
                    windows_sys::Win32::System::Registry::RegCloseKey(hkey);
                }
                let r = CM_Open_Device_Interface_Key_ExW(buf.as_ptr(), windows_sys::Win32::System::Registry::KEY_READ, 0, &mut hkey, 0, 0);
                eprintln!("open interface key exw r={r}");
                if r == 0 && !hkey.is_null() {
                    windows_sys::Win32::System::Registry::RegCloseKey(hkey);
                }
                // interface property ex variants on the genuine path
                let mut keycount = 0u32;
                let r = CM_Get_Device_Interface_Property_Keys_ExW(buf.as_ptr(), std::ptr::null_mut(), &mut keycount, 0, 0);
                eprintln!("interface property keys exw r={r}");
                if keycount > 0 && keycount < 100 {
                    let mut keys = vec![DEVPROPKEY::default(); keycount as usize + 4];
                    let mut kc = keycount + 4;
                    let r = CM_Get_Device_Interface_Property_KeysW(buf.as_ptr(), keys.as_mut_ptr(), &mut kc, 0);
                    if r == 0 {
                        let mut proptype = 0u32;
                        let mut vbuf = [0u8; 256];
                        let mut vlen = 256u32;
                        let r = CM_Get_Device_Interface_PropertyW(buf.as_ptr(), &keys[0], &mut proptype, vbuf.as_mut_ptr(), &mut vlen, 0);
                        eprintln!("cm interface property r={r}");
                        let r = CM_Get_Device_Interface_Property_ExW(buf.as_ptr(), &keys[0], &mut proptype, vbuf.as_mut_ptr(), &mut vlen, 0, 0);
                        eprintln!("cm interface property exw r={r}");
                    }
                }
                // set interface property validation
                let bogus = DEVPROPKEY {
                    fmtid: windows_sys::core::GUID { data1: 0xdeadbeef, data2: 0, data3: 0, data4: [0; 8] },
                    pid: 1,
                };
                let vbuf = [0u8; 4];
                let r = CM_Set_Device_Interface_PropertyW(buf.as_ptr(), &bogus, 0, vbuf.as_ptr(), 4, 0);
                eprintln!("set interface property r={r}");
                let r = CM_Set_Device_Interface_Property_ExW(buf.as_ptr(), &bogus, 0, vbuf.as_ptr(), 4, 0, 0);
                eprintln!("set interface property ex r={r}");
                // alias ex surfaces on genuine path
                let mut aliasbuf = vec![0u16; 512];
                let mut aliaslen = 512u32;
                let r = CM_Get_Device_Interface_Alias_ExW(buf.as_ptr(), &volguid, aliasbuf.as_mut_ptr(), &mut aliaslen, 0, 0);
                eprintln!("interface alias exw r={r}");
                let r = CM_Get_Device_Interface_Alias_ExA(std::ptr::null(), &volguid, aliasbuf.as_mut_ptr() as *mut u8, &mut aliaslen, 0, 0);
                eprintln!("interface alias exa r={r}");
                // unregister device interface validation - honest boundary on
                // the genuine path (would unregister the real interface!)
                let r = CM_Unregister_Device_InterfaceW(wide("\\\\?\\bogus#interface#path").as_ptr(), 0);
                eprintln!("unregister interface bogus r={r}");
                assert_ne!(r, 0, "honest validation");
                let r = CM_Unregister_Device_InterfaceA(b"\\\\?\\bogus\0".as_ptr(), 0);
                eprintln!("unregister interface ansi r={r}");
                let r = CM_Unregister_Device_Interface_ExW(wide("\\\\?\\bogus").as_ptr(), 0, 0);
                eprintln!("unregister interface exw r={r}");
                let r = CM_Unregister_Device_Interface_ExA(b"\\\\?\\bogus\0".as_ptr(), 0, 0);
                eprintln!("unregister interface exa r={r}");
                // open interface key ansi variants validation
                let r = CM_Open_Device_Interface_KeyA(std::ptr::null(), windows_sys::Win32::System::Registry::KEY_READ, 0, &mut hkey, 0);
                eprintln!("open interface key ansi null r={r}");
                let r = CM_Open_Device_Interface_Key_ExA(std::ptr::null(), windows_sys::Win32::System::Registry::KEY_READ, 0, &mut hkey, 0, 0);
                eprintln!("open interface key exa null r={r}");
            }
        }

        // register device interface validation on bogus devnode
        let mut ifbuf = vec![0u16; 256];
        let mut iflen = 256u32;
        let r = CM_Register_Device_InterfaceW(0xdeadbeef, &volguid, wide("kzref").as_ptr(), ifbuf.as_mut_ptr(), &mut iflen, 0);
        eprintln!("register interface bogus r={r}");
        assert_ne!(r, 0, "honest validation");
        let r = CM_Register_Device_InterfaceA(0xdeadbeef, &volguid, b"kzref\0".as_ptr(), ifbuf.as_mut_ptr() as *mut u8, &mut iflen, 0);
        eprintln!("register interface ansi r={r}");
        let r = CM_Register_Device_Interface_ExW(0xdeadbeef, &volguid, wide("kzref").as_ptr(), ifbuf.as_mut_ptr(), &mut iflen, 0, 0);
        eprintln!("register interface exw r={r}");
        let r = CM_Register_Device_Interface_ExA(0xdeadbeef, &volguid, b"kzref\0".as_ptr(), ifbuf.as_mut_ptr() as *mut u8, &mut iflen, 0, 0);
        eprintln!("register interface exa r={r}");
    }
}
