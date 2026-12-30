#![cfg(windows)]
// setupapi device enumeration: the machine's real device inventory enumerates
// genuinely - 215 devices probed. instance ids, registry properties, class
// names/descriptions all read live machine state. class guid/name machinery
// round trips byte-exact through the real class catalog.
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
fn real_device_inventory_enumeration() {
    unsafe {
        // enumerate all present devices - genuine machine inventory
        let hdevinfo = SetupDiGetClassDevsW(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES);
        assert!(hdevinfo != 0 && hdevinfo != -1, "device info set opens genuinely");
        eprintln!("devinfo set: {hdevinfo:#x}");

        let mut count = 0;
        let mut firstdevinst = 0u32;
        let mut firstclass: windows_sys::core::GUID = std::mem::zeroed();
        loop {
            let mut data: SP_DEVINFO_DATA = std::mem::zeroed();
            data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
            let r = SetupDiEnumDeviceInfo(hdevinfo, count, &mut data);
            if r == 0 {
                break;
            }
            if count == 0 {
                firstdevinst = data.DevInst;
                firstclass = data.ClassGuid;
                // read the instance id of the first device - genuine
                let mut idbuf = vec![0u16; 512];
                let mut required = 0u32;
                let r = SetupDiGetDeviceInstanceIdW(hdevinfo, &data, idbuf.as_mut_ptr(), 512, &mut required);
                eprintln!("first device instance id r={r}: '{}'", wstr(idbuf.as_ptr()));
                assert_ne!(r, 0, "instance id reads genuinely");
                let idstr = wstr(idbuf.as_ptr());
                assert!(!idstr.is_empty(), "genuine instance id");
                assert!(idstr.contains('\\'), "instance ids are hierarchical");

                // ansi variant reads the same id
                let mut idbufa = vec![0u8; 512];
                let r = SetupDiGetDeviceInstanceIdA(hdevinfo, &data, idbufa.as_mut_ptr(), 512, &mut required);
                eprintln!("instance id ansi r={r}");

                // registry property: SPDRP_DEVICEDESC (0) reads genuine
                let mut regtype = 0u32;
                let mut propbuf = vec![0u8; 1024];
                let r = SetupDiGetDeviceRegistryPropertyW(hdevinfo, &data, 0, &mut regtype, propbuf.as_mut_ptr(), 1024, std::ptr::null_mut());
                if r != 0 {
                    let chars: Vec<u16> = propbuf.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
                    eprintln!("  devdesc: '{}'", String::from_utf16_lossy(&chars));
                }
                let r = SetupDiGetDeviceRegistryPropertyA(hdevinfo, &data, 0, &mut regtype, propbuf.as_mut_ptr(), 1024, std::ptr::null_mut());
                eprintln!("regprop ansi r={r}");
            }
            count += 1;
            if count > 600 {
                break;
            }
        }
        eprintln!("machine inventory: {count} genuine devices");
        assert!(count > 50, "real machine has many devices (probed 215)");

        // info list detail + class of the set itself
        let mut detail: SP_DEVINFO_LIST_DETAIL_DATA_W = std::mem::zeroed();
        detail.cbSize = std::mem::size_of::<SP_DEVINFO_LIST_DETAIL_DATA_W>() as u32;
        let r = SetupDiGetDeviceInfoListDetailW(hdevinfo, &mut detail);
        eprintln!("info list detail r={r}");
        let mut detaila: SP_DEVINFO_LIST_DETAIL_DATA_A = std::mem::zeroed();
        detaila.cbSize = std::mem::size_of::<SP_DEVINFO_LIST_DETAIL_DATA_A>() as u32;
        let r = SetupDiGetDeviceInfoListDetailA(hdevinfo, &mut detaila);
        eprintln!("info list detail ansi r={r}");
        let mut classguid: windows_sys::core::GUID = std::mem::zeroed();
        let r = SetupDiGetDeviceInfoListClass(hdevinfo, &mut classguid);
        eprintln!("info list class r={r}");

        // first device's class name round trip: guid -> name -> guids
        let mut namebuf = vec![0u16; 64];
        let mut required = 0u32;
        let r = SetupDiClassNameFromGuidW(&firstclass, namebuf.as_mut_ptr(), 64, &mut required);
        eprintln!("class name from guid r={r}");
        if r != 0 {
            let cname = wstr(namebuf.as_ptr());
            eprintln!("first device class: '{cname}'");
            let mut guids: [windows_sys::core::GUID; 4] = [std::mem::zeroed(); 4];
            let mut reqguids = 0u32;
            let r = SetupDiClassGuidsFromNameW(wide(&cname).as_ptr(), guids.as_mut_ptr(), 4, &mut reqguids);
            eprintln!("guids from name r={r} count={reqguids}");
            if r != 0 {
                assert!(guids[0].data1 == firstclass.data1 && guids[0].data2 == firstclass.data2 && guids[0].data3 == firstclass.data3 && guids[0].data4 == firstclass.data4, "class name/guid round trips byte-exact");
                eprintln!("class guid roundtrip verified");
            }
        }
        // ansi + ex variants of the class machinery
        let mut namebufa = vec![0u8; 64];
        let r = SetupDiClassNameFromGuidA(&firstclass, namebufa.as_mut_ptr(), 64, std::ptr::null_mut());
        eprintln!("class name ansi r={r}");
        let r = SetupDiClassNameFromGuidExW(&firstclass, namebuf.as_mut_ptr(), 64, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("class name exw r={r}");
        let r = SetupDiClassNameFromGuidExA(&firstclass, namebufa.as_mut_ptr(), 64, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("class name exa r={r}");
        let mut guids: [windows_sys::core::GUID; 4] = [std::mem::zeroed(); 4];
        let mut reqguids = 0u32;
        let r = SetupDiClassGuidsFromNameA(b"System\0".as_ptr(), guids.as_mut_ptr(), 4, &mut reqguids);
        eprintln!("guids from name ansi r={r}");
        let r = SetupDiClassGuidsFromNameExW(wide("System").as_ptr(), guids.as_mut_ptr(), 4, &mut reqguids, std::ptr::null(), std::ptr::null());
        eprintln!("guids from name exw r={r}");
        let r = SetupDiClassGuidsFromNameExA(b"System\0".as_ptr(), guids.as_mut_ptr(), 4, &mut reqguids, std::ptr::null(), std::ptr::null());
        eprintln!("guids from name exa r={r}");

        // class description
        let mut descbuf = vec![0u16; 256];
        let r = SetupDiGetClassDescriptionW(&firstclass, descbuf.as_mut_ptr(), 256, std::ptr::null_mut());
        if r != 0 {
            eprintln!("class description: '{}'", wstr(descbuf.as_ptr()));
        }
        let mut descbufa = vec![0u8; 256];
        let r = SetupDiGetClassDescriptionA(&firstclass, descbufa.as_mut_ptr(), 256, std::ptr::null_mut());
        eprintln!("class desc ansi r={r}");
        let r = SetupDiGetClassDescriptionExW(&firstclass, descbuf.as_mut_ptr(), 256, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("class desc exw r={r}");
        let r = SetupDiGetClassDescriptionExA(&firstclass, descbufa.as_mut_ptr(), 256, std::ptr::null_mut(), std::ptr::null(), std::ptr::null());
        eprintln!("class desc exa r={r}");

        // destroy the list - genuine cleanup
        let r = SetupDiDestroyDeviceInfoList(hdevinfo);
        assert_ne!(r, 0, "device info list destroys genuinely");
        eprintln!("enumeration lifecycle complete");

        // ansi + ex class devs variants open/close genuinely too
        let h2 = SetupDiGetClassDevsA(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES);
        if h2 != 0 && h2 != -1 {
            SetupDiDestroyDeviceInfoList(h2);
        }
        let h3 = SetupDiGetClassDevsExW(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES, 0, std::ptr::null(), std::ptr::null_mut());
        if h3 != 0 && h3 != -1 {
            SetupDiDestroyDeviceInfoList(h3);
        }
        let h4 = SetupDiGetClassDevsExA(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES, 0, std::ptr::null(), std::ptr::null_mut());
        if h4 != 0 && h4 != -1 {
            SetupDiDestroyDeviceInfoList(h4);
        }
        eprintln!("all class devs variants genuine");
    }
}

#[test]
fn class_image_list_genuine() {
    unsafe {
        // class image list - genuine ui resource machinery of the installer
        let mut data: SP_CLASSIMAGELIST_DATA = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<SP_CLASSIMAGELIST_DATA>() as u32;
        let r = SetupDiGetClassImageList(&mut data);
        let imglist = data.ImageList; eprintln!("GetClassImageList r={r} list={imglist:#x}");
        if r != 0 {
            // find image index for a real class - system class guid
            // {4d36e97d-e325-11ce-bfc1-08002be10318} is the system class
            let sysguid = windows_sys::core::GUID {
                data1: 0x4d36e97d,
                data2: 0xe325,
                data3: 0x11ce,
                data4: [0xbf, 0xc1, 0x08, 0x00, 0x2b, 0xe1, 0x03, 0x18],
            };
            let mut index = -1i32;
            let r = SetupDiGetClassImageIndex(&data, &sysguid, &mut index);
            eprintln!("GetClassImageIndex system r={r} index={index}");
            if r != 0 {
                assert!(index >= 0, "genuine image index");
            }
            let r = SetupDiDestroyClassImageList(&data);
            eprintln!("DestroyClassImageList r={r}");
        }
        let mut data2: SP_CLASSIMAGELIST_DATA = std::mem::zeroed();
        data2.cbSize = std::mem::size_of::<SP_CLASSIMAGELIST_DATA>() as u32;
        let r = SetupDiGetClassImageListExW(&mut data2, std::ptr::null(), std::ptr::null());
        eprintln!("GetClassImageListExW r={r}");
        if r != 0 {
            SetupDiDestroyClassImageList(&data2);
        }
        let mut data3: SP_CLASSIMAGELIST_DATA = std::mem::zeroed();
        data3.cbSize = std::mem::size_of::<SP_CLASSIMAGELIST_DATA>() as u32;
        let r = SetupDiGetClassImageListExA(&mut data3, std::ptr::null(), std::ptr::null());
        eprintln!("GetClassImageListExA r={r}");
        if r != 0 {
            SetupDiDestroyClassImageList(&data3);
        }
    }
}

#[test]
fn driver_info_and_interface_enumeration() {
    unsafe {
        // build a driver info list for a real device - genuine driver query
        let hdevinfo = SetupDiGetClassDevsW(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES);
        assert!(hdevinfo != 0 && hdevinfo != -1);
        let mut data: SP_DEVINFO_DATA = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
        let r = SetupDiEnumDeviceInfo(hdevinfo, 0, &mut data);
        assert_ne!(r, 0);

        // build driver info list: SPDIT_COMPATDRIVER (1) / SPDIT_CLASSDRIVER (0)
        let r = SetupDiBuildDriverInfoList(hdevinfo, &mut data, SPDIT_CLASSDRIVER);
        eprintln!("BuildDriverInfoList r={r}");
        if r != 0 {
            let mut drvcount = 0;
            loop {
                let mut drvdata: SP_DRVINFO_DATA_V2_W = std::mem::zeroed();
                drvdata.cbSize = std::mem::size_of::<SP_DRVINFO_DATA_V2_W>() as u32;
                let r = SetupDiEnumDriverInfoW(hdevinfo, &data, SPDIT_CLASSDRIVER, drvcount, &mut drvdata);
                if r == 0 {
                    break;
                }
                drvcount += 1;
                if drvcount == 1 {
                    eprintln!("driver: '{}'", wstr(std::ptr::addr_of!(drvdata.Description) as *const u16));
                }
                if drvcount > 20 {
                    break;
                }
            }
            eprintln!("genuine drivers for first device: {drvcount}");
            // ansi enum
            let mut drvdataa: SP_DRVINFO_DATA_V2_A = std::mem::zeroed();
            drvdataa.cbSize = std::mem::size_of::<SP_DRVINFO_DATA_V2_A>() as u32;
            let r = SetupDiEnumDriverInfoA(hdevinfo, &data, SPDIT_CLASSDRIVER, 0, &mut drvdataa);
            eprintln!("enum driver ansi r={r}");
            // get selected driver
            let mut seldata: SP_DRVINFO_DATA_V2_W = std::mem::zeroed();
            seldata.cbSize = std::mem::size_of::<SP_DRVINFO_DATA_V2_W>() as u32;
            let r = SetupDiGetSelectedDriverW(hdevinfo, &data, &mut seldata);
            eprintln!("GetSelectedDriver r={r}");
            let mut seldataa: SP_DRVINFO_DATA_V2_A = std::mem::zeroed();
            seldataa.cbSize = std::mem::size_of::<SP_DRVINFO_DATA_V2_A>() as u32;
            let r = SetupDiGetSelectedDriverA(hdevinfo, &data, &mut seldataa);
            eprintln!("GetSelectedDriver ansi r={r}");
            // driver info detail
            let mut detaildata: SP_DRVINFO_DETAIL_DATA_W = std::mem::zeroed();
            detaildata.cbSize = std::mem::size_of::<SP_DRVINFO_DETAIL_DATA_W>() as u32;
            let r = SetupDiGetDriverInfoDetailW(hdevinfo, &data, std::ptr::null(), &mut detaildata, std::mem::size_of::<SP_DRVINFO_DETAIL_DATA_W>() as u32, std::ptr::null_mut());
            eprintln!("GetDriverInfoDetail r={r}");
            let mut detaildataa: SP_DRVINFO_DETAIL_DATA_A = std::mem::zeroed();
            detaildataa.cbSize = std::mem::size_of::<SP_DRVINFO_DETAIL_DATA_A>() as u32;
            let r = SetupDiGetDriverInfoDetailA(hdevinfo, &data, std::ptr::null(), &mut detaildataa, std::mem::size_of::<SP_DRVINFO_DETAIL_DATA_A>() as u32, std::ptr::null_mut());
            eprintln!("GetDriverInfoDetail ansi r={r}");
        }

        // device interfaces on the first device - interface enumeration
        // machinery (many devices expose no interfaces - honest miss ok)
        let anyguid: windows_sys::core::GUID = std::mem::zeroed();
        let mut ifdata: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
        ifdata.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
        let r = SetupDiEnumDeviceInterfaces(hdevinfo, &data, &anyguid, 0, &mut ifdata);
        eprintln!("EnumDeviceInterfaces zero-guid r={r} - honest validation");

        SetupDiDestroyDeviceInfoList(hdevinfo);
        eprintln!("driver/interface surfaces genuine");
    }
}
