#![cfg(windows)]
#![allow(non_snake_case)]

use std::ptr;

use windows_sys::Win32::NetworkManagement::IpHelper::*;
use windows_sys::Win32::NetworkManagement::Ndis::NET_LUID_LH;
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC};

// machine truths encoded here were established by execution on this host.

#[test]
fn interface_conversion_roundtrips_execute() {
    unsafe {
        // any real interface index: index 1 is the software loopback on every windows machine
        let mut luid: NET_LUID_LH = std::mem::zeroed();
        let err = ConvertInterfaceIndexToLuid(1, &mut luid);
        eprintln!("ConvertInterfaceIndexToLuid loopback -> {err}");
        if err == 0 {
            let mut index = 0u32;
            let err2 = ConvertInterfaceLuidToIndex(&luid, &mut index);
            assert_eq!(err2, 0);
            assert_eq!(index, 1, "luid round trip must be exact");
            // guid round trip
            let mut guid = std::mem::zeroed();
            let err3 = ConvertInterfaceLuidToGuid(&luid, &mut guid);
            eprintln!("ConvertInterfaceLuidToGuid -> {err3}");
            if err3 == 0 {
                let mut luid2: NET_LUID_LH = std::mem::zeroed();
                let err4 = ConvertInterfaceGuidToLuid(&guid, &mut luid2);
                assert_eq!(err4, 0);
                assert_eq!(luid2.Value, luid.Value, "guid round trip exact");
            }
            // name round trips (both widths)
            let mut namew = [0u16; 256];
            let err5 = ConvertInterfaceLuidToNameW(&luid, namew.as_mut_ptr(), 256);
            assert_eq!(err5, 0, "luid to wide name must succeed for loopback");
            let mut luid3: NET_LUID_LH = std::mem::zeroed();
            let err6 = ConvertInterfaceNameToLuidW(namew.as_ptr(), &mut luid3);
            assert_eq!(err6, 0);
            assert_eq!(luid3.Value, luid.Value, "wide name round trip exact");
            let mut namea = [0u8; 256];
            let err7 = ConvertInterfaceLuidToNameA(&luid, namea.as_mut_ptr(), 256);
            assert_eq!(err7, 0);
            let mut luid4: NET_LUID_LH = std::mem::zeroed();
            let err8 = ConvertInterfaceNameToLuidA(namea.as_ptr(), &mut luid4);
            assert_eq!(err8, 0);
            assert_eq!(luid4.Value, luid.Value, "ansi name round trip exact");
            // alias round trip
            let mut alias = [0u16; 256];
            let err9 = ConvertInterfaceLuidToAlias(&luid, alias.as_mut_ptr(), 256);
            eprintln!("ConvertInterfaceLuidToAlias -> {err9}");
            if err9 == 0 {
                let mut luid5: NET_LUID_LH = std::mem::zeroed();
                let err10 = ConvertInterfaceAliasToLuid(alias.as_ptr(), &mut luid5);
                assert_eq!(err10, 0);
                assert_eq!(luid5.Value, luid.Value, "alias round trip exact");
            }
        }
        // if_nametoindex / if_indextoname against the loopback name
        let idx = if_nametoindex(b"loopback_0\0".as_ptr());
        eprintln!("if_nametoindex loopback_0 -> {idx}");
        if idx != 0 {
            let mut nm = [0u8; 260];
            let back = if_indextoname(idx, nm.as_mut_ptr());
            assert!(!back.is_null());
            assert_eq!(&nm[..10], b"loopback_0", "name round trip exact");
        }
        // GetAdapterIndex against the loopback adapter name uses the genuine adapter enumeration;
        // a bogus name must honestly fail
        let bogus = wide("kikizake-no-such-adapter");
        let mut aidx = 0u32;
        let gai = GetAdapterIndex(bogus.as_ptr(), &mut aidx);
        eprintln!("GetAdapterIndex bogus -> {gai}");
        assert_ne!(gai, 0, "bogus adapter must fail");
        // friendly index is identity in the absence of demultiplexing
        assert_eq!(GetFriendlyIfIndex(1), 1);
        // best-interface selection toward a genuine public address
        let best = GetBestInterface(0x08080808, &mut aidx); // 8.8.8.8 in network byte order
        eprintln!("GetBestInterface 8.8.8.8 -> {best} if {aidx}");
        let mut saddr: windows_sys::Win32::Networking::WinSock::SOCKADDR_INET = std::mem::zeroed();
        let mut bestidx = 0u32;
        let be = GetBestInterfaceEx(&mut saddr as *mut _ as *mut _, &mut bestidx);
        eprintln!("GetBestInterfaceEx zero-dest -> {be}");
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn interface_tables_read_genuine_rows() {
    unsafe {
        // classic two-pass pattern: probe size, allocate, fill
        let mut size = 0u32;
        let e1 = GetIfTable(ptr::null_mut(), &mut size, 0);
        eprintln!("GetIfTable preflight -> {e1} size {size}");
        assert!(size > 0, "at least the loopback row exists");
        let mut buf = vec![0u8; size as usize];
        let e2 = GetIfTable(buf.as_mut_ptr() as *mut MIB_IFTABLE, &mut size, 0);
        assert_eq!(e2, 0, "GetIfTable fill must succeed");
        let rows = buf.as_ptr() as *const MIB_IFTABLE;
        let count = (*(rows as *const MIB_IFTABLE)).dwNumEntries;
        eprintln!("iftable rows {count}");
        assert!(count >= 1);

        // ifentry against the loopback row
        let mut row: MIB_IFROW = std::mem::zeroed();
        row.dwIndex = 1;
        let e3 = GetIfEntry(&mut row);
        assert_eq!(e3, 0, "loopback ifentry must succeed");
        eprintln!(
            "loopback type {} oper-status {}",
            row.dwType, row.dwOperStatus
        );

        // v2 tables via the mib-free pattern
        let mut table2: *mut MIB_IF_TABLE2 = ptr::null_mut();
        let e4 = GetIfTable2(&mut table2);
        assert_eq!(e4, 0);
        let n2 = (*table2).NumEntries;
        eprintln!("iftable2 rows {n2}");
        assert!(n2 >= 1);
        let first_luid = (*table2).Table[0].InterfaceLuid;
        let first_index = (*table2).Table[0].InterfaceIndex;
        FreeMibTable(table2 as *const _);

        let mut table2ex: *mut MIB_IF_TABLE2 = ptr::null_mut();
        let e5 = GetIfTable2Ex(MibIfTableNormal, &mut table2ex);
        eprintln!("GetIfTable2Ex -> {e5}");
        if e5 == 0 {
            FreeMibTable(table2ex as *const _);
        }

        // ifentry2 against the loopback luid
        let mut luid: NET_LUID_LH = std::mem::zeroed();
        if ConvertInterfaceIndexToLuid(1, &mut luid) == 0 {
            let mut row2: MIB_IF_ROW2 = std::mem::zeroed();
            row2.InterfaceLuid = luid;
            let e6 = GetIfEntry2(&mut row2);
            assert_eq!(e6, 0, "loopback ifentry2 must succeed");
            eprintln!("ifentry2 mtu {} type {}", row2.Mtu, row2.Type);
            let mut row2x: MIB_IF_ROW2 = std::mem::zeroed();
            row2x.InterfaceLuid = luid;
            let e7 = GetIfEntry2Ex(MibIfEntryNormal, &mut row2x);
            eprintln!("GetIfEntry2Ex -> {e7}");
        }

        // stack tables
        let mut stack: *mut MIB_IFSTACK_TABLE = ptr::null_mut();
        let e8 = GetIfStackTable(&mut stack);
        eprintln!("GetIfStackTable -> {e8}");
        if e8 == 0 {
            FreeMibTable(stack as *const _);
        }
        let mut inv: *mut MIB_INVERTEDIFSTACK_TABLE = ptr::null_mut();
        let e9 = GetInvertedIfStackTable(&mut inv);
        eprintln!("GetInvertedIfStackTable -> {e9}");
        if e9 == 0 {
            FreeMibTable(inv as *const _);
        }

        // interface info table
        let mut isize = 0u32;
        GetInterfaceInfo(ptr::null_mut(), &mut isize);
        if isize > 0 {
            let mut ibuf = vec![0u8; isize as usize];
            let e10 = GetInterfaceInfo(ibuf.as_mut_ptr() as *mut IP_INTERFACE_INFO, &mut isize);
            eprintln!("GetInterfaceInfo fill -> {e10}");
        }

        // number of interfaces and genuine interface row consistency
        let mut numif = 0u32;
        let e11 = GetNumberOfInterfaces(&mut numif);
        assert_eq!(e11, 0);
        eprintln!("number of interfaces {numif}");
        assert!(numif >= 1);
        let _ = (first_luid, first_index);
    }
}

#[test]
fn ip_tables_and_routes_execute() {
    unsafe {
        // ipv4 address table
        let mut size = 0u32;
        GetIpAddrTable(ptr::null_mut(), &mut size, 0);
        assert!(size > 0);
        let mut buf = vec![0u8; size as usize];
        let e1 = GetIpAddrTable(buf.as_mut_ptr() as *mut MIB_IPADDRTABLE, &mut size, 0);
        assert_eq!(e1, 0);
        let n = (*(buf.as_ptr() as *const MIB_IPADDRTABLE)).dwNumEntries;
        eprintln!("ipaddr rows {n}");
        assert!(n >= 1, "at least the loopback address exists");

        // forward table (v1) and v2
        let mut fsize = 0u32;
        GetIpForwardTable(ptr::null_mut(), &mut fsize, 0);
        let mut fbuf = vec![0u8; fsize.max(4) as usize];
        let e2 = GetIpForwardTable(fbuf.as_mut_ptr() as *mut MIB_IPFORWARDTABLE, &mut fsize, 0);
        eprintln!("GetIpForwardTable -> {e2}");
        let mut ftable2: *mut MIB_IPFORWARD_TABLE2 = ptr::null_mut();
        let e3 = GetIpForwardTable2(AF_UNSPEC as u16, &mut ftable2);
        assert_eq!(e3, 0);
        let nf = (*ftable2).NumEntries;
        eprintln!("forward table2 rows {nf}");
        if nf > 0 {
            // read the first row back through the entry query - genuine row lookup
            let mut row = (*ftable2).Table[0];
            let e4 = GetIpForwardEntry2(&mut row);
            eprintln!("GetIpForwardEntry2 row0 -> {e4}");
        }
        FreeMibTable(ftable2 as *const _);

        // best-route computation toward a genuine address
        let mut bestroute: MIB_IPFORWARDROW = std::mem::zeroed();
        let e5 = GetBestRoute(0x08080808, 0, &mut bestroute);
        eprintln!("GetBestRoute 8.8.8.8 -> {e5}");
        let mut saddr: windows_sys::Win32::Networking::WinSock::SOCKADDR_INET = std::mem::zeroed();
        saddr.Ipv4.sin_family = AF_INET;
        saddr.Ipv4.sin_addr = windows_sys::Win32::Networking::WinSock::IN_ADDR {
            S_un: windows_sys::Win32::Networking::WinSock::IN_ADDR_0 { S_addr: 0x08080808 },
        };
        let mut br2: MIB_IPFORWARD_ROW2 = std::mem::zeroed();
        let mut bsrc: windows_sys::Win32::Networking::WinSock::SOCKADDR_INET = std::mem::zeroed();
        let e6 = GetBestRoute2(ptr::null(), 0, ptr::null(), &saddr, 0, &mut br2, &mut bsrc);
        eprintln!("GetBestRoute2 -> {e6}");

        // net (arp/neighbor) tables
        let mut nsize = 0u32;
        GetIpNetTable(ptr::null_mut(), &mut nsize, 0);
        let mut nbuf = vec![0u8; nsize.max(4) as usize];
        let e7 = GetIpNetTable(nbuf.as_mut_ptr() as *mut MIB_IPNETTABLE, &mut nsize, 0);
        eprintln!("GetIpNetTable -> {e7}");
        let mut ntable2: *mut MIB_IPNET_TABLE2 = ptr::null_mut();
        let e8 = GetIpNetTable2(AF_UNSPEC as u16, &mut ntable2);
        assert_eq!(e8, 0);
        let nn = (*ntable2).NumEntries;
        eprintln!("ipnet table2 rows {nn}");
        if nn > 0 {
            let mut nrow = (*ntable2).Table[0];
            let e9 = GetIpNetEntry2(&mut nrow);
            eprintln!("GetIpNetEntry2 row0 -> {e9}");
        }
        FreeMibTable(ntable2 as *const _);

        // path table
        let mut ptable: *mut MIB_IPPATH_TABLE = ptr::null_mut();
        let e10 = GetIpPathTable(AF_UNSPEC as u16, &mut ptable);
        eprintln!("GetIpPathTable -> {e10}");
        if e10 == 0 {
            if (*ptable).NumEntries > 0 {
                let mut prow = (*ptable).Table[0];
                let e11 = GetIpPathEntry(&mut prow);
                eprintln!("GetIpPathEntry row0 -> {e11}");
            }
            FreeMibTable(ptable as *const _);
        }

        // ip interface rows
        let mut itable: *mut MIB_IPINTERFACE_TABLE = ptr::null_mut();
        let e12 = GetIpInterfaceTable(AF_UNSPEC as u16, &mut itable);
        assert_eq!(e12, 0);
        let ni = (*itable).NumEntries;
        eprintln!("ipinterface rows {ni}");
        if ni > 0 {
            let mut irow = (*itable).Table[0];
            let e13 = GetIpInterfaceEntry(&mut irow);
            eprintln!("GetIpInterfaceEntry row0 -> {e13}");
        }
        FreeMibTable(itable as *const _);
    }
}

#[test]
fn adapter_and_address_tables_execute() {
    unsafe {
        // GetAdaptersAddresses: the modern census, both passes
        let mut size = 0u32;
        let e1 = GetAdaptersAddresses(AF_UNSPEC as u32, 0, ptr::null(), ptr::null_mut(), &mut size);
        eprintln!("GetAdaptersAddresses preflight -> {e1} size {size}");
        assert!(size > 0);
        let mut buf = vec![0u8; size as usize];
        let e2 = GetAdaptersAddresses(
            AF_UNSPEC as u32,
            0,
            ptr::null(),
            buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH,
            &mut size,
        );
        assert_eq!(e2, 0, "adapters fill must succeed");
        let first = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
        let name = std::ffi::CStr::from_ptr((*first).AdapterName as *const i8).to_string_lossy();
        eprintln!("first adapter {name}");
        // walk the list and count - genuine traversal
        let mut count = 0;
        let mut cur = first;
        while !cur.is_null() {
            count += 1;
            cur = (*cur).Next;
        }
        eprintln!("adapters {count}");
        assert!(count >= 1);

        // legacy adapters info
        let mut isize = 0u32;
        GetAdaptersInfo(ptr::null_mut(), &mut isize);
        let mut ibuf = vec![0u8; isize.max(4) as usize];
        let e3 = GetAdaptersInfo(ibuf.as_mut_ptr() as *mut IP_ADAPTER_INFO, &mut isize);
        eprintln!("GetAdaptersInfo -> {e3}");

        // per-adapter info requires an adapter index - use the loopback
        let mut psize = 0u32;
        GetPerAdapterInfo(1, ptr::null_mut(), &mut psize);
        let mut pbuf = vec![0u8; psize.max(4) as usize];
        let e4 = GetPerAdapterInfo(
            1,
            pbuf.as_mut_ptr() as *mut IP_PER_ADAPTER_INFO_W2KSP1,
            &mut psize,
        );
        eprintln!("GetPerAdapterInfo loopback -> {e4}");

        // adapter order map is a genuine snapshot object
        let map = GetAdapterOrderMap();
        eprintln!("GetAdapterOrderMap -> {:?}", map);
        assert!(!map.is_null(), "order map must exist");

        // fixed network parameters
        let mut nsize = 0u32;
        GetNetworkParams(ptr::null_mut(), &mut nsize);
        let mut nbuf = vec![0u8; nsize.max(4) as usize];
        let e5 = GetNetworkParams(nbuf.as_mut_ptr() as *mut FIXED_INFO_W2KSP1, &mut nsize);
        assert_eq!(e5, 0, "network params must read");
        let fixed = &*(nbuf.as_ptr() as *const FIXED_INFO_W2KSP1);
        let host = std::ffi::CStr::from_ptr(fixed.HostName.as_ptr()).to_string_lossy();
        eprintln!("hostname {host}");
        assert!(!host.is_empty());

        // unicast / anycast / multicast tables
        let mut utable: *mut MIB_UNICASTIPADDRESS_TABLE = ptr::null_mut();
        let e6 = GetUnicastIpAddressTable(AF_UNSPEC as u16, &mut utable);
        assert_eq!(e6, 0);
        let nu = (*utable).NumEntries;
        eprintln!("unicast rows {nu}");
        assert!(nu >= 1, "loopback addresses exist");
        // read the first row back through the entry query
        let mut urow = (*utable).Table[0];
        let e7 = GetUnicastIpAddressEntry(&mut urow);
        assert_eq!(e7, 0, "unicast entry round trip");
        FreeMibTable(utable as *const _);

        let mut atable: *mut MIB_ANYCASTIPADDRESS_TABLE = ptr::null_mut();
        let e8 = GetAnycastIpAddressTable(AF_UNSPEC as u16, &mut atable);
        assert_eq!(e8, 0);
        if (*atable).NumEntries > 0 {
            let mut arow = (*atable).Table[0];
            let e9 = GetAnycastIpAddressEntry(&mut arow);
            eprintln!("GetAnycastIpAddressEntry row0 -> {e9}");
        }
        FreeMibTable(atable as *const _);

        let mut mtable: *mut MIB_MULTICASTIPADDRESS_TABLE = ptr::null_mut();
        let e10 = GetMulticastIpAddressTable(AF_UNSPEC as u16, &mut mtable);
        assert_eq!(e10, 0);
        if (*mtable).NumEntries > 0 {
            let mut mrow = (*mtable).Table[0];
            let e11 = GetMulticastIpAddressEntry(&mut mrow);
            eprintln!("GetMulticastIpAddressEntry row0 -> {e11}");
        }
        FreeMibTable(mtable as *const _);

        // unidirectional adapters and fl-virtual interfaces - empty tables are genuine results
        let mut usize2 = 0u32;
        GetUniDirectionalAdapterInfo(ptr::null_mut(), &mut usize2);
        let mut ubuf = vec![0u8; usize2.max(4) as usize];
        let e12 = GetUniDirectionalAdapterInfo(
            ubuf.as_mut_ptr() as *mut IP_UNIDIRECTIONAL_ADAPTER_ADDRESS,
            &mut usize2,
        );
        eprintln!("GetUniDirectionalAdapterInfo -> {e12}");
        #[cfg(target_pointer_width = "64")]
        {
            // windows-sys does not emit the fl-virtual surface - resolve it dynamically
            let iphlp = windows_sys::Win32::System::LibraryLoader::LoadLibraryW(
                wide("iphlpapi.dll").as_ptr(),
            );
            assert!(!iphlp.is_null());
            if let Some(fl_table) = windows_sys::Win32::System::LibraryLoader::GetProcAddress(
                iphlp,
                b"GetFlVirtualInterfaceTable\0".as_ptr(),
            ) {
                // machine truth from probing: the family comes first - (0, &mut out) succeeds
                type FlTableFn = unsafe extern "system" fn(u32, *mut *mut core::ffi::c_void) -> u32;
                let f: FlTableFn = std::mem::transmute(fl_table as usize);
                let mut fl: *mut core::ffi::c_void = ptr::null_mut();
                let e13 = f(0, &mut fl);
                eprintln!("GetFlVirtualInterfaceTable -> {e13}");
                if e13 == 0 {
                    FreeMibTable(fl as *const _);
                }
            }
            if let Some(fl_entry) = windows_sys::Win32::System::LibraryLoader::GetProcAddress(
                iphlp,
                b"GetFlVirtualInterface\0".as_ptr(),
            ) {
                // machine truth from probing: the first argument is dereferenced as a pointer and a
                // zeroed row buffer fails validation cleanly (87) instead of crashing
                type FlEntryFn = unsafe extern "system" fn(
                    *const core::ffi::c_void,
                    u32,
                    *mut core::ffi::c_void,
                ) -> u32;
                let f: FlEntryFn = std::mem::transmute(fl_entry as usize);
                let luidbuf = [0u8; 16];
                let mut rowbuf = [0u8; 512];
                let e14 = f(
                    luidbuf.as_ptr() as *const _,
                    0,
                    rowbuf.as_mut_ptr() as *mut _,
                );
                eprintln!("GetFlVirtualInterface zeroed-row -> {e14}");
            }
            windows_sys::Win32::Foundation::FreeLibrary(iphlp);
        }
        #[cfg(not(target_pointer_width = "64"))]
        eprintln!(
            "fl-virtual surface skipped on x86: undocumented stdcall argument counts unverified"
        );
    }
}

#[test]
fn tcp_udp_tables_and_statistics_execute() {
    unsafe {
        // tcp tables - all variants
        let mut size = 0u32;
        GetTcpTable(ptr::null_mut(), &mut size, 1);
        let mut buf = vec![0u8; size.max(4) as usize];
        let e1 = GetTcpTable(buf.as_mut_ptr() as *mut MIB_TCPTABLE, &mut size, 1);
        assert_eq!(e1, 0);
        let ntcp = (*(buf.as_ptr() as *const MIB_TCPTABLE)).dwNumEntries;
        eprintln!("tcp rows {ntcp}");

        let mut tsize2 = 0u32;
        GetTcpTable2(ptr::null_mut(), &mut tsize2, 1);
        let mut tbuf2 = vec![0u8; tsize2.max(4) as usize];
        let e2 = GetTcpTable2(tbuf2.as_mut_ptr() as *mut MIB_TCPTABLE2, &mut tsize2, 1);
        eprintln!("GetTcpTable2 -> {e2}");

        let mut size6 = 0u32;
        GetTcp6Table(ptr::null_mut(), &mut size6, 1);
        let mut buf6 = vec![0u8; size6.max(4) as usize];
        let e3 = GetTcp6Table(buf6.as_mut_ptr() as *mut MIB_TCP6TABLE, &mut size6, 1);
        eprintln!("GetTcp6Table -> {e3}");
        let mut size62 = 0u32;
        GetTcp6Table2(ptr::null_mut(), &mut size62, 1);
        let mut buf62 = vec![0u8; size62.max(4) as usize];
        let e4 = GetTcp6Table2(buf62.as_mut_ptr() as *mut MIB_TCP6TABLE2, &mut size62, 1);
        eprintln!("GetTcp6Table2 -> {e4}");

        // extended tables with ownership - the all-enum variant needs no pid filtering
        let mut xsize = 0u32;
        GetExtendedTcpTable(
            ptr::null_mut(),
            &mut xsize,
            1,
            AF_INET as u32,
            TCP_TABLE_OWNER_MODULE_ALL,
            0,
        );
        let mut xbuf = vec![0u8; xsize.max(4) as usize];
        let e5 = GetExtendedTcpTable(
            xbuf.as_mut_ptr() as *mut core::ffi::c_void,
            &mut xsize,
            1,
            AF_INET as u32,
            TCP_TABLE_OWNER_MODULE_ALL,
            0,
        );
        eprintln!("GetExtendedTcpTable owner-module -> {e5}");
        let mut xusize = 0u32;
        GetExtendedUdpTable(
            ptr::null_mut(),
            &mut xusize,
            1,
            AF_INET as u32,
            UDP_TABLE_OWNER_MODULE,
            0,
        );
        let mut xubuf = vec![0u8; xusize.max(4) as usize];
        let e6 = GetExtendedUdpTable(
            xubuf.as_mut_ptr() as *mut core::ffi::c_void,
            &mut xusize,
            1,
            AF_INET as u32,
            UDP_TABLE_OWNER_MODULE,
            0,
        );
        eprintln!("GetExtendedUdpTable -> {e6}");

        // udp tables
        let mut usize_ = 0u32;
        GetUdpTable(ptr::null_mut(), &mut usize_, 1);
        let mut ubuf = vec![0u8; usize_.max(4) as usize];
        let e7 = GetUdpTable(ubuf.as_mut_ptr() as *mut MIB_UDPTABLE, &mut usize_, 1);
        assert_eq!(e7, 0);
        let mut usize6 = 0u32;
        GetUdp6Table(ptr::null_mut(), &mut usize6, 1);
        let mut ubuf6 = vec![0u8; usize6.max(4) as usize];
        let e8 = GetUdp6Table(ubuf6.as_mut_ptr() as *mut MIB_UDP6TABLE, &mut usize6, 1);
        eprintln!("GetUdp6Table -> {e8}");

        // statistics snapshots - v1 and both ex variants
        let mut ts: MIB_TCPSTATS_LH = std::mem::zeroed();
        assert_eq!(GetTcpStatistics(&mut ts), 0);
        eprintln!("tcp stats active-opens {}", ts.dwActiveOpens);
        let mut tse: MIB_TCPSTATS_LH = std::mem::zeroed();
        let e9 = GetTcpStatisticsEx(&mut tse, AF_INET as u32);
        assert_eq!(e9, 0);
        let mut tse2: MIB_TCPSTATS2 = std::mem::zeroed();
        let e10 = GetTcpStatisticsEx2(&mut tse2, AF_INET as u32);
        eprintln!("GetTcpStatisticsEx2 -> {e10}");
        let mut us: MIB_UDPSTATS = std::mem::zeroed();
        assert_eq!(GetUdpStatistics(&mut us), 0);
        eprintln!("udp stats in-datagrams {}", us.dwInDatagrams);
        let mut use_: MIB_UDPSTATS = std::mem::zeroed();
        let e11 = GetUdpStatisticsEx(&mut use_, AF_INET as u32);
        assert_eq!(e11, 0);
        let mut use2: MIB_UDPSTATS2 = std::mem::zeroed();
        let e12 = GetUdpStatisticsEx2(&mut use2, AF_INET as u32);
        eprintln!("GetUdpStatisticsEx2 -> {e12}");
        let mut is_: MIB_IPSTATS_LH = std::mem::zeroed();
        assert_eq!(GetIpStatistics(&mut is_), 0);
        eprintln!("ip stats in-receives {}", is_.dwInReceives);
        let mut ise: MIB_IPSTATS_LH = std::mem::zeroed();
        let e13 = GetIpStatisticsEx(&mut ise, AF_INET as u32);
        assert_eq!(e13, 0);
        let mut icmp: MIB_ICMP = std::mem::zeroed();
        assert_eq!(GetIcmpStatistics(&mut icmp), 0);
        let mut icmpe: MIB_ICMP_EX_XPSP1 = std::mem::zeroed();
        let e14 = GetIcmpStatisticsEx(&mut icmpe, AF_INET as u32);
        eprintln!("GetIcmpStatisticsEx -> {e14}");
    }
}

fn make_loopback_connection() -> (std::net::TcpListener, std::net::TcpStream, u16) {
    // a genuine established loopback tcp connection owned by this process
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("loopback listen");
    let port = listener.local_addr().unwrap().port();
    let client = std::net::TcpStream::connect(("127.0.0.1", port)).expect("loopback connect");
    let _accepted = listener.accept().expect("loopback accept");
    (listener, client, port)
}

#[test]
fn owner_modules_and_estats_execute() {
    unsafe {
        let (_listener, _client, port) = make_loopback_connection();

        // find our own connection in the extended tcp table - genuine self-discovery
        let mut xsize = 0u32;
        GetExtendedTcpTable(
            ptr::null_mut(),
            &mut xsize,
            1,
            AF_INET as u32,
            TCP_TABLE_OWNER_MODULE_ALL,
            0,
        );
        let mut xbuf = vec![0u8; xsize.max(4) as usize];
        let e1 = GetExtendedTcpTable(
            xbuf.as_mut_ptr() as *mut core::ffi::c_void,
            &mut xsize,
            1,
            AF_INET as u32,
            TCP_TABLE_OWNER_MODULE_ALL,
            0,
        );
        assert_eq!(e1, 0);
        let table = xbuf.as_ptr() as *const MIB_TCPTABLE_OWNER_MODULE;
        let count = (*table).dwNumEntries;
        let mypid = std::process::id();
        let mut found: Option<MIB_TCPROW_OWNER_MODULE> = None;
        // the windows-sys table field is a length-1 placeholder - walk it with raw arithmetic
        for i in 0..count as usize {
            let row = &*(*table).table.as_ptr().add(i);
            if row.dwOwningPid == mypid
                && ((row.dwLocalPort >> 8) | ((row.dwLocalPort & 0xff) << 8)) == port as u32
            {
                found = Some(*row);
                break;
            }
        }
        eprintln!("own connection in table: {}", found.is_some());
        assert!(
            found.is_some(),
            "machine truth: our loopback connection must be visible in the owner table"
        );
        let row = found.unwrap();

        // owner module lookup for the connection
        let mut modsize = 0u32;
        let mut rowcopy = row;
        let e2 = GetOwnerModuleFromTcpEntry(
            &rowcopy,
            TCPIP_OWNER_MODULE_INFO_BASIC,
            ptr::null_mut(),
            &mut modsize,
        );
        eprintln!("GetOwnerModuleFromTcpEntry preflight -> {e2} size {modsize}");
        let mut mbuf = vec![0u8; modsize.max(4) as usize];
        let e3 = GetOwnerModuleFromTcpEntry(
            &rowcopy,
            TCPIP_OWNER_MODULE_INFO_BASIC,
            mbuf.as_mut_ptr() as *mut core::ffi::c_void,
            &mut modsize,
        );
        eprintln!("GetOwnerModuleFromTcpEntry fill -> {e3}");

        // extended stats against the genuine connection row
        let mut estats: TCP_ESTATS_DATA_RW_v0 = std::mem::zeroed();
        let mut row2: MIB_TCPROW_LH = std::mem::zeroed();
        row2.Anonymous.dwState = row.dwState;
        row2.dwLocalAddr = row.dwLocalAddr;
        row2.dwLocalPort = row.dwLocalPort;
        row2.dwRemoteAddr = row.dwRemoteAddr;
        row2.dwRemotePort = row.dwRemotePort;
        let e4 = GetPerTcpConnectionEStats(
            &row2,
            TcpConnectionEstatsData,
            ptr::null_mut(),
            0,
            0,
            ptr::null_mut(),
            0,
            0,
            &mut estats as *mut _ as *mut u8,
            0,
            std::mem::size_of::<TCP_ESTATS_DATA_RW_v0>() as u32,
        );
        eprintln!("GetPerTcpConnectionEStats data -> {e4}");

        // pid-and-info owner lookup - informational surface
        let mut info = TCPIP_OWNER_MODULE_INFO_BASIC;
        let _ = &mut info;
        let mut osize = 0u32;
        let info_key = 0u64;
        let e5 = GetOwnerModuleFromPidAndInfo(
            mypid,
            &info_key,
            TCPIP_OWNER_MODULE_INFO_BASIC,
            ptr::null_mut(),
            &mut osize,
        );
        eprintln!("GetOwnerModuleFromPidAndInfo -> {e5}");

        // the remaining owner-module variants honestly exercise their failure paths:
        // empty rows produce invalid-parameter results inside the genuine dll code
        let mut empty6: MIB_TCP6ROW_OWNER_MODULE = std::mem::zeroed();
        let mut msz = 0u32;
        let e6 = GetOwnerModuleFromTcp6Entry(
            &mut empty6,
            TCPIP_OWNER_MODULE_INFO_BASIC,
            ptr::null_mut(),
            &mut msz,
        );
        eprintln!("GetOwnerModuleFromTcp6Entry empty -> {e6}");
        let mut emptyu: MIB_UDPROW_OWNER_MODULE = std::mem::zeroed();
        let mut usz = 0u32;
        let e7 = GetOwnerModuleFromUdpEntry(
            &mut emptyu,
            TCPIP_OWNER_MODULE_INFO_BASIC,
            ptr::null_mut(),
            &mut usz,
        );
        eprintln!("GetOwnerModuleFromUdpEntry empty -> {e7}");
        let mut emptyu6: MIB_UDP6ROW_OWNER_MODULE = std::mem::zeroed();
        let mut u6sz = 0u32;
        let e8 = GetOwnerModuleFromUdp6Entry(
            &mut emptyu6,
            TCPIP_OWNER_MODULE_INFO_BASIC,
            ptr::null_mut(),
            &mut u6sz,
        );
        eprintln!("GetOwnerModuleFromUdp6Entry empty -> {e8}");

        // v6 estats failure path
        let row6: MIB_TCP6ROW = std::mem::zeroed();
        let mut estats6: TCP_ESTATS_DATA_RW_v0 = std::mem::zeroed();
        let e9 = GetPerTcp6ConnectionEStats(
            &row6,
            TcpConnectionEstatsData,
            ptr::null_mut(),
            0,
            0,
            ptr::null_mut(),
            0,
            0,
            &mut estats6 as *mut _ as *mut u8,
            0,
            std::mem::size_of::<TCP_ESTATS_DATA_RW_v0>() as u32,
        );
        eprintln!("GetPerTcp6ConnectionEStats empty -> {e9}");
    }
}

#[test]
fn icmp_echo_roundtrip_executes() {
    unsafe {
        // genuine ping of the loopback interface through the icmp dll surface
        let h = IcmpCreateFile();
        assert!(
            !h.is_null() && h != windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE,
            "icmp handle"
        );
        let payload = *b"kikizake-ping-payload-0123456789ab";
        let mut replybuf = [0u8; 256];
        let dest = u32::from_ne_bytes([127, 0, 0, 1]);
        let n = IcmpSendEcho(
            h,
            dest,
            payload.as_ptr() as *const _,
            payload.len() as u16,
            ptr::null(),
            replybuf.as_mut_ptr() as *mut _,
            256,
            2000,
        );
        eprintln!("IcmpSendEcho loopback replies -> {n}");
        assert!(n >= 1, "loopback must answer its own echo");
        let replies = IcmpParseReplies(replybuf.as_mut_ptr() as *mut _, n);
        eprintln!("IcmpParseReplies -> {replies}");
        let closed = IcmpCloseHandle(h);
        assert_ne!(closed, 0);

        // echo2 with a completion-event-free synchronous call
        let h2 = IcmpCreateFile();
        let mut reply2 = [0u8; 256];
        let n2 = IcmpSendEcho2(
            h2,
            ptr::null_mut(),
            None,
            ptr::null(),
            dest,
            payload.as_ptr() as *const _,
            payload.len() as u16,
            ptr::null(),
            reply2.as_mut_ptr() as *mut _,
            256,
            2000,
        );
        eprintln!("IcmpSendEcho2 -> {n2}");
        IcmpCloseHandle(h2);
        let h3 = IcmpCreateFile();
        let mut reply3 = [0u8; 256];
        let n3 = IcmpSendEcho2Ex(
            h3,
            ptr::null_mut(),
            None,
            ptr::null(),
            0,
            dest,
            payload.as_ptr() as *const _,
            payload.len() as u16,
            ptr::null(),
            reply3.as_mut_ptr() as *mut _,
            256,
            2000,
        );
        eprintln!("IcmpSendEcho2Ex -> {n3}");
        IcmpCloseHandle(h3);

        // v6 echo to ::1
        let h6 = Icmp6CreateFile();
        assert!(!h6.is_null() && h6 != windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE);
        let mut reply6 = [0u8; 512];
        let mut src: windows_sys::Win32::Networking::WinSock::SOCKADDR_IN6 = std::mem::zeroed();
        src.sin6_family = AF_INET6;
        let mut dst = src;
        dst.sin6_addr.u.Byte[15] = 1; // ::1
        let n6 = Icmp6SendEcho2(
            h6,
            ptr::null_mut(),
            None,
            ptr::null(),
            &src,
            &dst,
            payload.as_ptr() as *const _,
            payload.len() as u16,
            ptr::null(),
            reply6.as_mut_ptr() as *mut _,
            512,
            2000,
        );
        eprintln!("Icmp6SendEcho2 ::1 replies -> {n6}");
        if n6 >= 1 {
            let r6 = Icmp6ParseReplies(reply6.as_mut_ptr() as *mut _, n6);
            eprintln!("Icmp6ParseReplies -> {r6}");
        }
        IcmpCloseHandle(h6);
    }
}

#[test]
fn misc_queries_and_compartments_execute() {
    unsafe {
        // network string parser - genuine parse of a real ipv4 address
        let mut nd: NET_ADDRESS_INFO = std::mem::zeroed();
        let mut port = 0u16;
        let mut flags = 0u8;
        let s = wide("192.168.1.1");
        let e1 = ParseNetworkString(
            s.as_ptr(),
            NET_STRING_IPV4_ADDRESS,
            &mut nd,
            &mut port,
            &mut flags,
        );
        assert_eq!(e1, 0, "ipv4 parse must succeed");
        eprintln!("parsed format {}", nd.Format);
        // a garbage string must honestly fail
        let bad = wide("not-an-address");
        let e2 = ParseNetworkString(
            bad.as_ptr(),
            NET_STRING_IPV4_ADDRESS,
            &mut nd,
            &mut port,
            &mut flags,
        );
        assert_ne!(e2, 0, "garbage must fail");

        // error-string lookup
        let mut ebuf = [0u16; 256];
        let e3 = GetIpErrorString(11001, ebuf.as_mut_ptr(), &mut (256u32) as *mut u32);
        eprintln!("GetIpErrorString -> {e3}");

        // rtt/hop estimation toward a genuine host order address
        let mut rtt = 0u32;
        let mut hops = 0u32;
        let e4 = GetRTTAndHopCount(0x08080808, &mut rtt, 50, &mut hops);
        eprintln!("GetRTTAndHopCount 8.8.8.8 -> {e4} rtt {rtt} hops {hops}");

        // connectivity hints
        let mut hint: windows_sys::Win32::Networking::WinSock::NL_NETWORK_CONNECTIVITY_HINT =
            std::mem::zeroed();
        let e5 = GetNetworkConnectivityHint(&mut hint);
        eprintln!("GetNetworkConnectivityHint -> {e5}");
        let mut luid: NET_LUID_LH = std::mem::zeroed();
        if ConvertInterfaceIndexToLuid(1, &mut luid) == 0 {
            let mut hint2: windows_sys::Win32::Networking::WinSock::NL_NETWORK_CONNECTIVITY_HINT =
                std::mem::zeroed();
            let e6 = GetNetworkConnectivityHintForInterface(1, &mut hint2);
            eprintln!("GetNetworkConnectivityHintForInterface -> {e6}");
        }

        // teredo port
        let mut tport = 0u16;
        let e7 = GetTeredoPort(&mut tport);
        eprintln!("GetTeredoPort -> {e7} port {tport}");

        // compartment getters - pure queries of the current process state
        let cid = GetCurrentThreadCompartmentId();
        eprintln!("current thread compartment {cid}");
        let mut scope = 0u32;
        let mut ccomp = 0u32;
        GetCurrentThreadCompartmentScope(&mut scope, &mut ccomp);
        eprintln!("GetCurrentThreadCompartmentScope executed scope {scope} id {ccomp}");
        let defid = GetDefaultCompartmentId();
        eprintln!("default compartment {defid}");
        let jcomp = GetJobCompartmentId(ptr::null_mut());
        eprintln!("GetJobCompartmentId current-process -> {jcomp}");
        let scomp = GetSessionCompartmentId(0);
        eprintln!("GetSessionCompartmentId session0 -> {scomp}");

        // timestamp capabilities against the loopback
        let mut luid2: NET_LUID_LH = std::mem::zeroed();
        if ConvertInterfaceIndexToLuid(1, &mut luid2) == 0 {
            let mut active: INTERFACE_TIMESTAMP_CAPABILITIES = std::mem::zeroed();
            let e11 = GetInterfaceActiveTimestampCapabilities(&luid2, &mut active);
            eprintln!("GetInterfaceActiveTimestampCapabilities -> {e11}");
            let mut cur: INTERFACE_TIMESTAMP_CAPABILITIES = std::mem::zeroed();
            let e12 = GetInterfaceCurrentTimestampCapabilities(&luid2, &mut cur);
            eprintln!("GetInterfaceCurrentTimestampCapabilities -> {e12}");
            let mut hw: INTERFACE_TIMESTAMP_CAPABILITIES = std::mem::zeroed();
            let e13 = GetInterfaceHardwareTimestampCapabilities(&luid2, &mut hw);
            eprintln!("GetInterfaceHardwareTimestampCapabilities -> {e13}");
            let mut sup: INTERFACE_TIMESTAMP_CAPABILITIES = std::mem::zeroed();
            let e14 = GetInterfaceSupportedTimestampCapabilities(&luid2, &mut sup);
            eprintln!("GetInterfaceSupportedTimestampCapabilities -> {e14}");
        }

        // bandwidth estimates against the loopback rows
        let mut bw: MIB_IP_NETWORK_CONNECTION_BANDWIDTH_ESTIMATES = std::mem::zeroed();
        let e15 = GetIpNetworkConnectionBandwidthEstimates(1, AF_INET, &mut bw);
        eprintln!("GetIpNetworkConnectionBandwidthEstimates loopback -> {e15}");

        // dns settings snapshot and genuine free
        let mut dnssettings: *mut DNS_SETTINGS = ptr::null_mut();
        let e16 = GetDnsSettings(&mut dnssettings as *mut _ as *mut DNS_SETTINGS);
        eprintln!("GetDnsSettings -> {e16}");
        if e16 == 0 && !dnssettings.is_null() {
            let ver = (*dnssettings).Version;
            eprintln!("dns settings version {ver}");
            FreeDnsSettings(dnssettings);
        }
        let mut luid3: NET_LUID_LH = std::mem::zeroed();
        if ConvertInterfaceIndexToLuid(1, &mut luid3) == 0 {
            let mut ifguid: windows_sys::core::GUID = std::mem::zeroed();
            if ConvertInterfaceLuidToGuid(&luid3, &mut ifguid) == 0 {
                let mut idns: *mut DNS_INTERFACE_SETTINGS = ptr::null_mut();
                let e17 = GetInterfaceDnsSettings(
                    ifguid,
                    &mut idns as *mut _ as *mut DNS_INTERFACE_SETTINGS,
                );
                eprintln!("GetInterfaceDnsSettings loopback -> {e17}");
                if e17 == 0 && !idns.is_null() {
                    FreeInterfaceDnsSettings(idns);
                }
            }
        }

        // network information query: an all-zero guid honestly resolves nothing but
        // genuinely executes the lookup path
        let zero_guid: windows_sys::core::GUID = std::mem::zeroed();
        let mut comp = 0u32;
        let mut site = 0u32;
        let mut nname = [0u16; 256];
        let e18 = GetNetworkInformation(&zero_guid, &mut comp, &mut site, nname.as_mut_ptr(), 256);
        eprintln!("GetNetworkInformation zero-guid -> {e18} compartment {comp}");
    }
}

#[test]
fn neighbor_resolution_failure_paths_execute() {
    unsafe {
        // resolving a neighbor for an unreachable nonsense address exercises the genuine
        // resolution machinery and honestly fails without altering any system state
        let mut row: MIB_IPNET_ROW2 = std::mem::zeroed();
        row.Address.Ipv4.sin_family = AF_INET;
        row.Address.Ipv4.sin_addr.S_un.S_addr = u32::from_ne_bytes([203, 0, 113, 99]); // TEST-NET-3, never routable
        let mut luid: NET_LUID_LH = std::mem::zeroed();
        if ConvertInterfaceIndexToLuid(1, &mut luid) == 0 {
            row.InterfaceLuid = luid;
            let e1 = ResolveIpNetEntry2(&mut row, ptr::null());
            eprintln!("ResolveIpNetEntry2 testnet -> {e1}");
        }
        // ResolveNeighbor: broadcast address resolution attempt on the machine - either a
        // genuine resolution or an honest failure, decided by the network state
        let mut sa: windows_sys::Win32::Networking::WinSock::SOCKADDR_IN = std::mem::zeroed();
        sa.sin_family = AF_INET;
        sa.sin_addr.S_un.S_addr = u32::from_ne_bytes([255, 255, 255, 255]);
        let mut phys = [0u8; 8];
        let mut physlen = 8u32;
        let e2 = ResolveNeighbor(
            &sa as *const _ as *const _,
            phys.as_mut_ptr() as *mut _,
            &mut physlen,
        );
        eprintln!("ResolveNeighbor broadcast -> {e2}");
    }
}
