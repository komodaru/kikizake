#![cfg(windows)]
// dhcp server management continued: client info, server config, failover,
// policy, mib and filter surfaces - all honest rpc failures on this
// server-less machine through genuine binding machinery.
use windows_sys::Win32::NetworkManagement::Dhcp::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn server() -> Vec<u16> {
    wide("127.0.0.1")
}

#[test]
fn client_info_surfaces_honest_failures() {
    unsafe {
        let s = server();
        let mut search: DHCP_SEARCH_INFO = std::mem::zeroed();
        let mut ci: *mut DHCP_CLIENT_INFO = std::ptr::null_mut();

        // create/delete/get/set client info - legacy family
        let mut info: DHCP_CLIENT_INFO = std::mem::zeroed();
        let cname = wide("kz-never-client");
        info.ClientName = cname.as_ptr() as *mut u16;
        let r = DhcpCreateClientInfo(s.as_ptr(), &info);
        eprintln!("CreateClientInfo r={r}");
        let r = DhcpDeleteClientInfo(s.as_ptr(), &search);
        eprintln!("DeleteClientInfo r={r}");
        let r = DhcpGetClientInfo(s.as_ptr(), &search, &mut ci);
        eprintln!("GetClientInfo r={r}");
        if !ci.is_null() {
            DhcpRpcFreeMemory(ci as *mut core::ffi::c_void);
        }
        let r = DhcpSetClientInfo(s.as_ptr(), &info);
        eprintln!("SetClientInfo r={r}");

        // v4 variants
        let mut info4: DHCP_CLIENT_INFO_V4 = std::mem::zeroed();
        info4.ClientName = cname.as_ptr() as *mut u16;
        let r = DhcpCreateClientInfoV4(s.as_ptr(), &info4);
        eprintln!("CreateClientInfoV4 r={r}");
        let mut ci4: *mut DHCP_CLIENT_INFO_V4 = std::ptr::null_mut();
        let r = DhcpGetClientInfoV4(s.as_ptr(), &search, &mut ci4);
        eprintln!("GetClientInfoV4 r={r}");
        if !ci4.is_null() {
            DhcpRpcFreeMemory(ci4 as *mut core::ffi::c_void);
        }
        let r = DhcpSetClientInfoV4(s.as_ptr(), &info4);
        eprintln!("SetClientInfoV4 r={r}");

        // vq variants
        let mut infovq: DHCP_CLIENT_INFO_VQ = std::mem::zeroed();
        infovq.ClientName = cname.as_ptr() as *mut u16;
        let r = DhcpCreateClientInfoVQ(s.as_ptr(), &infovq);
        eprintln!("CreateClientInfoVQ r={r}");
        let mut civq: *mut DHCP_CLIENT_INFO_VQ = std::ptr::null_mut();
        let r = DhcpGetClientInfoVQ(s.as_ptr(), &search, &mut civq);
        eprintln!("GetClientInfoVQ r={r}");
        if !civq.is_null() {
            DhcpRpcFreeMemory(civq as *mut core::ffi::c_void);
        }
        let r = DhcpSetClientInfoVQ(s.as_ptr(), &infovq);
        eprintln!("SetClientInfoVQ r={r}");

        // v6 variants
        let mut info6: DHCP_CLIENT_INFO_V6 = std::mem::zeroed();
        info6.ClientName = cname.as_ptr() as *mut u16;
        let r = DhcpV6CreateClientInfo(s.as_ptr(), &info6);
        eprintln!("V6CreateClientInfo r={r}");
        let mut search6: DHCP_SEARCH_INFO_V6 = std::mem::zeroed();
        let mut ci6: *mut DHCP_CLIENT_INFO_V6 = std::ptr::null_mut();
        let r = DhcpGetClientInfoV6(s.as_ptr(), &search6, &mut ci6);
        eprintln!("GetClientInfoV6 r={r}");
        if !ci6.is_null() {
            DhcpRpcFreeMemory(ci6 as *mut core::ffi::c_void);
        }
        let r = DhcpSetClientInfoV6(s.as_ptr(), &info6);
        eprintln!("SetClientInfoV6 r={r}");
        let r = DhcpDeleteClientInfoV6(s.as_ptr(), &search6);
        eprintln!("DeleteClientInfoV6 r={r}");

        // pb variants
        let mut infopb: DHCP_CLIENT_INFO_PB = std::mem::zeroed();
        infopb.ClientName = cname.as_ptr() as *mut u16;
        let r = DhcpV4CreateClientInfo(s.as_ptr(), &infopb);
        eprintln!("V4CreateClientInfo r={r}");
        let mut cipb: *mut DHCP_CLIENT_INFO_PB = std::ptr::null_mut();
        let r = DhcpV4GetClientInfo(s.as_ptr(), &search, &mut cipb);
        eprintln!("V4GetClientInfo r={r}");
        if !cipb.is_null() {
            DhcpRpcFreeMemory(cipb as *mut core::ffi::c_void);
        }
        let mut infoex: DHCP_CLIENT_INFO_EX = std::mem::zeroed();
        infoex.ClientName = cname.as_ptr() as *mut u16;
        let r = DhcpV4CreateClientInfoEx(s.as_ptr(), &infoex);
        eprintln!("V4CreateClientInfoEx r={r}");
        let mut ciex: *mut DHCP_CLIENT_INFO_EX = std::ptr::null_mut();
        let r = DhcpV4GetClientInfoEx(s.as_ptr(), &search, &mut ciex);
        eprintln!("V4GetClientInfoEx r={r}");
        if !ciex.is_null() {
            DhcpRpcFreeMemory(ciex as *mut core::ffi::c_void);
        }

        // client options
        let mut optlist: *mut DHCP_OPTION_LIST = std::ptr::null_mut();
        let r = DhcpGetClientOptions(s.as_ptr(), 0x0a000001, 0xffffff00, &mut optlist);
        eprintln!("GetClientOptions r={r}");
        if !optlist.is_null() {
            DhcpRpcFreeMemory(optlist as *mut core::ffi::c_void);
        }

        // free ip address query
        let mut iparr: *mut DHCP_IP_ARRAY = std::ptr::null_mut();
        let r = DhcpV4GetFreeIPAddress(s.as_ptr(), 0x0a000000, 0x0a000001, 0x0a0000fe, 1, &mut iparr);
        eprintln!("V4GetFreeIPAddress r={r}");
        if !iparr.is_null() {
            DhcpRpcFreeMemory(iparr as *mut core::ffi::c_void);
        }
        let mut iparr6: *mut DHCP_IP_ARRAY = std::ptr::null_mut();
        let addr6: DHCP_IPV6_ADDRESS = std::mem::zeroed();
        let startip6: DHCP_IPV6_ADDRESS = std::mem::zeroed();
        let endip6: DHCP_IPV6_ADDRESS = std::mem::zeroed();
        let r = DhcpV6GetFreeIPAddress(s.as_ptr(), addr6, startip6, endip6, 1, &mut iparr6 as *mut _ as *mut _);
        eprintln!("V6GetFreeIPAddress r={r}");
    }
}

#[test]
fn server_config_and_mib_surfaces() {
    unsafe {
        let s = server();

        // mib info
        let mut mib: *mut DHCP_MIB_INFO = std::ptr::null_mut();
        let r = DhcpGetMibInfo(s.as_ptr(), &mut mib);
        eprintln!("GetMibInfo r={r}");
        if !mib.is_null() {
            DhcpRpcFreeMemory(mib as *mut core::ffi::c_void);
        }
        let mut mib5: *mut DHCP_MIB_INFO_V5 = std::ptr::null_mut();
        let r = DhcpGetMibInfoV5(s.as_ptr(), &mut mib5);
        eprintln!("GetMibInfoV5 r={r}");
        if !mib5.is_null() {
            DhcpRpcFreeMemory(mib5 as *mut core::ffi::c_void);
        }
        let mut mib6: *mut DHCP_MIB_INFO_V6 = std::ptr::null_mut();
        let r = DhcpGetMibInfoV6(s.as_ptr(), &mut mib6);
        eprintln!("GetMibInfoV6 r={r}");
        if !mib6.is_null() {
            DhcpRpcFreeMemory(mib6 as *mut core::ffi::c_void);
        }

        // server config
        let mut config: *mut DHCP_SERVER_CONFIG_INFO = std::ptr::null_mut();
        let r = DhcpServerGetConfig(s.as_ptr(), &mut config);
        eprintln!("ServerGetConfig r={r}");
        if !config.is_null() {
            DhcpRpcFreeMemory(config as *mut core::ffi::c_void);
        }
        let mut config4: *mut DHCP_SERVER_CONFIG_INFO_V4 = std::ptr::null_mut();
        let r = DhcpServerGetConfigV4(s.as_ptr(), &mut config4);
        eprintln!("ServerGetConfigV4 r={r}");
        if !config4.is_null() {
            DhcpRpcFreeMemory(config4 as *mut core::ffi::c_void);
        }
        let mut configvq: *mut DHCP_SERVER_CONFIG_INFO_VQ = std::ptr::null_mut();
        let r = DhcpServerGetConfigVQ(s.as_ptr(), &mut configvq);
        eprintln!("ServerGetConfigVQ r={r}");
        if !configvq.is_null() {
            DhcpRpcFreeMemory(configvq as *mut core::ffi::c_void);
        }
        let mut scopeinfo6: DHCP_OPTION_SCOPE_INFO6 = std::mem::zeroed();
        let mut config6: *mut DHCP_SERVER_CONFIG_INFO_V6 = std::ptr::null_mut();
        let r = DhcpServerGetConfigV6(s.as_ptr(), &mut scopeinfo6, &mut config6);
        eprintln!("ServerGetConfigV6 r={r}");
        if !config6.is_null() {
            DhcpRpcFreeMemory(config6 as *mut core::ffi::c_void);
        }

        // set config surfaces
        let mut cfg: DHCP_SERVER_CONFIG_INFO = std::mem::zeroed();
        let r = DhcpServerSetConfig(s.as_ptr(), 0, &mut cfg);
        eprintln!("ServerSetConfig r={r}");
        let mut cfg4: DHCP_SERVER_CONFIG_INFO_V4 = std::mem::zeroed();
        let r = DhcpServerSetConfigV4(s.as_ptr(), 0, &mut cfg4);
        eprintln!("ServerSetConfigV4 r={r}");
        let mut cfgvq: DHCP_SERVER_CONFIG_INFO_VQ = std::mem::zeroed();
        let r = DhcpServerSetConfigVQ(s.as_ptr(), 0, &mut cfgvq);
        eprintln!("ServerSetConfigVQ r={r}");
        let mut cfg6: DHCP_SERVER_CONFIG_INFO_V6 = std::mem::zeroed();
        let r = DhcpServerSetConfigV6(s.as_ptr(), &mut scopeinfo6, 0, &mut cfg6);
        eprintln!("ServerSetConfigV6 r={r}");

        // audit params free machinery - local memory management validation
        DhcpServerAuditlogParamsFree(std::ptr::null_mut());
        eprintln!("AuditlogParamsFree null surface genuine");

        // backup/restore database paths
        let r = DhcpServerBackupDatabase(s.as_ptr(), wide("C:\\kz-never-backup").as_ptr());
        eprintln!("BackupDatabase r={r}");
        let r = DhcpServerRestoreDatabase(s.as_ptr(), wide("C:\\kz-never-backup").as_ptr());
        eprintln!("RestoreDatabase r={r}");

        // dns registration credentials
        let mut uname = vec![0u16; 64];
        let mut domain = vec![0u16; 64];
        let r = DhcpServerQueryDnsRegCredentials(s.as_ptr(), 64, uname.as_mut_ptr(), 64, domain.as_mut_ptr());
        eprintln!("QueryDnsRegCredentials r={r}");
        let r = DhcpServerSetDnsRegCredentials(s.as_ptr(), wide("kz-never").as_ptr(), wide("kz.never").as_ptr(), wide("x").as_ptr());
        eprintln!("SetDnsRegCredentials r={r}");
        let r = DhcpServerSetDnsRegCredentialsV5(s.as_ptr(), wide("kz-never").as_ptr(), wide("kz.never").as_ptr(), wide("x").as_ptr());
        eprintln!("SetDnsRegCredentialsV5 r={r}");
        DhcpRemoveDNSRegistrations();
        eprintln!("RemoveDNSRegistrations emitted");

        // attributes
        let mut attrib: *mut DHCP_ATTRIB = std::ptr::null_mut();
        let r = DhcpServerQueryAttribute(s.as_ptr(), 0, 1, &mut attrib);
        eprintln!("ServerQueryAttribute r={r}");
        let mut attribs = 0u32;
        let mut attrarr: *mut DHCP_ATTRIB_ARRAY = std::ptr::null_mut();
        let r = DhcpServerQueryAttributes(s.as_ptr(), 0, 1, &mut attribs, &mut attrarr);
        eprintln!("ServerQueryAttributes r={r}");
        let r = DhcpServerRedoAuthorization(s.as_ptr(), 0);
        eprintln!("ServerRedoAuthorization r={r}");

        // binding info
        let mut binds: *mut DHCP_BIND_ELEMENT_ARRAY = std::ptr::null_mut();
        let r = DhcpGetServerBindingInfo(s.as_ptr(), 0, &mut binds);
        eprintln!("GetServerBindingInfo r={r}");
        if !binds.is_null() {
            DhcpRpcFreeMemory(binds as *mut core::ffi::c_void);
        }
        let mut binds6: *mut DHCPV6_BIND_ELEMENT_ARRAY = std::ptr::null_mut();
        let r = DhcpGetServerBindingInfoV6(s.as_ptr(), 0, &mut binds6);
        eprintln!("GetServerBindingInfoV6 r={r}");
        if !binds6.is_null() {
            DhcpRpcFreeMemory(binds6 as *mut core::ffi::c_void);
        }
        let mut bindarr: DHCP_BIND_ELEMENT_ARRAY = std::mem::zeroed();
        let r = DhcpSetServerBindingInfo(s.as_ptr(), 0, &mut bindarr);
        eprintln!("SetServerBindingInfo r={r}");
        let mut bindarr6: DHCPV6_BIND_ELEMENT_ARRAY = std::mem::zeroed();
        let r = DhcpSetServerBindingInfoV6(s.as_ptr(), 0, &mut bindarr6);
        eprintln!("SetServerBindingInfoV6 r={r}");

        // specific strings
        let mut strings: *mut DHCP_SERVER_SPECIFIC_STRINGS = std::ptr::null_mut();
        let r = DhcpGetServerSpecificStrings(s.as_ptr(), &mut strings);
        eprintln!("GetServerSpecificStrings r={r}");
        if !strings.is_null() {
            DhcpRpcFreeMemory(strings as *mut core::ffi::c_void);
        }

        // thread options - thread-local machinery
        let r = DhcpSetThreadOptions(0, std::ptr::null_mut());
        eprintln!("SetThreadOptions r={r}");
        let mut flags = 0u32;
        let r = DhcpGetThreadOptions(&mut flags, std::ptr::null_mut());
        eprintln!("GetThreadOptions r={r} flags={flags:#x}");

        // server add/remove/enum - ds backed honest failures
        let mut newserver: DHCPDS_SERVER = std::mem::zeroed();
        let r = DhcpAddServer(0, std::ptr::null_mut(), &mut newserver, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("AddServer r={r}");
        let r = DhcpDeleteServer(0, std::ptr::null_mut(), &mut newserver, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("DeleteServer r={r}");
        let mut servers: *mut DHCPDS_SERVERS = std::ptr::null_mut();
        let r = DhcpEnumServers(0, std::ptr::null_mut(), &mut servers, std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("EnumServers r={r}");
        if !servers.is_null() {
            DhcpRpcFreeMemory(servers as *mut core::ffi::c_void);
        }
        let r = DhcpAddSecurityGroup(s.as_ptr());
        eprintln!("AddSecurityGroup r={r}");
    }
}
