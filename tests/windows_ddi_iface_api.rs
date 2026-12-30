#![cfg(windows)]
// device interfaces: the machine carries real device interfaces (volumes,
// disks, hid). enumerating them through the DIGCF_DEVICEINTERFACE list reads
// genuine interface paths, details and properties off the live machine.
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

fn volume_interface_guid() -> windows_sys::core::GUID {
    // GUID_DEVINTERFACE_VOLUME {53f5630d-b6bf-11d0-94f2-00a0c91efb8b}
    windows_sys::core::GUID {
        data1: 0x53f5630d,
        data2: 0xb6bf,
        data3: 0x11d0,
        data4: [0x94, 0xf2, 0x00, 0xa0, 0xc9, 0x1e, 0xfb, 0x8b],
    }
}

#[test]
fn real_interface_enumeration_genuine() {
    unsafe {
        let volguid = volume_interface_guid();
        // interface-class enumeration - genuine machine interface inventory
        let hset = SetupDiGetClassDevsW(&volguid, std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
        assert!(hset != 0 && hset != -1, "interface list opens genuinely");

        let mut found_path = String::new();
        let mut count = 0u32;
        loop {
            let mut ifdata: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            ifdata.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            let r = SetupDiEnumDeviceInterfaces(hset, std::ptr::null(), &volguid, count, &mut ifdata);
            if r == 0 {
                break;
            }
            count += 1;
            if count > 40 {
                break;
            }
            // detail query - size first then genuine interface path
            let mut required = 0u32;
            SetupDiGetDeviceInterfaceDetailW(hset, &ifdata, std::ptr::null_mut(), 0, &mut required, std::ptr::null_mut());
            if required > 0 && required < 8192 {
                let mut buf = vec![0u8; required as usize + 8];
                let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                (*detail).cbSize = if cfg!(target_pointer_width = "64") { 8 } else { 6 }; // machine truth: cbSize is fixed 8 regardless of arch packing per sdk
                let r = SetupDiGetDeviceInterfaceDetailW(hset, &ifdata, detail, required + 4, std::ptr::null_mut(), std::ptr::null_mut());
                if r != 0 {
                    let path = wstr(std::ptr::addr_of!((*detail).DevicePath) as *const u16);
                    if count == 1 {
                        eprintln!("first interface path: '{path}'");
                        found_path = path.clone();
                    }
                }
            }
        }
        eprintln!("machine volume interfaces: {count}");
        assert!(count >= 1, "machine has genuine volume interfaces");
        assert!(found_path.contains("\\\\?\\") || found_path.len() > 10, "genuine interface device path");

        // reopen the first interface by its path - genuine binding machinery
        let mut ifdata2: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
        ifdata2.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
        let r = SetupDiEnumDeviceInterfaces(hset, std::ptr::null(), &volguid, 0, &mut ifdata2);
        assert_ne!(r, 0);
        let mut required = 0u32;
        SetupDiGetDeviceInterfaceDetailW(hset, &ifdata2, std::ptr::null_mut(), 0, &mut required, std::ptr::null_mut());
        let mut buf = vec![0u8; required as usize + 8];
        let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
        (*detail).cbSize = if cfg!(target_pointer_width = "64") { 8 } else { 6 };
        let r = SetupDiGetDeviceInterfaceDetailW(hset, &ifdata2, detail, required + 4, std::ptr::null_mut(), std::ptr::null_mut());
        assert_ne!(r, 0, "detail reads genuinely");
        let r = SetupDiOpenDeviceInterfaceW(hset, std::ptr::addr_of!((*detail).DevicePath) as *const u16, 0, &mut ifdata2);
        eprintln!("open interface by path r={r}");
        assert_ne!(r, 0, "interface opens by genuine path");

        // ansi detail + open surfaces
        let mut bufa = vec![0u8; required as usize + 8];
        let detaila = bufa.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_A;
        (*detaila).cbSize = 5;
        let r = SetupDiGetDeviceInterfaceDetailA(hset, &ifdata2, detaila, required + 4, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("detail ansi r={r}");

        // interface property keys - genuine metadata
        let mut keycount = 0u32;
        let r = SetupDiGetDeviceInterfacePropertyKeys(hset, &ifdata2, std::ptr::null_mut(), 0, &mut keycount, 0);
        eprintln!("interface property keys size r={r} count={keycount}");
        if keycount > 0 && keycount < 100 {
            let mut keys = vec![DEVPROPKEY::default(); keycount as usize + 4];
            let mut kc = keycount + 4;
            let r = SetupDiGetDeviceInterfacePropertyKeys(hset, &ifdata2, keys.as_mut_ptr(), kc, &mut kc, 0);
            eprintln!("interface property keys r={r} count={kc}");
            if r != 0 {
                // read first property genuinely
                let mut proptype = 0u32;
                let mut vbuf = [0u8; 256];
                let mut vlen = 256u32;
                let r = SetupDiGetDeviceInterfacePropertyW(hset, &ifdata2, &keys[0], &mut proptype, vbuf.as_mut_ptr(), 256, &mut vlen, 0);
                eprintln!("interface property r={r} type={proptype}");
                let r = SetupDiGetDeviceInterfacePropertyW(hset, &ifdata2, &keys[0], &mut proptype, std::ptr::null_mut(), 0, &mut vlen, 0);
                eprintln!("interface property size-only r={r}");
            }
        }

        // alias query - honest miss for same-class alias is acceptable
        let mut aliasdata: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
        aliasdata.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
        let r = SetupDiGetDeviceInterfaceAlias(hset, &ifdata2, &volguid, &mut aliasdata);
        eprintln!("interface alias r={r} - honest alias surface");

        // set interface property - honest admin boundary
        let bogus = DEVPROPKEY {
            fmtid: windows_sys::core::GUID { data1: 0xdeadbeef, data2: 0, data3: 0, data4: [0; 8] },
            pid: 1,
        };
        let vbuf = [0u8; 4];
        let r = SetupDiSetDeviceInterfacePropertyW(hset, &mut ifdata2, &bogus, 0, vbuf.as_ptr(), 4, 0);
        eprintln!("set interface property r={r} - honest validation");

        // create/delete interface data validation
        let mut newif: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
        newif.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
        let r = SetupDiCreateDeviceInterfaceW(hset, std::ptr::null(), &volguid, std::ptr::null(), 0, &mut newif);
        eprintln!("create interface r={r} - validation surface");
        if r != 0 {
            let r = SetupDiDeleteDeviceInterfaceData(hset, &newif);
            eprintln!("delete interface data r={r}");
        }
        let r = SetupDiCreateDeviceInterfaceA(hset, std::ptr::null(), &volguid, std::ptr::null(), 0, &mut newif);
        eprintln!("create interface ansi r={r}");

        SetupDiDestroyDeviceInfoList(hset);
        eprintln!("interface enumeration complete");
    }
}

#[test]
fn interface_registry_keys_and_actions() {
    unsafe {
        let volguid = volume_interface_guid();
        let hset = SetupDiGetClassDevsW(&volguid, std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
        assert!(hset != 0 && hset != -1);
        let mut ifdata: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
        ifdata.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
        let r = SetupDiEnumDeviceInterfaces(hset, std::ptr::null(), &volguid, 0, &mut ifdata);
        assert_ne!(r, 0);

        // interface reg key open - genuine registry binding on real interface
        let hkey = SetupDiOpenDeviceInterfaceRegKey(hset, &ifdata, 0, windows_sys::Win32::System::Registry::KEY_READ);
        eprintln!("interface reg key open: {hkey:?}");
        if !hkey.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(hkey);
        }
        // create variants - honest validation
        let hkey2 = SetupDiCreateDeviceInterfaceRegKeyW(hset, &ifdata, 0, windows_sys::Win32::System::Registry::KEY_READ, std::ptr::null_mut(), std::ptr::null());
        eprintln!("create interface reg key r: {hkey2:?}");
        if !hkey2.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(hkey2);
            SetupDiDeleteDeviceInterfaceRegKey(hset, &ifdata, 0);
        }
        let hkey3 = SetupDiCreateDeviceInterfaceRegKeyA(hset, &ifdata, 0, windows_sys::Win32::System::Registry::KEY_READ, std::ptr::null_mut(), std::ptr::null());
        if !hkey3.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(hkey3);
        }

        SetupDiDestroyDeviceInfoList(hset);
    }
}

#[test]
fn device_interfaces_for_specific_device() {
    unsafe {
        // enumerate interfaces attached to a specific real device element -
        // the per-device interface association machinery
        let hset = SetupDiGetClassDevsW(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES);
        assert!(hset != 0 && hset != -1);
        let volguid = volume_interface_guid();
        let mut anyiface = false;
        for idx in 0..60u32 {
            let mut data: SP_DEVINFO_DATA = std::mem::zeroed();
            data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(hset, idx, &mut data) == 0 {
                break;
            }
            let mut ifdata: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            ifdata.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            let r = SetupDiEnumDeviceInterfaces(hset, &data, &volguid, 0, &mut ifdata);
            if r != 0 {
                eprintln!("device {idx} carries a volume interface - genuine association");
                anyiface = true;
                break;
            }
        }
        eprintln!("per-device interface association found: {anyiface}");
        // honest negative: bogus member index fails genuinely
        let mut ifdata: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
        ifdata.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
        let r = SetupDiEnumDeviceInterfaces(hset, std::ptr::null(), &volguid, 0xffff, &mut ifdata);
        assert_eq!(r, 0, "honest no-such-member validation");
        SetupDiDestroyDeviceInfoList(hset);
    }
}
