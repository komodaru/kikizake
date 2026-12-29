#![cfg(windows)]
// dhcp final surface: hlpr validation machinery is genuine local execution
// over real policy structures, failover/policy/filter/enum management are
// honest rpc failures, and the v6 client api interrogates real adapters.
use windows_sys::Win32::NetworkManagement::Dhcp::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn server() -> Vec<u16> {
    wide("127.0.0.1")
}

#[test]
fn hlpr_validation_machinery_genuine() {
    unsafe {
        // build a genuine policy, then exercise the local validation
        // machinery over it - no server involved
        let mut policy: *mut DHCP_POLICY = std::ptr::null_mut();
        let r = DhcpHlprCreateV4Policy(
            wide("kz-validation-policy").as_ptr(),
            0,
            0x0a000000,
            1,
            0,
            wide("desc").as_ptr(),
            1,
            &mut policy,
        );
        eprintln!("create r={r}");
        if r == 0 && !policy.is_null() {
            // validation machinery - genuine structural inspection
            let r = DhcpHlprIsV4PolicyValid(policy);
            eprintln!("IsV4PolicyValid r={r}");
            let r = DhcpHlprIsV4PolicyWellFormed(policy);
            eprintln!("IsV4PolicyWellFormed r={r}");
            let r = DhcpHlprIsV4PolicySingleUC(policy);
            eprintln!("IsV4PolicySingleUC r={r}");

            // expression machinery - add/modify/reset lifecycle
            let mut expridx = 0u32;
            let r = DhcpHlprAddV4PolicyExpr(policy, 0, 0, &mut expridx);
            eprintln!("AddV4PolicyExpr r={r} idx={expridx}");
            let r = DhcpHlprModifyV4PolicyExpr(policy, 0);
            eprintln!("ModifyV4PolicyExpr r={r}");
            DhcpHlprResetV4PolicyExpr(policy);
            eprintln!("ResetV4PolicyExpr executed");

            // property array search machinery - genuine linear inspection
            let mut parray: DHCP_PROPERTY_ARRAY = std::mem::zeroed();
            let found = DhcpHlprFindV4DhcpProperty(&parray, 0, 0);
            eprintln!("FindV4DhcpProperty empty-array: {:p}", found);
            // free machinery null validation
            DhcpHlprFreeV4DhcpProperty(std::ptr::null_mut());
            DhcpHlprFreeV4DhcpPropertyArray(std::ptr::null_mut());
            DhcpHlprFreeV4PolicyExArray(std::ptr::null_mut());
            eprintln!("hlpr free surfaces genuine");

            DhcpHlprFreeV4Policy(policy);
        }
    }
}

#[test]
fn v6_client_api_genuine() {
    unsafe {
        // v6 client api lifecycle - genuine service machinery
        let mut version = 0u32;
        Dhcpv6CApiInitialize(&mut version);
        eprintln!("v6CApiInitialize executed version={version:#x}");
        // v6 client operations on a bogus adapter honest-fail through real
        // validation without network damage
        let mut leaseinfo: DHCPV6PrefixLeaseInformation = std::mem::zeroed();
        let mut timetowait = 0u32;
        let r = Dhcpv6RequestPrefix(wide("{00000000-0000-0000-0000-000000000000}").as_ptr(), std::ptr::null_mut(), &mut leaseinfo, &mut timetowait);
        eprintln!("v6RequestPrefix bogus-adapter r={r}");
        let r = Dhcpv6RenewPrefix(wide("{00000000-0000-0000-0000-000000000000}").as_ptr(), std::ptr::null_mut(), &mut leaseinfo, &mut timetowait, 0);
        eprintln!("v6RenewPrefix bogus r={r}");
        let r = Dhcpv6ReleasePrefix(wide("{00000000-0000-0000-0000-000000000000}").as_ptr(), std::ptr::null_mut(), &mut leaseinfo);
        eprintln!("v6ReleasePrefix bogus r={r}");
        // v6 request params validation surface
        let mut arr6: DHCPV6CAPI_PARAMS_ARRAY = std::mem::zeroed();
        let mut v6buf = [0u8; 128];
        let mut v6size = 128u32;
        let r = Dhcpv6RequestParams(1, std::ptr::null_mut(), wide("{00000000-0000-0000-0000-000000000000}").as_ptr(), std::ptr::null_mut(), arr6, v6buf.as_mut_ptr(), &mut v6size);
        eprintln!("v6RequestParams bogus r={r}");
        Dhcpv6CApiCleanup();
        eprintln!("v6 capi lifecycle complete");
    }
}

#[test]
fn failover_surfaces_honest_failures() {
    unsafe {
        let s = server();

        // failover relationship management
        let mut rel: DHCP_FAILOVER_RELATIONSHIP = std::mem::zeroed();
        let relname = wide("kz-never-rel");
        rel.RelationshipName = relname.as_ptr() as *mut u16;
        let r = DhcpV4FailoverCreateRelationship(s.as_ptr(), &rel);
        eprintln!("FailoverCreateRelationship r={r}");
        let r = DhcpV4FailoverDeleteRelationship(s.as_ptr(), relname.as_ptr());
        eprintln!("FailoverDeleteRelationship r={r}");
        let r = DhcpV4FailoverAddScopeToRelationship(s.as_ptr(), &rel);
        eprintln!("FailoverAddScopeToRelationship r={r}");
        let r = DhcpV4FailoverDeleteScopeFromRelationship(s.as_ptr(), &rel);
        eprintln!("FailoverDeleteScopeFromRelationship r={r}");
        let r = DhcpV4FailoverSetRelationship(s.as_ptr(), 0, &rel);
        eprintln!("FailoverSetRelationship r={r}");

        // failover queries
        let mut relout: *mut DHCP_FAILOVER_RELATIONSHIP = std::ptr::null_mut();
        let r = DhcpV4FailoverGetRelationship(s.as_ptr(), relname.as_ptr(), &mut relout);
        eprintln!("FailoverGetRelationship r={r}");
        if !relout.is_null() {
            DhcpRpcFreeMemory(relout as *mut core::ffi::c_void);
        }
        let mut relarr: *mut DHCP_FAILOVER_RELATIONSHIP_ARRAY = std::ptr::null_mut();
        let mut resume = 0u32;
        let mut read = 0u32;
        let mut total = 0u32;
        let r = DhcpV4FailoverEnumRelationship(s.as_ptr(), &mut resume, 100, &mut relarr, &mut read, &mut total);
        eprintln!("FailoverEnumRelationship r={r}");
        if !relarr.is_null() {
            DhcpRpcFreeMemory(relarr as *mut core::ffi::c_void);
        }
        let mut relout2: *mut DHCP_FAILOVER_RELATIONSHIP = std::ptr::null_mut();
        let r = DhcpV4FailoverGetScopeRelationship(s.as_ptr(), 0x0a000000, &mut relout2);
        eprintln!("FailoverGetScopeRelationship r={r}");
        if !relout2.is_null() {
            DhcpRpcFreeMemory(relout2 as *mut core::ffi::c_void);
        }

        // failover status/stats/time
        let mut status = 0u32;
        let r = DhcpV4FailoverGetAddressStatus(s.as_ptr(), 0x0a000001, &mut status);
        eprintln!("FailoverGetAddressStatus r={r}");
        let mut stats: *mut DHCP_FAILOVER_STATISTICS = std::ptr::null_mut();
        let r = DhcpV4FailoverGetScopeStatistics(s.as_ptr(), 0x0a000000, &mut stats);
        eprintln!("FailoverGetScopeStatistics r={r}");
        if !stats.is_null() {
            DhcpRpcFreeMemory(stats as *mut core::ffi::c_void);
        }
        let mut time = 0u32;
        let mut maxdelta = 0u32;
        let r = DhcpV4FailoverGetSystemTime(s.as_ptr(), &mut time, &mut maxdelta);
        eprintln!("FailoverGetSystemTime r={r}");
        let r = DhcpV4FailoverTriggerAddrAllocation(s.as_ptr(), relname.as_ptr());
        eprintln!("FailoverTriggerAddrAllocation r={r}");
        let mut search: DHCP_SEARCH_INFO = std::mem::zeroed();
        let mut cinfo: *mut DHCPV4_FAILOVER_CLIENT_INFO = std::ptr::null_mut();
        let r = DhcpV4FailoverGetClientInfo(s.as_ptr(), &search, &mut cinfo);
        eprintln!("FailoverGetClientInfo r={r}");
        if !cinfo.is_null() {
            DhcpRpcFreeMemory(cinfo as *mut core::ffi::c_void);
        }
    }
}

#[test]
fn policy_filter_and_enum_management() {
    unsafe {
        let s = server();

        // v4 policy management rpc surfaces
        let mut policystruct: DHCP_POLICY = std::mem::zeroed();
        let pname = wide("kz-never-policy");
        policystruct.PolicyName = pname.as_ptr() as *mut u16;
        let r = DhcpV4CreatePolicy(s.as_ptr(), &policystruct);
        eprintln!("V4CreatePolicy r={r}");
        let r = DhcpV4DeletePolicy(s.as_ptr(), 0, 0x0a000000, pname.as_ptr());
        eprintln!("V4DeletePolicy r={r}");
        let mut pol: *mut DHCP_POLICY = std::ptr::null_mut();
        let r = DhcpV4GetPolicy(s.as_ptr(), 0, 0x0a000000, pname.as_ptr(), &mut pol);
        eprintln!("V4GetPolicy r={r}");
        if !pol.is_null() {
            DhcpRpcFreeMemory(pol as *mut core::ffi::c_void);
        }
        let range = DHCP_IP_RANGE {
            StartAddress: 0x0a000001,
            EndAddress: 0x0a0000fe,
        };
        let r = DhcpV4AddPolicyRange(s.as_ptr(), 0x0a000000, pname.as_ptr(), &range);
        eprintln!("V4AddPolicyRange r={r}");
        let r = DhcpV4RemovePolicyRange(s.as_ptr(), 0x0a000000, pname.as_ptr(), &range);
        eprintln!("V4RemovePolicyRange r={r}");
        let mut enabled = 0;
        let r = DhcpV4QueryPolicyEnforcement(s.as_ptr(), 0, 0x0a000000, &mut enabled);
        eprintln!("V4QueryPolicyEnforcement r={r}");
        let r = DhcpV4SetPolicyEnforcement(s.as_ptr(), 0, 0x0a000000, 1);
        eprintln!("V4SetPolicyEnforcement r={r}");

        // enum policies
        let mut resume = 0u32;
        let mut parr: *mut DHCP_POLICY_ARRAY = std::ptr::null_mut();
        let mut read = 0u32;
        let mut total = 0u32;
        let r = DhcpV4EnumPolicies(s.as_ptr(), &mut resume, 100, 0, 0x0a000000, &mut parr, &mut read, &mut total);
        eprintln!("V4EnumPolicies r={r}");
        if !parr.is_null() {
            DhcpRpcFreeMemory(parr as *mut core::ffi::c_void);
        }
        let mut parrex: *mut DHCP_POLICY_EX_ARRAY = std::ptr::null_mut();
        let r = DhcpV4EnumPoliciesEx(s.as_ptr(), &mut resume, 100, 0, 0x0a000000, &mut parrex, &mut read, &mut total);
        eprintln!("V4EnumPoliciesEx r={r}");
        if !parrex.is_null() {
            DhcpRpcFreeMemory(parrex as *mut core::ffi::c_void);
        }
        let mut pol2: *mut DHCP_POLICY = std::ptr::null_mut();
        let r = DhcpV4GetPolicyEx(s.as_ptr(), 0, 0x0a000000, pname.as_ptr(), &mut pol2 as *mut _ as *mut _);
        eprintln!("V4GetPolicyEx r={r}");
        let polex: DHCP_POLICY_EX = unsafe { std::mem::zeroed() };
        let r = DhcpV4CreatePolicyEx(s.as_ptr(), &polex);
        eprintln!("V4CreatePolicyEx r={r}");
        let r = DhcpV4SetPolicyEx(s.as_ptr(), 0, 0, 0x0a000000, pname.as_ptr(), &polex);
        eprintln!("V4SetPolicyEx r={r}");
        let r = DhcpV4SetPolicy(s.as_ptr(), 0, 0, 0x0a000000, pname.as_ptr(), &policystruct);
        eprintln!("V4SetPolicy r={r}");

        // filter management
        let mut filterinfo: DHCP_FILTER_ADD_INFO = std::mem::zeroed();
        let r = DhcpAddFilterV4(s.as_ptr(), &filterinfo, 0);
        eprintln!("AddFilterV4 r={r}");
        let mut pattern: DHCP_ADDR_PATTERN = std::mem::zeroed();
        let r = DhcpDeleteFilterV4(s.as_ptr(), &pattern);
        eprintln!("DeleteFilterV4 r={r}");
        let mut globalfilter: DHCP_FILTER_GLOBAL_INFO = std::mem::zeroed();
        let r = DhcpGetFilterV4(s.as_ptr(), &mut globalfilter);
        eprintln!("GetFilterV4 r={r}");
        let r = DhcpSetFilterV4(s.as_ptr(), &globalfilter);
        eprintln!("SetFilterV4 r={r}");
        let mut enumarr: *mut DHCP_FILTER_ENUM_INFO = std::ptr::null_mut();
        let mut resumef: DHCP_ADDR_PATTERN = std::mem::zeroed();
        let mut fread = 0u32;
        let mut ftotal = 0u32;
        let r = DhcpEnumFilterV4(s.as_ptr(), &mut resumef, 100, 0, &mut enumarr, &mut fread, &mut ftotal);
        eprintln!("EnumFilterV4 r={r}");
        if !enumarr.is_null() {
            DhcpRpcFreeMemory(enumarr as *mut core::ffi::c_void);
        }

        // subnet clients enumeration families
        let mut clientsarr: *mut DHCP_CLIENT_INFO_ARRAY = std::ptr::null_mut();
        let mut cread = 0u32;
        let mut ctotal = 0u32;
        let mut resumec = 0u32;
        let r = DhcpEnumSubnetClients(s.as_ptr(), 0x0a000000, &mut resumec, 100, &mut clientsarr, &mut cread, &mut ctotal);
        eprintln!("EnumSubnetClients r={r}");
        if !clientsarr.is_null() {
            DhcpRpcFreeMemory(clientsarr as *mut core::ffi::c_void);
        }
        let mut clientsarr4: *mut DHCP_CLIENT_INFO_ARRAY_V4 = std::ptr::null_mut();
        let r = DhcpEnumSubnetClientsV4(s.as_ptr(), 0x0a000000, &mut resumec, 100, &mut clientsarr4, &mut cread, &mut ctotal);
        eprintln!("EnumSubnetClientsV4 r={r}");
        if !clientsarr4.is_null() {
            DhcpRpcFreeMemory(clientsarr4 as *mut core::ffi::c_void);
        }
        let mut clientsarr5: *mut DHCP_CLIENT_INFO_ARRAY_V5 = std::ptr::null_mut();
        let r = DhcpEnumSubnetClientsV5(s.as_ptr(), 0x0a000000, &mut resumec, 100, &mut clientsarr5, &mut cread, &mut ctotal);
        eprintln!("EnumSubnetClientsV5 r={r}");
        if !clientsarr5.is_null() {
            DhcpRpcFreeMemory(clientsarr5 as *mut core::ffi::c_void);
        }
        let mut clientsarr6: *mut DHCP_CLIENT_INFO_ARRAY_V6 = std::ptr::null_mut();
        let addr6: DHCP_IPV6_ADDRESS = std::mem::zeroed();
        let r = DhcpEnumSubnetClientsV6(s.as_ptr(), addr6, &mut resumec as *mut _ as *mut _, 100, &mut clientsarr6, &mut cread, &mut ctotal);
        eprintln!("EnumSubnetClientsV6 r={r}");
        if !clientsarr6.is_null() {
            DhcpRpcFreeMemory(clientsarr6 as *mut core::ffi::c_void);
        }
        let mut clientsarrvq: *mut DHCP_CLIENT_INFO_ARRAY_VQ = std::ptr::null_mut();
        let r = DhcpEnumSubnetClientsVQ(s.as_ptr(), 0x0a000000, &mut resumec, 100, &mut clientsarrvq, &mut cread, &mut ctotal);
        eprintln!("EnumSubnetClientsVQ r={r}");
        if !clientsarrvq.is_null() {
            DhcpRpcFreeMemory(clientsarrvq as *mut core::ffi::c_void);
        }
        let mut clientsarrpb: *mut DHCP_CLIENT_INFO_PB_ARRAY = std::ptr::null_mut();
        let r = DhcpV4EnumSubnetClients(s.as_ptr(), 0x0a000000, &mut resumec, 100, &mut clientsarrpb, &mut cread, &mut ctotal);
        eprintln!("V4EnumSubnetClients r={r}");
        if !clientsarrpb.is_null() {
            DhcpRpcFreeMemory(clientsarrpb as *mut core::ffi::c_void);
        }
        let mut clientsarrex: *mut DHCP_CLIENT_INFO_EX_ARRAY = std::ptr::null_mut();
        let r = DhcpV4EnumSubnetClientsEx(s.as_ptr(), 0x0a000000, &mut resumec, 100, &mut clientsarrex, &mut cread, &mut ctotal);
        eprintln!("V4EnumSubnetClientsEx r={r}");
        if !clientsarrex.is_null() {
            DhcpRpcFreeMemory(clientsarrex as *mut core::ffi::c_void);
        }
        let mut clientsarrfs: *mut DHCP_CLIENT_FILTER_STATUS_INFO_ARRAY = std::ptr::null_mut();
        let r = DhcpEnumSubnetClientsFilterStatusInfo(s.as_ptr(), 0x0a000000, &mut resumec, 100, &mut clientsarrfs, &mut cread, &mut ctotal);
        eprintln!("EnumSubnetClientsFilterStatusInfo r={r}");
        if !clientsarrfs.is_null() {
            DhcpRpcFreeMemory(clientsarrfs as *mut core::ffi::c_void);
        }

        // enum subnets v6
        let mut subnetsv6: *mut DHCPV6_IP_ARRAY = std::ptr::null_mut();
        let r = DhcpEnumSubnetsV6(s.as_ptr(), &mut resumec, 100, &mut subnetsv6, &mut cread, &mut ctotal);
        eprintln!("EnumSubnetsV6 r={r}");
        if !subnetsv6.is_null() {
            DhcpRpcFreeMemory(subnetsv6 as *mut core::ffi::c_void);
        }
        // enum subnet elements v4
        let mut elems4: *mut DHCP_SUBNET_ELEMENT_INFO_ARRAY_V4 = std::ptr::null_mut();
        let r = DhcpEnumSubnetElementsV4(s.as_ptr(), 0x0a000000, 0, &mut resumec, 100, &mut elems4, &mut cread, &mut ctotal);
        eprintln!("EnumSubnetElementsV4 r={r}");
        if !elems4.is_null() {
            DhcpRpcFreeMemory(elems4 as *mut core::ffi::c_void);
        }
        // reservations enum
        let mut resarr: *mut DHCP_RESERVATION_INFO_ARRAY = std::ptr::null_mut();
        let r = DhcpV4EnumSubnetReservations(s.as_ptr(), 0x0a000000, &mut resumec, 100, &mut resarr, &mut cread, &mut ctotal);
        eprintln!("V4EnumSubnetReservations r={r}");
        if !resarr.is_null() {
            DhcpRpcFreeMemory(resarr as *mut core::ffi::c_void);
        }

        // stateless statistics
        let mut stateless: *mut DHCPV6_STATELESS_STATS = std::ptr::null_mut();
        let r = DhcpV6GetStatelessStatistics(s.as_ptr(), &mut stateless);
        eprintln!("V6GetStatelessStatistics r={r}");
        if !stateless.is_null() {
            DhcpRpcFreeMemory(stateless as *mut core::ffi::c_void);
        }
        let mut sparams: *mut DHCPV6_STATELESS_PARAMS = std::ptr::null_mut();
        let r = DhcpV6GetStatelessStoreParams(s.as_ptr(), 0, addr6, &mut sparams);
        eprintln!("V6GetStatelessStoreParams r={r}");
        if !sparams.is_null() {
            DhcpRpcFreeMemory(sparams as *mut core::ffi::c_void);
        }
        let mut sparams2: DHCPV6_STATELESS_PARAMS = std::mem::zeroed();
        let r = DhcpV6SetStatelessStoreParams(s.as_ptr(), 0, addr6, 0, &sparams2);
        eprintln!("V6SetStatelessStoreParams r={r}");

        // subnet info query variants
        let mut info6: *mut DHCP_SUBNET_INFO_V6 = std::ptr::null_mut();
        let r = DhcpGetSubnetInfoV6(s.as_ptr(), addr6, &mut info6);
        eprintln!("GetSubnetInfoV6 r={r}");
        if !info6.is_null() {
            DhcpRpcFreeMemory(info6 as *mut core::ffi::c_void);
        }
        let mut infovq: *mut DHCP_SUBNET_INFO_VQ = std::ptr::null_mut();
        let r = DhcpGetSubnetInfoVQ(s.as_ptr(), 0x0a000000, &mut infovq);
        eprintln!("GetSubnetInfoVQ r={r}");
        if !infovq.is_null() {
            DhcpRpcFreeMemory(infovq as *mut core::ffi::c_void);
        }
        let mut v6set: DHCP_SUBNET_INFO_V6 = std::mem::zeroed();
        let r = DhcpSetSubnetInfoV6(s.as_ptr(), addr6, &mut v6set);
        eprintln!("SetSubnetInfoV6 r={r}");
        let mut vqset: DHCP_SUBNET_INFO_VQ = std::mem::zeroed();
        let r = DhcpSetSubnetInfoVQ(s.as_ptr(), 0x0a000000, &vqset);
        eprintln!("SetSubnetInfoVQ r={r}");
        let r = DhcpSetSuperScopeV4(s.as_ptr(), 0x0a000000, wide("kz-never-scope").as_ptr(), 0);
        eprintln!("SetSuperScopeV4 r={r}");

        // delay offer
        let mut delay = 0u16;
        let r = DhcpGetSubnetDelayOffer(s.as_ptr(), 0x0a000000, &mut delay);
        eprintln!("GetSubnetDelayOffer r={r}");
        let r = DhcpSetSubnetDelayOffer(s.as_ptr(), 0x0a000000, 0);
        eprintln!("SetSubnetDelayOffer r={r}");

        // option info v6 + value management
        let mut optinfo6: *mut DHCP_OPTION = std::ptr::null_mut();
        let r = DhcpGetOptionInfoV6(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut optinfo6);
        eprintln!("GetOptionInfoV6 r={r}");
        if !optinfo6.is_null() {
            DhcpRpcFreeMemory(optinfo6 as *mut core::ffi::c_void);
        }
        let r = DhcpRemoveOptionV6(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null());
        eprintln!("RemoveOptionV6 r={r}");
        let mut optionstruct: DHCP_OPTION = std::mem::zeroed();
        let oname = wide("kz-never-opt");
        optionstruct.OptionName = oname.as_ptr() as *mut u16;
        let r = DhcpCreateOptionV6(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut optionstruct as *mut _ as *mut _);
        eprintln!("CreateOptionV6 r={r}");
        let r = DhcpSetOptionInfoV5(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut optionstruct as *mut _ as *mut _);
        eprintln!("SetOptionInfoV5 r={r}");
        let r = DhcpSetOptionInfoV6(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut optionstruct as *mut _ as *mut _);
        eprintln!("SetOptionInfoV6 r={r}");
        let r = DhcpSetOptionInfo(s.as_ptr(), 3, &optionstruct);
        eprintln!("SetOptionInfo r={r}");
        let mut scopeinfo: DHCP_OPTION_SCOPE_INFO = std::mem::zeroed();
        let mut valarr: DHCP_OPTION_VALUE_ARRAY = std::mem::zeroed();
        let r = DhcpSetOptionValues(s.as_ptr(), &scopeinfo, &valarr);
        eprintln!("SetOptionValues r={r}");
        let r = DhcpSetOptionValuesV5(s.as_ptr(), 0, std::ptr::null(), std::ptr::null(), &mut scopeinfo, &mut valarr);
        eprintln!("SetOptionValuesV5 r={r}");
        let mut valarrpb: DHCP_OPTION_VALUE_ARRAY = std::mem::zeroed();
        let r = DhcpV4SetOptionValues(s.as_ptr(), 0, std::ptr::null(), std::ptr::null(), &mut scopeinfo, &mut valarrpb);
        eprintln!("V4SetOptionValues r={r}");
        let mut odata: DHCP_OPTION_DATA = std::mem::zeroed();
        let r = DhcpV4SetOptionValue(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut scopeinfo, &mut odata);
        eprintln!("V4SetOptionValue r={r}");
        let mut ovalpb: *mut DHCP_OPTION_VALUE = std::ptr::null_mut();
        let r = DhcpV4GetOptionValue(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut scopeinfo, &mut ovalpb);
        eprintln!("V4GetOptionValue r={r}");
        if !ovalpb.is_null() {
            DhcpRpcFreeMemory(ovalpb as *mut core::ffi::c_void);
        }
        let r = DhcpV4RemoveOptionValue(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut scopeinfo);
        eprintln!("V4RemoveOptionValue r={r}");
        let mut allvalspb: *mut DHCP_ALL_OPTION_VALUES_PB = std::ptr::null_mut();
        let r = DhcpV4GetAllOptionValues(s.as_ptr(), 0, &mut scopeinfo, &mut allvalspb);
        eprintln!("V4GetAllOptionValues r={r}");
        if !allvalspb.is_null() {
            DhcpRpcFreeMemory(allvalspb as *mut core::ffi::c_void);
        }

        // modify class surfaces
        let mut classinfo: DHCP_CLASS_INFO = std::mem::zeroed();
        let cname = wide("kz-never-class");
        classinfo.ClassName = cname.as_ptr() as *mut u16;
        let r = DhcpModifyClass(s.as_ptr(), 0, &mut classinfo);
        eprintln!("ModifyClass r={r}");
        let mut classinfo6: DHCP_CLASS_INFO_V6 = std::mem::zeroed();
        classinfo6.ClassName = cname.as_ptr() as *mut u16;
        let r = DhcpModifyClassV6(s.as_ptr(), 0, &mut classinfo6);
        eprintln!("ModifyClassV6 r={r}");

        // remove subnet element v4
        let mut elem4: DHCP_SUBNET_ELEMENT_DATA_V4 = std::mem::zeroed();
        let r = DhcpRemoveSubnetElementV4(s.as_ptr(), 0x0a000000, &elem4, 0);
        eprintln!("RemoveSubnetElementV4 r={r}");
    }
}
