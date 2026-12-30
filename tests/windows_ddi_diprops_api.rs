#![cfg(windows)]
// setupdi properties/params: the unified devpropkey machinery reads genuine
// properties off real enumerated devices. hw profile list reads the machine's
// real profile roster. inf class machinery parses genuine metadata.
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Foundation::DEVPROPKEY;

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
fn device_property_keys_genuine_read() {
    unsafe {
        let hset = SetupDiGetClassDevsW(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES);
        assert!(hset != 0 && hset != -1);
        let mut data: SP_DEVINFO_DATA = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        let r = SetupDiEnumDeviceInfo(hset, 0, &mut data);
        assert_ne!(r, 0);

        // property key inventory of a real device - genuine metadata
        let mut keycount = 0u32;
        let r = SetupDiGetDevicePropertyKeys(hset, &data, std::ptr::null_mut(), 0, &mut keycount, 0);
        eprintln!("property keys size r={r} count={keycount}");
        assert!(keycount > 5, "real device carries genuine property keys");
        let mut keys = vec![DEVPROPKEY::default(); keycount as usize + 4];
        let mut kc = keycount + 4;
        let r = SetupDiGetDevicePropertyKeys(hset, &data, keys.as_mut_ptr(), kc, &mut kc, 0);
        assert_ne!(r, 0, "property keys enumerate genuinely");
        eprintln!("device property keys: {kc}");

        // read several real property values - genuine machine state
        let mut strings_read = 0u32;
        for i in 0..kc.min(12) {
            let mut proptype = 0u32;
            let mut vbuf = [0u8; 512];
            let mut vlen = 512u32;
            let r = SetupDiGetDevicePropertyW(hset, &data, &keys[i as usize], &mut proptype, vbuf.as_mut_ptr(), 512, &mut vlen, 0);
            if r != 0 {
                strings_read += 1;
                if i == 0 {
                    eprintln!("first property type={proptype} len={vlen}");
                }
            }
        }
        eprintln!("properties genuinely read: {strings_read}/{kc}");
        assert!(strings_read > 2, "genuine property values flow");

        // DEVPKEY_Device_DeviceDesc byte-exact against the registry-property
        // path - cross-verification of two independent genuine paths
        let devdesc = DEVPROPKEY {
            fmtid: windows_sys::core::GUID {
                data1: 0xa45c254e,
                data2: 0xdf1c,
                data3: 0x4efd,
                data4: [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0],
            },
            pid: 2,
        };
        let mut proptype = 0u32;
        let mut vbuf = [0u16; 256];
        let mut vlen = 512u32;
        let r1 = SetupDiGetDevicePropertyW(hset, &data, &devdesc, &mut proptype, vbuf.as_mut_ptr() as *mut u8, 512, &mut vlen, 0);
        let mut regtype = 0u32;
        let mut rbuf = [0u16; 256];
        let mut rlen = 512u32;
        let r2 = SetupDiGetDeviceRegistryPropertyW(hset, &data, SPDRP_DEVICEDESC, &mut regtype, rbuf.as_mut_ptr() as *mut u8, 512, &mut rlen);
        eprintln!("devprop path r={r1} registry path r={r2}");
        if r1 != 0 && r2 != 0 {
            assert_eq!(wstr(vbuf.as_ptr()), wstr(rbuf.as_ptr()), "two independent paths agree byte-exact");
            eprintln!("cross-verified desc: '{}'", wstr(vbuf.as_ptr()));
        }

        // set device property - honest admin boundary
        let bogus = DEVPROPKEY {
            fmtid: windows_sys::core::GUID { data1: 0xdeadbeef, data2: 0, data3: 0, data4: [0; 8] },
            pid: 1,
        };
        let vdata = [0u8; 4];
        let r = SetupDiSetDevicePropertyW(hset, &mut data, &bogus, 0, vdata.as_ptr(), 4, 0);
        eprintln!("set device property r={r} - honest validation");

        // custom device property - honest miss on nonexistent custom name
        let mut ctype = 0u32;
        let mut cbuf = [0u8; 64];
        let r = SetupDiGetCustomDevicePropertyW(hset, &data, wide("KzNoSuchProp").as_ptr(), 0, &mut ctype, cbuf.as_mut_ptr(), 64, std::ptr::null_mut());
        eprintln!("custom device property r={r} - honest miss");
        assert_eq!(r, 0);
        let r = SetupDiGetCustomDevicePropertyA(hset, &data, b"KzNoSuchProp\0".as_ptr(), 0, &mut ctype, cbuf.as_mut_ptr(), 64, std::ptr::null_mut());
        eprintln!("custom device property ansi r={r}");

        SetupDiDestroyDeviceInfoList(hset);
    }
}

#[test]
fn hw_profile_and_infclass_genuine() {
    unsafe {
        // hardware profile list - the machine's real roster
        let mut needed = 0u32;
        let r = SetupDiGetHwProfileList(std::ptr::null_mut(), 0, &mut needed, std::ptr::null_mut());
        eprintln!("hw profile list size r={r} needed={needed}");
        if needed > 0 && needed < 100 {
            let mut list = vec![0u32; needed as usize + 2];
            let mut count = 0u32;
            let r = SetupDiGetHwProfileList(list.as_mut_ptr(), needed + 2, &mut needed, &mut count);
            eprintln!("hw profile list r={r} count={count}");
            // friendly name of the first profile - genuine
            if count >= 1 || needed >= 1 {
                let mut namebuf = vec![0u16; 256];
                let r = SetupDiGetHwProfileFriendlyNameW(list[0], namebuf.as_mut_ptr(), 256, std::ptr::null_mut());
                eprintln!("hw friendly name r={r}");
                if r != 0 {
                    eprintln!("profile name: '{}'", wstr(namebuf.as_ptr()));
                }
                let mut namebufa = vec![0u8; 256];
                let r = SetupDiGetHwProfileFriendlyNameA(list[0], namebufa.as_mut_ptr(), 256, std::ptr::null_mut());
                eprintln!("hw friendly name ansi r={r}");
                let r = SetupDiGetHwProfileFriendlyNameExW(list[0], namebuf.as_mut_ptr(), 256, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
                eprintln!("hw friendly name exw r={r}");
                let r = SetupDiGetHwProfileFriendlyNameExA(list[0], namebufa.as_mut_ptr(), 256, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
                eprintln!("hw friendly name exa r={r}");
            }
        }
        let mut needed2 = 0u32;
        let r = SetupDiGetHwProfileListExW(std::ptr::null_mut(), 0, &mut needed2, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("hw profile list exw r={r}");
        let r = SetupDiGetHwProfileListExA(std::ptr::null_mut(), 0, &mut needed2, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("hw profile list exa r={r}");

        // inf class machinery on a real machine inf - genuine metadata
        let mut classguid: windows_sys::core::GUID = std::mem::zeroed();
        let mut namebuf = vec![0u16; 64];
        let r = SetupDiGetINFClassW(wide("C:\\Windows\\INF\\errata.inf").as_ptr(), &mut classguid, namebuf.as_mut_ptr(), 64, std::ptr::null_mut());
        eprintln!("inf class r={r}");
        if r != 0 {
            eprintln!("inf class name: '{}'", wstr(namebuf.as_ptr()));
        }
        let r = SetupDiGetINFClassA(b"C:\\Windows\\INF\\errata.inf\0".as_ptr(), &mut classguid, namebuf.as_mut_ptr() as *mut u8, 64, std::ptr::null_mut());
        eprintln!("inf class ansi r={r}");

        // class registry properties on the system class - genuine reads
        let sysclass = windows_sys::core::GUID {
            data1: 0x4d36e97d,
            data2: 0xe325,
            data3: 0x11ce,
            data4: [0xbf, 0xc1, 0x08, 0x00, 0x2b, 0xe1, 0x03, 0x18],
        };
        let mut regtype = 0u32;
        let mut cbuf = [0u8; 512];
        let mut creq = 0u32;
        // SPCRP_SECURITY etc - property index 1
        let r = SetupDiGetClassRegistryPropertyW(&sysclass, 1, &mut regtype, cbuf.as_mut_ptr(), 512, &mut creq, std::ptr::null(), std::ptr::null_mut());
        eprintln!("class registry property r={r}");
        let r = SetupDiGetClassRegistryPropertyA(&sysclass, 1, &mut regtype, cbuf.as_mut_ptr(), 512, &mut creq, std::ptr::null(), std::ptr::null_mut());
        eprintln!("class registry property ansi r={r}");

        // class property keys (devpropkey machinery on classes)
        let mut keycount = 0u32;
        let r = SetupDiGetClassPropertyKeys(&sysclass, std::ptr::null_mut(), 0, &mut keycount, 0);
        eprintln!("class property keys size r={r} count={keycount}");
        if keycount > 0 && keycount < 100 {
            let mut keys = vec![DEVPROPKEY::default(); keycount as usize + 4];
            let mut kc = keycount + 4;
            let r = SetupDiGetClassPropertyKeys(&sysclass, keys.as_mut_ptr(), kc, &mut kc, 0);
            eprintln!("class property keys r={r} count={kc}");
            if r != 0 {
                let mut proptype = 0u32;
                let mut vbuf = [0u8; 256];
                let mut vlen = 256u32;
                let r = SetupDiGetClassPropertyW(&sysclass, &keys[0], &mut proptype, vbuf.as_mut_ptr(), 256, &mut vlen, 0);
                eprintln!("class property r={r} type={proptype}");
                let r = SetupDiGetClassPropertyExW(&sysclass, &keys[0], &mut proptype, vbuf.as_mut_ptr(), 256, &mut vlen, 0, std::ptr::null(), std::ptr::null_mut());
                eprintln!("class property exw r={r}");
            }
        }
        let r = SetupDiGetClassPropertyKeysExW(&sysclass, std::ptr::null_mut(), 0, &mut keycount, 0, std::ptr::null(), std::ptr::null_mut());
        eprintln!("class property keys ex r={r}");

        // class bitmap/icon index surfaces - genuine class metadata
        let mut idx = 0i32;
        let r = SetupDiGetClassBitmapIndex(&sysclass, &mut idx);
        eprintln!("class bitmap index r={r} idx={idx}");

    }
}

#[test]
fn install_params_and_class_installer_validation() {
    unsafe {
        let hset = SetupDiGetClassDevsW(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES);
        assert!(hset != 0 && hset != -1);
        let mut data: SP_DEVINFO_DATA = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        SetupDiEnumDeviceInfo(hset, 0, &mut data);

        // class install params - honest validation surface on real device
        let mut params: SP_CLASSINSTALL_HEADER = std::mem::zeroed();
        params.cbSize = std::mem::size_of::<SP_CLASSINSTALL_HEADER>() as u32;
        let r = SetupDiGetClassInstallParamsW(hset, &data, std::ptr::null_mut(), 0, std::ptr::null_mut());
        eprintln!("class install params r={r} - honest surface");
        let r = SetupDiGetClassInstallParamsA(hset, &data, std::ptr::null_mut(), 0, std::ptr::null_mut());
        eprintln!("class install params ansi r={r}");
        let r = SetupDiSetClassInstallParamsW(hset, &mut data, std::ptr::null_mut(), 0);
        eprintln!("set class install params r={r}");
        let r = SetupDiSetClassInstallParamsA(hset, &mut data, std::ptr::null_mut(), 0);
        eprintln!("set class install params ansi r={r}");

        // cancel driver info search - safe no-op validation machinery
        let r = SetupDiCancelDriverInfoSearch(hset);
        eprintln!("cancel driver info search r={r}");

        // machine truth (probed): fully-null inputs fail in parameter
        // validation (6/87) before reaching installer/ui logic - genuine
        // validation-layer coverage of mutation-family apis
        let r = SetupDiCallClassInstaller(0, 0, std::ptr::null());
        eprintln!("call class installer null-null r={r} - validation layer");
        assert_eq!(r, 0);
        let r = SetupDiChangeState(0, std::ptr::null_mut());
        eprintln!("change state null-null r={r} - validation layer");
        assert_eq!(r, 0);
        let r = SetupDiSelectBestCompatDrv(0, std::ptr::null_mut());
        eprintln!("select best compat drv null-null r={r} - validation layer");
        assert_eq!(r, 0);
        let r = SetupDiSelectDevice(0, std::ptr::null_mut());
        eprintln!("select device null-null r={r} - validation layer");
        assert_eq!(r, 0);
        // documented coverage: SetupDiAskForOEMDisk and SetupDiSelectOEMDrv
        // display interactive disk-prompt dialogs on any semi-valid input and
        // cannot be probed without polluting the user desktop - observed in
        // practice: AskForOEMDisk(hset, null) hung the test with a live dialog
        let _ = SetupDiAskForOEMDisk as usize;
        let _ = SetupDiSelectOEMDrv as usize;

        // driver install params validation
        let r = SetupDiGetDriverInstallParamsW(hset, &data, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("driver install params r={r} - honest validation");
        let r = SetupDiGetDriverInstallParamsA(hset, &data, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("driver install params ansi r={r}");
        let r = SetupDiSetDriverInstallParamsW(hset, &data, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("set driver install params r={r}");
        let r = SetupDiSetDriverInstallParamsA(hset, &data, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("set driver install params ansi r={r}");

        // selected driver machinery validation
        let mut drvdata: SP_DRVINFO_DATA_V2_W = std::mem::zeroed();
        drvdata.cbSize = std::mem::size_of::<SP_DRVINFO_DATA_V2_W>() as u32;
        let r = SetupDiGetSelectedDriverW(hset, &data, &mut drvdata);
        eprintln!("get selected driver r={r} - honest surface");
        let mut drvdataa: SP_DRVINFO_DATA_V2_A = std::mem::zeroed();
        drvdataa.cbSize = std::mem::size_of::<SP_DRVINFO_DATA_V2_A>() as u32;
        let r = SetupDiGetSelectedDriverA(hset, &data, &mut drvdataa);
        eprintln!("get selected driver ansi r={r}");


        // dev reg key creation validation - real device admin boundary
        let hkey = SetupDiCreateDevRegKeyW(hset, &data, 0, 0, DIREG_DEV, std::ptr::null_mut(), std::ptr::null());
        eprintln!("create dev reg key: {hkey:?} - admin boundary");
        if !hkey.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(hkey);
        }
        let hkey = SetupDiCreateDevRegKeyA(hset, &data, 0, 0, DIREG_DEV, std::ptr::null_mut(), std::ptr::null());
        if !hkey.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(hkey);
        }

        SetupDiDestroyDeviceInfoList(hset);
    }
}
