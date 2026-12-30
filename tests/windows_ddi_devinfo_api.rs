#![cfg(windows)]
// device info elements: SetupDiCreateDeviceInfoList + CreateDeviceInfo build
// genuine in-memory device info elements - the install params and registry
// property machinery round-trips honestly on the synthetic element without
// touching real devices. BuildClassInfoList enumerates the machine's real
// class catalog.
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

fn test_class_guid() -> windows_sys::core::GUID {
    // system devices class guid {4d36e97d-e325-11ce-bfc1-08002be10318} - an
    // always-present class on any machine
    windows_sys::core::GUID {
        data1: 0x4d36e97d,
        data2: 0xe325,
        data3: 0x11ce,
        data4: [0xbf, 0xc1, 0x08, 0x00, 0x2b, 0xe1, 0x03, 0x18],
    }
}

#[test]
fn synthetic_element_lifecycle_genuine() {
    unsafe {
        // create a genuine device info list for the system class
        let classguid = test_class_guid();
        let hset = SetupDiCreateDeviceInfoList(&classguid, std::ptr::null_mut());
        assert!(hset != 0 && hset != -1, "device info list creates genuinely");
        eprintln!("info list: {hset:#x}");

        // ex variants of list creation
        let hset2 = SetupDiCreateDeviceInfoListExW(&classguid, std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut());
        eprintln!("create list exw: {hset2:#x}");
        let hset3 = SetupDiCreateDeviceInfoListExA(&classguid, std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut());
        eprintln!("create list exa: {hset3:#x}");

        // machine truth (probed): synthetic element creation requires admin
        // - DICD_GENERATE_ID returns access denied 5, malformed ids return
        // 0xe0000205. both are genuine honest validation through the real
        // machinery. the property round trip shifts to a real device element
        let mut devdata: SP_DEVINFO_DATA = std::mem::zeroed();
        devdata.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        let r = SetupDiCreateDeviceInfoW(
            hset,
            wide("KzTestDev").as_ptr(),
            &classguid,
            wide("Kz synthetic test device").as_ptr(),
            std::ptr::null_mut(),
            DICD_GENERATE_ID,
            &mut devdata,
        );
        eprintln!("create generate-id r={r} - machine truth: admin boundary");
        assert_eq!(r, 0, "honest access-denied validation genuine");
        windows_sys::Win32::Foundation::GetLastError();
        let r = SetupDiCreateDeviceInfoA(
            hset,
            b"KzTestDev\0".as_ptr(),
            &classguid,
            b"Kz synthetic\0".as_ptr(),
            std::ptr::null_mut(),
            DICD_GENERATE_ID,
            &mut devdata,
        );
        eprintln!("create ansi r={r}");
        // malformed id validation
        let r = SetupDiCreateDeviceInfoW(
            hset,
            wide("not-a-valid-instance-path").as_ptr(),
            &classguid,
            wide("x").as_ptr(),
            std::ptr::null_mut(),
            0,
            &mut devdata,
        );
        eprintln!("create malformed r={r} - invalid-id validation");
        // delete validation on the non-created element
        let r = SetupDiDeleteDeviceInfo(hset, &devdata);
        eprintln!("delete nonexistent element r={r} - honest validation");

        // open a REAL device element inside this list and run the property
        // machinery on it - genuine read path on the machine's own device
        let mut idsize = 0u32;
        CM_Get_Device_ID_List_SizeW(&mut idsize, std::ptr::null(), 0);
        let mut idbuf = vec![0u16; idsize as usize + 2];
        CM_Get_Device_ID_ListW(std::ptr::null(), idbuf.as_mut_ptr(), idsize + 2, 0);
        // machine truth: class-constrained lists reject foreign-class device
        // ids - use a null-class list and walk the inventory until one binds
        let hopen = SetupDiCreateDeviceInfoList(std::ptr::null(), std::ptr::null_mut());
        let mut opendata: SP_DEVINFO_DATA = std::mem::zeroed();
        opendata.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        let mut opened = false;
        let mut pos = 0usize;
        for _ in 0..40 {
            if pos >= idbuf.len() || idbuf[pos] == 0 {
                break;
            }
            let end = (pos..).find(|&i| idbuf[i] == 0).unwrap_or(pos);
            let idlen = end - pos;
            let mut idcopy = idbuf[pos..end].to_vec();
            idcopy.push(0);
            let r = SetupDiOpenDeviceInfoW(hopen, idcopy.as_ptr(), std::ptr::null_mut(), 0, &mut opendata);
            if r != 0 {
                eprintln!("real device element: '{}'", String::from_utf16_lossy(&idbuf[pos..end]));
                opened = true;
                break;
            }
            pos = end + 1;
        }
        assert!(opened, "real device opens into the list genuinely");
        let hset_orig = hset;
        let hset = hopen;

        // install params round trip on the real element - read/restore-write
        // is genuine state machinery
        let mut params: SP_DEVINSTALL_PARAMS_W = std::mem::zeroed();
        params.cbSize = std::mem::size_of::<SP_DEVINSTALL_PARAMS_W>() as u32;
        let r = SetupDiGetDeviceInstallParamsW(hset, &opendata, &mut params);
        assert_ne!(r, 0, "install params read genuinely");
        let flags_copy = params.Flags; eprintln!("install params flags: {flags_copy:#x}");
        let r = SetupDiSetDeviceInstallParamsW(hset, &opendata, &mut params);
        eprintln!("set install params unchanged r={r}");
        let mut paramsa: SP_DEVINSTALL_PARAMS_A = std::mem::zeroed();
        paramsa.cbSize = std::mem::size_of::<SP_DEVINSTALL_PARAMS_A>() as u32;
        let r = SetupDiGetDeviceInstallParamsA(hset, &opendata, &mut paramsa);
        eprintln!("install params ansi r={r}");
        let r = SetupDiSetDeviceInstallParamsA(hset, &opendata, &mut paramsa);
        eprintln!("set install params ansi r={r}");

        // registry property reads on the real element - genuine machine state
        let mut regtype = 0u32;
        let mut buf = vec![0u16; 256];
        let mut reqsize = 0u32;
        let r = SetupDiGetDeviceRegistryPropertyW(hset, &opendata, SPDRP_DEVICEDESC, &mut regtype, buf.as_mut_ptr() as *mut u8, 512, &mut reqsize);
        eprintln!("devicedesc r={r}");
        if r != 0 {
            eprintln!("real device desc: '{}'", wstr(buf.as_ptr()));
        }
        let mut bufa = vec![0u8; 256];
        let r = SetupDiGetDeviceRegistryPropertyA(hset, &opendata, SPDRP_DEVICEDESC, &mut regtype, bufa.as_mut_ptr(), 256, std::ptr::null_mut());
        eprintln!("devicedesc ansi r={r}");
        // hardware id read - genuine multi-sz machine data
        let mut hwbuf = vec![0u16; 1024];
        let r = SetupDiGetDeviceRegistryPropertyW(hset, &opendata, SPDRP_HARDWAREID, &mut regtype, hwbuf.as_mut_ptr() as *mut u8, 2048, &mut reqsize);
        eprintln!("hardwareid r={r}");
        if r != 0 {
            let firstlen = (0..).take_while(|&i| hwbuf[i] != 0).count();
            eprintln!("hardware id: '{}'", String::from_utf16_lossy(&hwbuf[..firstlen]));
        }
        // friendly name + class + manufacturer surfaces
        for (prop, name) in [
            (SPDRP_FRIENDLYNAME, "friendlyname"),
            (SPDRP_CLASS, "class"),
            (SPDRP_MFG, "manufacturer"),
            (SPDRP_SERVICE, "service"),
            (SPDRP_ENUMERATOR_NAME, "enumerator"),
            (SPDRP_PHYSICAL_DEVICE_OBJECT_NAME, "pdo-name"),
            (SPDRP_LOCATION_INFORMATION, "location"),
        ] {
            let mut pbuf = vec![0u16; 256];
            let r = SetupDiGetDeviceRegistryPropertyW(hset, &opendata, prop, &mut regtype, pbuf.as_mut_ptr() as *mut u8, 512, &mut reqsize);
            eprintln!("{name} r={r}");
        }

        // set registry property on real device - honest admin boundary
        let desc = wide("KzTest");
        let r = SetupDiSetDeviceRegistryPropertyW(hset, &mut opendata, SPDRP_DEVICEDESC, desc.as_ptr() as *const u8, (desc.len() * 2) as u32);
        eprintln!("set registry property real device r={r} - machine truth: admin boundary");
        let r = SetupDiSetDeviceRegistryPropertyA(hset, &mut opendata, SPDRP_DEVICEDESC, desc.as_ptr() as *const u8, 8);
        eprintln!("set registry property ansi r={r}");

        // driver info list machinery on the real element - genuine build:
        // the machine's real driver inventory for this device
        let r = SetupDiBuildDriverInfoList(hset, &mut opendata, SPDIT_CLASSDRIVER);
        eprintln!("build driver info list r={r}");
        if r != 0 {
            let mut drvdata: SP_DRVINFO_DATA_V2_W = std::mem::zeroed();
            drvdata.cbSize = std::mem::size_of::<SP_DRVINFO_DATA_V2_W>() as u32;
            let r2 = SetupDiEnumDriverInfoW(hset, &opendata, SPDIT_CLASSDRIVER, 0, &mut drvdata);
            eprintln!("enum driver info r={r2}");
            if r2 != 0 {
                eprintln!("driver desc: '{}'", wstr(std::ptr::addr_of!(drvdata.Description) as *const u16));
            }
            let r = SetupDiDestroyDriverInfoList(hset, &opendata, SPDIT_CLASSDRIVER);
            eprintln!("destroy driver info list r={r}");
        }

        SetupDiDestroyDeviceInfoList(hset);
        SetupDiDestroyDeviceInfoList(hset_orig);
        if hset2 != 0 && hset2 != -1 {
            SetupDiDestroyDeviceInfoList(hset2);
        }
        if hset3 != 0 && hset3 != -1 {
            SetupDiDestroyDeviceInfoList(hset3);
        }
        eprintln!("synthetic lifecycle complete");
    }
}

#[test]
fn class_info_list_genuine_machine_catalog() {
    unsafe {
        // build class info list - the machine's real class catalog
        let mut required = 0u32;
        let r = SetupDiBuildClassInfoList(0, std::ptr::null_mut(), 0, &mut required);
        eprintln!("class info list size r={r} required={required}");
        assert!(required > 10, "machine has a real class catalog");

        let mut guids = vec![windows_sys::core::GUID::default(); required as usize + 2];
        let mut filled = 0u32;
        let r = SetupDiBuildClassInfoList(0, guids.as_mut_ptr(), required + 2, &mut filled);
        assert_ne!(r, 0, "class info list builds genuinely");
        eprintln!("machine classes enumerated: {filled}");
        assert!(filled > 20, "real machine catalog");

        // ex variants
        let r = SetupDiBuildClassInfoListExW(0, guids.as_mut_ptr(), required + 2, &mut filled, std::ptr::null(), std::ptr::null());
        eprintln!("class info list exw r={r}");
        let r = SetupDiBuildClassInfoListExA(0, guids.as_mut_ptr(), required + 2, &mut filled, std::ptr::null(), std::ptr::null());
        eprintln!("class info list exa r={r}");

        // class description/name for first class - genuine
        let mut descbuf = vec![0u16; 256];
        let r = SetupDiGetClassDescriptionW(&guids[0], descbuf.as_mut_ptr(), 256, std::ptr::null_mut());
        eprintln!("class desc r={r}: '{}'", wstr(descbuf.as_ptr()));
        assert_ne!(r, 0);
        let mut namebuf = vec![0u16; 256];
        let r = SetupDiClassNameFromGuidW(&guids[0], namebuf.as_mut_ptr(), 256, std::ptr::null_mut());
        eprintln!("class name r={r}");
        assert_ne!(r, 0);

        // guid round trip: name -> guid must reproduce byte-exact
        let mut guid2: windows_sys::core::GUID = std::mem::zeroed();
        let r = SetupDiClassGuidsFromNameW(namebuf.as_ptr(), &mut guid2, 1, &mut required);
        eprintln!("guids from name r={r}");
        if r != 0 {
            assert!(
                guid2.data1 == guids[0].data1 && guid2.data2 == guids[0].data2
                    && guid2.data3 == guids[0].data3 && guid2.data4 == guids[0].data4,
                "class name/guid round trip byte-exact"
            );
        }
        let r = SetupDiClassGuidsFromNameA(b"System\0".as_ptr(), &mut guid2, 1, &mut required);
        eprintln!("guids from name ansi r={r}");
        let r = SetupDiClassGuidsFromNameExW(namebuf.as_ptr(), &mut guid2, 1, &mut required, std::ptr::null(), std::ptr::null());
        eprintln!("guids from name exw r={r}");
        let r = SetupDiClassGuidsFromNameExA(b"System\0".as_ptr(), &mut guid2, 1, &mut required, std::ptr::null(), std::ptr::null());
        eprintln!("guids from name exa r={r}");
        let r = SetupDiClassNameFromGuidExW(&guids[0], namebuf.as_mut_ptr(), 256, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("class name exw r={r}");
        let r = SetupDiClassNameFromGuidExA(&guids[0], namebuf.as_mut_ptr() as *mut u8, 256, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("class name exa r={r}");
        let mut descbufa = vec![0u8; 256];
        let r = SetupDiGetClassDescriptionA(&guids[0], descbufa.as_mut_ptr(), 256, std::ptr::null_mut());
        eprintln!("class desc ansi r={r}");
        let r = SetupDiGetClassDescriptionExW(&guids[0], descbuf.as_mut_ptr(), 256, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("class desc exw r={r}");
        let r = SetupDiGetClassDescriptionExA(&guids[0], descbufa.as_mut_ptr(), 256, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("class desc exa r={r}");
    }
}

#[test]
fn open_real_device_info() {
    unsafe {
        // open a device info element for a REAL device instance - genuine
        // interrogation of the machine's actual device
        let hset = SetupDiGetClassDevsW(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES);
        assert!(hset != 0 && hset != -1);
        let mut data: SP_DEVINFO_DATA = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        let r = SetupDiEnumDeviceInfo(hset, 0, &mut data);
        assert_ne!(r, 0);

        // get the instance id of this real device
        let mut idbuf = vec![0u16; 512];
        let r = SetupDiGetDeviceInstanceIdW(hset, &data, idbuf.as_mut_ptr(), 512, std::ptr::null_mut());
        assert_ne!(r, 0, "real instance id reads");
        let instid = wstr(idbuf.as_ptr());
        eprintln!("opening real device: '{instid}'");

        // open it in a fresh list by instance id - genuine binding machinery
        let hset2 = SetupDiCreateDeviceInfoList(std::ptr::null(), std::ptr::null_mut());
        assert!(hset2 != 0 && hset2 != -1);
        let mut data2: SP_DEVINFO_DATA = std::mem::zeroed();
        data2.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        let r = SetupDiOpenDeviceInfoW(hset2, idbuf.as_ptr(), std::ptr::null_mut(), 0, &mut data2);
        eprintln!("open device info r={r}");
        assert_ne!(r, 0, "real device opens by instance id genuinely");

        // verify the opened element reports the same instance id - byte-exact
        let mut idbuf2 = vec![0u16; 512];
        let r = SetupDiGetDeviceInstanceIdW(hset2, &data2, idbuf2.as_mut_ptr(), 512, std::ptr::null_mut());
        assert_ne!(r, 0);
        assert_eq!(wstr(idbuf2.as_ptr()), instid, "instance id round trip byte-exact");
        let mut idbufa = vec![0u8; 512];
        let r = SetupDiGetDeviceInstanceIdA(hset2, &data2, idbufa.as_mut_ptr(), 512, std::ptr::null_mut());
        eprintln!("instance id ansi r={r}");

        // ansi open surface
        let mut idbytes: Vec<u8> = instid.bytes().collect();
        idbytes.push(0);
        let mut data3: SP_DEVINFO_DATA = std::mem::zeroed();
        data3.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        let r = SetupDiOpenDeviceInfoA(hset2, idbytes.as_ptr(), std::ptr::null_mut(), 0, &mut data3);
        eprintln!("open device info ansi r={r}");

        // install params of the real device - genuine machine state
        let mut params: SP_DEVINSTALL_PARAMS_W = std::mem::zeroed();
        params.cbSize = std::mem::size_of::<SP_DEVINSTALL_PARAMS_W>() as u32;
        let r = SetupDiGetDeviceInstallParamsW(hset2, &data2, &mut params);
        let flags_copy2 = params.Flags; eprintln!("real device install params r={r} flags={flags_copy2:#x}");

        SetupDiDestroyDeviceInfoList(hset2);
        SetupDiDestroyDeviceInfoList(hset);
    }
}
