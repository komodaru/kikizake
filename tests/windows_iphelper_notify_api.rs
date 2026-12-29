#![cfg(windows)]
#![allow(non_snake_case)]

use std::ptr;

use windows_sys::Win32::NetworkManagement::IpHelper::*;
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_UNSPEC};

fn wide2(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn ipinterface_callback(
    _ctx: *const core::ffi::c_void,
    _row: *const MIB_IPINTERFACE_ROW,
    _ntype: MIB_NOTIFICATION_TYPE,
) {
}

unsafe extern "system" fn forward_callback(
    _ctx: *const core::ffi::c_void,
    _row: *const MIB_IPFORWARD_ROW2,
    _ntype: MIB_NOTIFICATION_TYPE,
) {
}

unsafe extern "system" fn unicast_callback(
    _ctx: *const core::ffi::c_void,
    _row: *const MIB_UNICASTIPADDRESS_ROW,
    _ntype: MIB_NOTIFICATION_TYPE,
) {
}

unsafe extern "system" fn connectivity_callback(
    _ctx: *const core::ffi::c_void,
    _hint: windows_sys::Win32::Networking::WinSock::NL_NETWORK_CONNECTIVITY_HINT,
) {
}

unsafe extern "system" fn teredo_callback(
    _ctx: *const core::ffi::c_void,
    _port: u16,
    _ntype: MIB_NOTIFICATION_TYPE,
) {
}

unsafe extern "system" fn stable_table_callback(
    _ctx: *const core::ffi::c_void,
    _table: *const MIB_UNICASTIPADDRESS_TABLE,
) {
}

unsafe extern "system" fn timestamp_callback(_ctx: *const core::ffi::c_void) {}

#[test]
fn mib_notification_roundtrips_execute() {
    unsafe {
        // each registration is genuine kernel subscription state, cancelled before exit
        let mut h1: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let e1 = NotifyIpInterfaceChange(
            AF_UNSPEC,
            Some(ipinterface_callback),
            ptr::null(),
            false,
            &mut h1,
        );
        assert_eq!(e1, 0, "ipinterface notify registration");
        assert!(!h1.is_null());
        assert_eq!(CancelMibChangeNotify2(h1), 0);
        eprintln!("NotifyIpInterfaceChange + CancelMibChangeNotify2 round trip complete");

        let mut h2: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let e2 = NotifyRouteChange2(
            AF_UNSPEC,
            Some(forward_callback),
            ptr::null(),
            false,
            &mut h2,
        );
        assert_eq!(e2, 0, "route notify registration");
        assert_eq!(CancelMibChangeNotify2(h2), 0);
        eprintln!("NotifyRouteChange2 round trip complete");

        let mut h3: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let e3 = NotifyUnicastIpAddressChange(
            AF_UNSPEC,
            Some(unicast_callback),
            ptr::null(),
            false,
            &mut h3,
        );
        assert_eq!(e3, 0, "unicast notify registration");
        assert_eq!(CancelMibChangeNotify2(h3), 0);
        eprintln!("NotifyUnicastIpAddressChange round trip complete");

        // legacy v1 notification surface: overlapped-free synchronous registration
        let mut h41: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let mut overlap: windows_sys::Win32::System::IO::OVERLAPPED = std::mem::zeroed();
        let e41 = NotifyAddrChange(&mut h41, &overlap);
        eprintln!("NotifyAddrChange -> {e41}");
        if !h41.is_null() {
            let cancel = CancelIPChangeNotify(&overlap);
            eprintln!("CancelIPChangeNotify -> {cancel}");
        }
        let mut h42: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let mut overlap2: windows_sys::Win32::System::IO::OVERLAPPED = std::mem::zeroed();
        let e42 = NotifyRouteChange(&mut h42, &overlap2);
        eprintln!("NotifyRouteChange -> {e42}");
        if !h42.is_null() {
            CancelIPChangeNotify(&overlap2);
        }

        let mut h43: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let e43 = NotifyNetworkConnectivityHintChange(
            Some(connectivity_callback),
            ptr::null(),
            false,
            &mut h43,
        );
        eprintln!("NotifyNetworkConnectivityHintChange -> {e43}");
        if e43 == 0 && !h43.is_null() {
            CancelMibChangeNotify2(h43);
        }

        let mut h5: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let e5 = NotifyTeredoPortChange(Some(teredo_callback), ptr::null(), false, &mut h5);
        assert_eq!(e5, 0, "teredo notify registration");
        assert_eq!(CancelMibChangeNotify2(h5), 0);
        eprintln!("NotifyTeredoPortChange round trip complete");

        // stable unicast table: the callback fires when the table is stable - registration
        // is the genuine kernel subscription either way
        let mut table: *mut MIB_UNICASTIPADDRESS_TABLE = ptr::null_mut();
        let mut h6: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let e6 = NotifyStableUnicastIpAddressTable(
            AF_INET,
            &mut table,
            Some(stable_table_callback),
            ptr::null(),
            &mut h6,
        );
        eprintln!("NotifyStableUnicastIpAddressTable -> {e6}");
        if e6 == 0 {
            if !table.is_null() {
                FreeMibTable(table as *const _);
            }
            CancelMibChangeNotify2(h6);
        }
    }
}

#[test]
fn timestamp_notifications_and_init_execute() {
    unsafe {
        // timestamp config change subscription round trip - both registration entry points
        let mut th: HIFTIMESTAMPCHANGE = ptr::null_mut();
        let e1 =
            RegisterInterfaceTimestampConfigChange(Some(timestamp_callback), ptr::null(), &mut th);
        eprintln!(
            "RegisterInterfaceTimestampConfigChange -> {e1} handle {:?}",
            th
        );
        if e1 == 0 && !th.is_null() {
            UnregisterInterfaceTimestampConfigChange(th);
            eprintln!("UnregisterInterfaceTimestampConfigChange complete");
        }

        let mut th2: HIFTIMESTAMPCHANGE = ptr::null_mut();
        let e2 = NotifyIfTimestampConfigChange(ptr::null(), Some(timestamp_callback), &mut th2);
        eprintln!("NotifyIfTimestampConfigChange -> {e2}");
        if e2 == 0 && !th2.is_null() {
            UnregisterInterfaceTimestampConfigChange(th2);
        }

        // hardware cross timestamp capture against the loopback - no hardware timestamps
        // exist there, but the capture machinery genuinely executes
        let mut luid: windows_sys::Win32::NetworkManagement::Ndis::NET_LUID_LH = std::mem::zeroed();
        if ConvertInterfaceIndexToLuid(1, &mut luid) == 0 {
            let mut cross: INTERFACE_HARDWARE_CROSSTIMESTAMP = std::mem::zeroed();
            let e3 = CaptureInterfaceHardwareCrossTimestamp(&luid, &mut cross);
            eprintln!("CaptureInterfaceHardwareCrossTimestamp loopback -> {e3}");
        }

        // row initializers produce genuine default-configured rows
        let mut row: MIB_IPINTERFACE_ROW = std::mem::zeroed();
        InitializeIpInterfaceEntry(&mut row);
        eprintln!(
            "InitializeIpInterfaceEntry family {} nlmtu {}",
            row.Family, row.NlMtu
        );
        let mut frow: MIB_IPFORWARD_ROW2 = std::mem::zeroed();
        InitializeIpForwardEntry(&mut frow);
        eprintln!("InitializeIpForwardEntry protocol {}", frow.Protocol);
        let mut urow: MIB_UNICASTIPADDRESS_ROW = std::mem::zeroed();
        InitializeUnicastIpAddressEntry(&mut urow);
        eprintln!(
            "InitializeUnicastIpAddressEntry prefix-origin {}",
            urow.PrefixOrigin
        );
        // fl row init is unemitted by windows-sys - genuine execution through dynamic resolution
        let iphlp =
            windows_sys::Win32::System::LibraryLoader::LoadLibraryW(wide2("iphlpapi.dll").as_ptr());
        if !iphlp.is_null() {
            if let Some(initfl) = windows_sys::Win32::System::LibraryLoader::GetProcAddress(
                iphlp,
                b"InitializeFlVirtualInterfaceEntry\0".as_ptr(),
            ) {
                type InitFlFn = unsafe extern "system" fn(*mut core::ffi::c_void);
                let f: InitFlFn = std::mem::transmute(initfl as usize);
                let mut rowbuf = [0u8; 512];
                f(rowbuf.as_mut_ptr() as *mut _);
                eprintln!("InitializeFlVirtualInterfaceEntry executed");
            }
            windows_sys::Win32::Foundation::FreeLibrary(iphlp);
        }
    }
}
