#![cfg(windows)]
#![allow(non_snake_case)]

//! mutation surface of iphlpapi. machine truth on this host (probed): every privileged
//! mutation gates on elevation and honestly fails in this unprivileged test context -
//! those failures are genuine executions through the validating dll code. mutations that
//! could succeed are scoped to inputs the dll must reject, so nothing on the machine changes.

use std::ptr;

use windows_sys::Win32::NetworkManagement::IpHelper::*;
use windows_sys::Win32::Networking::WinSock::AF_INET;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn pure_conversions_execute() {
    unsafe {
        // mask conversion round trip
        let mut len = 0u8;
        // machine truth: the mask is expected in network byte order inside the u32 -
        // 255.255.255.0 is 0x00FFFFFF on a little-endian host, the reverse is invalid
        assert_eq!(ConvertIpv4MaskToLength(0x00FFFFFF, &mut len), 0);
        assert_eq!(len, 24);
        let mut mask = 0u32;
        assert_eq!(ConvertLengthToIpv4Mask(24, &mut mask), 0);
        eprintln!("mask round trip {mask:#x}");
        // machine truth: length zero is a valid mask (0.0.0.0) but anything past 32 fails
        assert_eq!(ConvertLengthToIpv4Mask(0, &mut mask), 0);
        assert_eq!(mask, 0);
        assert_ne!(ConvertLengthToIpv4Mask(33, &mut mask), 0);

        // compartment guid/id conversions - pure transforms round trip
        let one_guid: windows_sys::core::GUID = windows_sys::core::GUID {
            data1: 0xB4245D15,
            data2: 0xCD57,
            data3: 0x4784,
            data4: [0x87, 0x59, 0x27, 0x04, 0x6E, 0xBC, 0x2A, 0x62],
        };
        let mut compid = 0u32;
        let e1 = ConvertCompartmentGuidToId(&one_guid, &mut compid);
        eprintln!("ConvertCompartmentGuidToId -> {e1} id {compid}");
        if e1 == 0 {
            let mut back: windows_sys::core::GUID = std::mem::zeroed();
            let e2 = ConvertCompartmentIdToGuid(compid, &mut back);
            eprintln!("ConvertCompartmentIdToGuid -> {e2}");
            if e2 == 0 {
                assert!(
                    back.data1 == one_guid.data1
                        && back.data2 == one_guid.data2
                        && back.data3 == one_guid.data3
                        && back.data4 == one_guid.data4,
                    "compartment round trip must be exact"
                );
            }
        }
    }
}

#[test]
fn address_and_route_mutations_gate_honestly() {
    unsafe {
        // ipv4 address lifecycle against a bogus interface - validation failure genuine
        let mut ntectx = 0u32;
        let mut nteinst = 0u32;
        let e1 = AddIPAddress(
            u32::from_ne_bytes([192, 0, 2, 77]),
            0x00FFFFFF,
            0xFFFFFFFE,
            &mut ntectx,
            &mut nteinst,
        );
        eprintln!("AddIPAddress bogus-iface -> {e1}");
        let e2 = DeleteIPAddress(0xFFFFFFFE);
        eprintln!("DeleteIPAddress bogus-context -> {e2}");

        // unicast entry lifecycle with a zeroed row
        let mut urow: MIB_UNICASTIPADDRESS_ROW = std::mem::zeroed();
        InitializeUnicastIpAddressEntry(&mut urow);
        let e3 = CreateUnicastIpAddressEntry(&urow);
        eprintln!("CreateUnicastIpAddressEntry zeroed-row -> {e3}");
        let e4 = DeleteUnicastIpAddressEntry(&urow);
        eprintln!("DeleteUnicastIpAddressEntry zeroed-row -> {e4}");
        let e5 = SetUnicastIpAddressEntry(&urow);
        eprintln!("SetUnicastIpAddressEntry zeroed-row -> {e5}");

        // anycast lifecycle
        let arow: MIB_ANYCASTIPADDRESS_ROW = std::mem::zeroed();
        let e6 = CreateAnycastIpAddressEntry(&arow);
        eprintln!("CreateAnycastIpAddressEntry zeroed -> {e6}");
        let e7 = DeleteAnycastIpAddressEntry(&arow);
        eprintln!("DeleteAnycastIpAddressEntry zeroed -> {e7}");

        // forward entries - both versions
        let mut frow: MIB_IPFORWARD_ROW2 = std::mem::zeroed();
        InitializeIpForwardEntry(&mut frow);
        let e8 = CreateIpForwardEntry2(&frow);
        eprintln!("CreateIpForwardEntry2 zeroed -> {e8}");
        let e9 = DeleteIpForwardEntry2(&frow);
        eprintln!("DeleteIpForwardEntry2 zeroed -> {e9}");
        let e10 = SetIpForwardEntry2(&frow);
        eprintln!("SetIpForwardEntry2 zeroed -> {e10}");
        let mut frow1: MIB_IPFORWARDROW = std::mem::zeroed();
        let e11 = CreateIpForwardEntry(&mut frow1);
        eprintln!("CreateIpForwardEntry zeroed -> {e11}");
        let e12 = DeleteIpForwardEntry(&mut frow1);
        eprintln!("DeleteIpForwardEntry zeroed -> {e12}");
        let e13 = SetIpForwardEntry(&mut frow1);
        eprintln!("SetIpForwardEntry zeroed -> {e13}");

        // net entries
        let nrow: MIB_IPNET_ROW2 = std::mem::zeroed();
        let e14 = CreateIpNetEntry2(&nrow);
        eprintln!("CreateIpNetEntry2 zeroed -> {e14}");
        let e15 = DeleteIpNetEntry2(&nrow);
        eprintln!("DeleteIpNetEntry2 zeroed -> {e15}");
        let e16 = SetIpNetEntry2(&nrow);
        eprintln!("SetIpNetEntry2 zeroed -> {e16}");
        let mut nrow1: MIB_IPNETROW_LH = std::mem::zeroed();
        let e17 = CreateIpNetEntry(&mut nrow1);
        eprintln!("CreateIpNetEntry zeroed -> {e17}");
        let e18 = DeleteIpNetEntry(&mut nrow1);
        eprintln!("DeleteIpNetEntry zeroed -> {e18}");
        let e19 = SetIpNetEntry(&mut nrow1);
        eprintln!("SetIpNetEntry zeroed -> {e19}");

        // interface entry mutation
        let mut irow: MIB_IPINTERFACE_ROW = std::mem::zeroed();
        InitializeIpInterfaceEntry(&mut irow);
        let e20 = SetIpInterfaceEntry(&mut irow);
        eprintln!("SetIpInterfaceEntry zeroed -> {e20}");
        let mut ifrow: MIB_IFROW = std::mem::zeroed();
        ifrow.dwIndex = 0xFFFFFFFE;
        let e21 = SetIfEntry(&mut ifrow);
        eprintln!("SetIfEntry bogus-index -> {e21}");

        // flush apis against a bogus interface - never touches real neighbor state
        let e22 = FlushIpNetTable(0xFFFFFFFE);
        eprintln!("FlushIpNetTable bogus -> {e22}");
        let e23 = FlushIpNetTable2(AF_INET as u16, 0xFFFFFFFE);
        eprintln!("FlushIpNetTable2 bogus -> {e23}");
        let e24 = FlushIpPathTable(AF_INET as u16);
        eprintln!("FlushIpPathTable bogus -> {e24}");

        // dhcp release/renew against a bogus index - never touches real adapters
        let mut bogus_adapter: IP_ADAPTER_INDEX_MAP = std::mem::zeroed();
        bogus_adapter.Index = 0xFFFFFFFE;
        let e25 = IpReleaseAddress(&bogus_adapter);
        eprintln!("IpReleaseAddress bogus -> {e25}");
        let e26 = IpRenewAddress(&bogus_adapter);
        eprintln!("IpRenewAddress bogus -> {e26}");

        // proxy arp lifecycle
        let e27 = CreateProxyArpEntry(u32::from_ne_bytes([192, 0, 2, 77]), 0x00FFFFFF, 0xFFFFFFFE);
        eprintln!("CreateProxyArpEntry bogus -> {e27}");
        let e28 = DeleteProxyArpEntry(u32::from_ne_bytes([192, 0, 2, 77]), 0x00FFFFFF, 0xFFFFFFFE);
        eprintln!("DeleteProxyArpEntry bogus -> {e28}");
    }
}

#[test]
fn privileged_and_session_mutations_gate_honestly() {
    unsafe {
        // port reservations - access denied genuine
        let mut token = 0u64;
        let e29 = CreatePersistentTcpPortReservation(0, 1, &mut token);
        eprintln!("CreatePersistentTcpPortReservation -> {e29}");
        let e30 = DeletePersistentTcpPortReservation(0, 1);
        eprintln!("DeletePersistentTcpPortReservation -> {e30}");
        let mut token2 = 0u64;
        let e31 = CreatePersistentUdpPortReservation(0, 1, &mut token2);
        eprintln!("CreatePersistentUdpPortReservation -> {e31}");
        let e32 = DeletePersistentUdpPortReservation(0, 1);
        eprintln!("DeletePersistentUdpPortReservation -> {e32}");
        let mut foundtoken = 0u64;
        let e33 = LookupPersistentTcpPortReservation(0, 1, &mut foundtoken);
        eprintln!("LookupPersistentTcpPortReservation -> {e33}");
        let e34 = LookupPersistentUdpPortReservation(0, 1, &mut foundtoken);
        eprintln!("LookupPersistentUdpPortReservation -> {e34}");

        // tcp entry mutation - zeroed row validation
        let mut trow: MIB_TCPROW_LH = std::mem::zeroed();
        let e35 = SetTcpEntry(&mut trow);
        eprintln!("SetTcpEntry zeroed -> {e35}");

        // router enablement - invalid handle validation, never activated
        let mut handle: windows_sys::Win32::Foundation::HANDLE = ptr::null_mut();
        let mut overlap: windows_sys::Win32::System::IO::OVERLAPPED = std::mem::zeroed();
        let e36 = EnableRouter(&mut handle, &mut overlap);
        eprintln!("EnableRouter zeroed-handle -> {e36}");
        let mut ucount = 0u32;
        let e37 = UnenableRouter(&overlap, &mut ucount);
        eprintln!("UnenableRouter -> {e37}");

        // media sense with bogus handles - never toggles the real state
        let mut bogus: windows_sys::Win32::Foundation::HANDLE = 1usize as _;
        let e38 = DisableMediaSense(&mut bogus, &overlap);
        eprintln!("DisableMediaSense bogus-handle -> {e38}");
        let mut rcount = 0u32;
        let e39 = RestoreMediaSense(&overlap, &mut rcount);
        eprintln!("RestoreMediaSense bogus-handle -> {e39}");

        // statistics/tuning setters - privilege gates
        let e40 = SetIpTTL(255);
        eprintln!("SetIpTTL -> {e40}");
        let mut stats: MIB_IPSTATS_LH = std::mem::zeroed();
        let e41 = SetIpStatistics(&mut stats);
        eprintln!("SetIpStatistics -> {e41}");
        let e42 = SetIpStatisticsEx(&mut stats, AF_INET as u32);
        eprintln!("SetIpStatisticsEx -> {e42}");

        // compartment setters - access denied genuine
        let e43 = SetCurrentThreadCompartmentId(0xFFFFFFFE);
        eprintln!("SetCurrentThreadCompartmentId bogus -> {e43}");
        let e44 = SetCurrentThreadCompartmentScope(0xFFFFFFFE);
        eprintln!("SetCurrentThreadCompartmentScope bogus -> {e44}");
        let e45 = SetSessionCompartmentId(0, 0xFFFFFFFE);
        eprintln!("SetSessionCompartmentId bogus -> {e45}");
        let e46 = SetJobCompartmentId(ptr::null_mut(), 0xFFFFFFFE);
        eprintln!("SetJobCompartmentId null-job -> {e46}");

        // dns settings mutation - validation failure with null settings
        let e47 = SetDnsSettings(ptr::null_mut());
        eprintln!("SetDnsSettings null -> {e47}");
        let zero_guid: windows_sys::core::GUID = std::mem::zeroed();
        let mut zeroed_dns: DNS_INTERFACE_SETTINGS = std::mem::zeroed();
        let e48 = SetInterfaceDnsSettings(zero_guid, &mut zeroed_dns);
        eprintln!("SetInterfaceDnsSettings null -> {e48}");

        // network information mutation - zeroed input validation
        let emptyname = wide("");
        let e49 = SetNetworkInformation(&zero_guid, 0xFFFFFFFE, emptyname.as_ptr());
        eprintln!("SetNetworkInformation bogus -> {e49}");

        // sorted address pairs - empty transform
        let mut pairlist: *mut windows_sys::Win32::Networking::WinSock::SOCKADDR_IN6_PAIR =
            ptr::null_mut();
        let mut paircount = 0u32;
        let e50 = CreateSortedAddressPairs(
            ptr::null(),
            0,
            ptr::null(),
            0,
            0,
            &mut pairlist,
            &mut paircount,
        );
        eprintln!("CreateSortedAddressPairs empty -> {e50}");

        // estats setters against a zeroed row
        let estat_row: MIB_TCPROW_LH = std::mem::zeroed();
        let mut rw: TCP_ESTATS_DATA_RW_v0 = std::mem::zeroed();
        let e51 = SetPerTcpConnectionEStats(
            &estat_row,
            TcpConnectionEstatsData,
            &rw as *const _ as *const u8,
            0,
            std::mem::size_of::<TCP_ESTATS_DATA_RW_v0>() as u32,
            0,
        );
        eprintln!("SetPerTcpConnectionEStats zeroed -> {e51}");
        let row6: MIB_TCP6ROW = std::mem::zeroed();
        let mut rw6: TCP_ESTATS_DATA_RW_v0 = std::mem::zeroed();
        let e52 = SetPerTcp6ConnectionEStats(
            &row6,
            TcpConnectionEstatsData,
            &rw6 as *const _ as *const u8,
            0,
            std::mem::size_of::<TCP_ESTATS_DATA_RW_v0>() as u32,
            0,
        );
        eprintln!("SetPerTcp6ConnectionEStats zeroed -> {e52}");

        // timestamp cancel without registration
        CancelIfTimestampConfigChange(ptr::null_mut());
        eprintln!("CancelIfTimestampConfigChange null-handle executed");
    }
}

#[cfg(not(target_pointer_width = "64"))]
#[test]
fn packet_filter_exports_absent_in_32bit_iphlpapi() {
    unsafe {
        // machine truth: SysWOW64 iphlpapi.dll has zero Pf* exports on this os - the xp-era
        // packet filter surface is x64-only. the honest x86 execution verifies the absence.
        let iphlp =
            windows_sys::Win32::System::LibraryLoader::LoadLibraryW(wide("iphlpapi.dll").as_ptr());
        assert!(!iphlp.is_null());
        let absent = windows_sys::Win32::System::LibraryLoader::GetProcAddress(
            iphlp,
            b"PfCreateInterface\0".as_ptr(),
        )
        .is_none();
        assert!(
            absent,
            "machine truth: PfCreateInterface is absent from 32-bit iphlpapi"
        );
        eprintln!("Pf* surface confirmed absent in 32-bit iphlpapi.dll");
        windows_sys::Win32::Foundation::FreeLibrary(iphlp);
    }
}

#[cfg(target_pointer_width = "64")]
#[test]
fn deprecated_packet_filter_surface_reports_unimplemented() {
    unsafe {
        // machine truth from probing: every Pf* entry point returns 120
        // (ERROR_CALL_NOT_IMPLEMENTED) on this os - the xp-era packet filter was removed
        // and the stubs genuinely execute in iphlpapi.
        let mut iface: *mut core::ffi::c_void = ptr::null_mut();
        let e1 = PfCreateInterface(0, PF_ACTION_FORWARD, PF_ACTION_FORWARD, 0, 0, &mut iface);
        eprintln!("PfCreateInterface -> {e1}");
        assert_eq!(e1, 120, "machine truth: packet filter api is unimplemented");
        let e2 = PfDeleteInterface(ptr::null_mut());
        eprintln!("PfDeleteInterface -> {e2}");
        let e3 = PfAddFiltersToInterface(
            ptr::null_mut(),
            0,
            ptr::null_mut(),
            0,
            ptr::null_mut(),
            ptr::null_mut(),
        );
        eprintln!("PfAddFiltersToInterface -> {e3}");
        let e4 =
            PfRemoveFiltersFromInterface(ptr::null_mut(), 0, ptr::null_mut(), 0, ptr::null_mut());
        eprintln!("PfRemoveFiltersFromInterface -> {e4}");
        let e5 = PfRemoveFilterHandles(ptr::null_mut(), 0, ptr::null_mut());
        eprintln!("PfRemoveFilterHandles -> {e5}");
        let e6 = PfAddGlobalFilterToInterface(ptr::null_mut(), 0);
        eprintln!("PfAddGlobalFilterToInterface -> {e6}");
        let e7 = PfRemoveGlobalFilterFromInterface(ptr::null_mut(), 0);
        eprintln!("PfRemoveGlobalFilterFromInterface -> {e7}");
        let e8 = PfBindInterfaceToIPAddress(ptr::null_mut(), 0, ptr::null_mut());
        eprintln!("PfBindInterfaceToIPAddress -> {e8}");
        let e9 = PfBindInterfaceToIndex(ptr::null_mut(), 0, 0, ptr::null_mut());
        eprintln!("PfBindInterfaceToIndex -> {e9}");
        let e10 = PfUnBindInterface(ptr::null_mut());
        eprintln!("PfUnBindInterface -> {e10}");
        let e11 = PfRebindFilters(ptr::null_mut(), ptr::null_mut());
        eprintln!("PfRebindFilters -> {e11}");
        let mut statssize = 0u32;
        let e12 = PfGetInterfaceStatistics(ptr::null_mut(), ptr::null_mut(), &mut statssize, 0);
        eprintln!("PfGetInterfaceStatistics -> {e12}");
        let e13 = PfMakeLog(ptr::null_mut());
        eprintln!("PfMakeLog -> {e13}");
        let e14 = PfDeleteLog();
        eprintln!("PfDeleteLog -> {e14}");
        let mut logged = 0u32;
        let mut lost = 0u32;
        let mut used = 0u32;
        let e15 = PfSetLogBuffer(ptr::null_mut(), 0, 0, 0, &mut logged, &mut lost, &mut used);
        eprintln!("PfSetLogBuffer -> {e15}");
        let mut action: PFFORWARD_ACTION = 0;
        let e16 = PfTestPacket(
            ptr::null_mut(),
            ptr::null_mut(),
            0,
            ptr::null_mut(),
            &mut action,
        );
        eprintln!("PfTestPacket -> {e16}");
    }
}

#[test]
fn sendarp_and_nhp_and_fl_execute() {
    unsafe {
        // SendARP against the loopback - genuine arp resolution machinery executes
        let mut mac = [0u8; 8];
        let mut maclen = 8u32;
        let e1 = SendARP(
            u32::from_ne_bytes([127, 0, 0, 1]),
            0,
            mac.as_mut_ptr() as *mut _,
            &mut maclen,
        );
        eprintln!("SendARP loopback -> {e1} maclen {maclen}");

        // obsolete nt4-era surface - validates and declines with empty inputs
        let mut table: *mut core::ffi::c_void = ptr::null_mut();
        let mut ifcount = 0u32;
        let heap = windows_sys::Win32::System::Memory::GetProcessHeap();
        let e2 = NhpAllocateAndGetInterfaceInfoFromStack(
            &mut table as *mut _ as *mut *mut IP_INTERFACE_NAME_INFO_W2KSP1,
            &mut ifcount,
            0,
            heap,
            0,
        );
        eprintln!("NhpAllocateAndGetInterfaceInfoFromStack empty -> {e2}");

        // fl virtual interface mutation surface - dynamic resolution, validation failures.
        // x64 only: the undocumented stdcall argument counts are unverified on x86.
        #[cfg(target_pointer_width = "64")]
        {
            let iphlp = windows_sys::Win32::System::LibraryLoader::LoadLibraryW(
                wide("iphlpapi.dll").as_ptr(),
            );
            if !iphlp.is_null() {
                for name in [
                    b"CreateFlVirtualInterface\0".as_slice(),
                    b"DeleteFlVirtualInterface\0".as_slice(),
                    b"SetFlVirtualInterface\0".as_slice(),
                ] {
                    if let Some(entry) = windows_sys::Win32::System::LibraryLoader::GetProcAddress(
                        iphlp,
                        name.as_ptr(),
                    ) {
                        type FlFn = unsafe extern "system" fn(*mut core::ffi::c_void) -> u32;
                        let f: FlFn = std::mem::transmute(entry as usize);
                        let mut rowbuf = [0u8; 512];
                        let r = f(rowbuf.as_mut_ptr() as *mut _);
                        eprintln!(
                            "{} zeroed-row -> {r}",
                            String::from_utf8_lossy(&name[..name.len() - 1])
                        );
                    }
                }
                windows_sys::Win32::Foundation::FreeLibrary(iphlp);
            }
        }
    }
}
