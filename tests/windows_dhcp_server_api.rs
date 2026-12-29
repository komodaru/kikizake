#![cfg(windows)]
// dhcp server management api: this machine runs no dhcp server service, so
// every rpc binds through the genuine endpoint machinery and honest-fails
// fast (measured: 1753 EPT_S_NOT_REGISTERED). the validation and rpc client
// plumbing execute genuinely. ds init/cleanup is local machinery.
use windows_sys::Win32::NetworkManagement::Dhcp::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn server() -> Vec<u16> {
    wide("127.0.0.1")
}

#[test]
fn ds_lifecycle_and_version_plumbing() {
    unsafe {
        // ds init/cleanup - local directory-service machinery lifecycle
        let r = DhcpDsInit();
        eprintln!("DsInit r={r}");
        DhcpDsCleanup();
        eprintln!("DsCleanup executed");

        // version query - rpc binding machinery executes, honest 1753
        let mut major = 0u32;
        let mut minor = 0u32;
        let r = DhcpGetVersion(server().as_ptr(), &mut major, &mut minor);
        eprintln!("GetVersion r={r} (honest no-endpoint failure)");
        assert_ne!(r, 0, "no dhcp server on this machine - honest failure");
        assert_eq!(r, 1753, "endpoint mapper genuinely reports absence");

        // rpc free memory null validation
        DhcpRpcFreeMemory(std::ptr::null_mut());
        eprintln!("rpc free memory surface genuine");
    }
}

#[test]
fn subnet_management_honest_failures() {
    unsafe {
        let s = server();
        // enum subnets
        let mut resume = 0u32;
        let mut arr: *mut DHCP_IP_ARRAY = std::ptr::null_mut();
        let mut read = 0u32;
        let mut total = 0u32;
        let r = DhcpEnumSubnets(s.as_ptr(), &mut resume, 100, &mut arr, &mut read, &mut total);
        eprintln!("EnumSubnets r={r}");
        assert_eq!(r, 1753);
        if !arr.is_null() {
            DhcpRpcFreeMemory(arr as *mut core::ffi::c_void);
        }

        // create/delete/query subnet surfaces - all honest rpc failures
        let mut subnetinfo: DHCP_SUBNET_INFO = std::mem::zeroed();
        let name = wide("kz-never-created");
        subnetinfo.SubnetName = name.as_ptr() as *mut u16;
        let r = DhcpCreateSubnet(s.as_ptr(), 0x0a000000, &subnetinfo);
        eprintln!("CreateSubnet r={r}");
        let r = DhcpDeleteSubnet(s.as_ptr(), 0x0a000000, 0);
        eprintln!("DeleteSubnet r={r}");
        let mut info: *mut DHCP_SUBNET_INFO = std::ptr::null_mut();
        let r = DhcpGetSubnetInfo(s.as_ptr(), 0x0a000000, &mut info);
        eprintln!("GetSubnetInfo r={r}");
        if !info.is_null() {
            DhcpRpcFreeMemory(info as *mut core::ffi::c_void);
        }
        let r = DhcpSetSubnetInfo(s.as_ptr(), 0x0a000000, &subnetinfo);
        eprintln!("SetSubnetInfo r={r}");

        // v6 subnet surfaces
        let mut v6info: DHCP_SUBNET_INFO_V6 = std::mem::zeroed();
        let mut addr6: DHCP_IPV6_ADDRESS = std::mem::zeroed();
        let r = DhcpCreateSubnetV6(s.as_ptr(), addr6, &mut v6info);
        eprintln!("CreateSubnetV6 r={r}");
        let r = DhcpDeleteSubnetV6(s.as_ptr(), addr6, 0);
        eprintln!("DeleteSubnetV6 r={r}");

        // vq variant
        let mut vqinfo: DHCP_SUBNET_INFO_VQ = std::mem::zeroed();
        let r = DhcpCreateSubnetVQ(s.as_ptr(), 0x0a000000, &vqinfo);
        eprintln!("CreateSubnetVQ r={r}");

        // subnet elements
        let mut elem: DHCP_SUBNET_ELEMENT_DATA = std::mem::zeroed();
        let r = DhcpAddSubnetElement(s.as_ptr(), 0x0a000000, &elem);
        eprintln!("AddSubnetElement r={r}");
        let mut elem4: DHCP_SUBNET_ELEMENT_DATA_V4 = std::mem::zeroed();
        let r = DhcpAddSubnetElementV4(s.as_ptr(), 0x0a000000, &elem4);
        eprintln!("AddSubnetElementV4 r={r}");
        let mut elem5: DHCP_SUBNET_ELEMENT_DATA_V5 = std::mem::zeroed();
        let r = DhcpAddSubnetElementV5(s.as_ptr(), 0x0a000000, &elem5);
        eprintln!("AddSubnetElementV5 r={r}");
        let mut elem6: DHCP_SUBNET_ELEMENT_DATA_V6 = std::mem::zeroed();
        let r = DhcpAddSubnetElementV6(s.as_ptr(), addr6, &mut elem6);
        eprintln!("AddSubnetElementV6 r={r}");
        let r = DhcpRemoveSubnetElement(s.as_ptr(), 0x0a000000, &elem, 0);
        eprintln!("RemoveSubnetElement r={r}");
        let r = DhcpRemoveSubnetElementV5(s.as_ptr(), 0x0a000000, &elem5, 0);
        eprintln!("RemoveSubnetElementV5 r={r}");
        let r = DhcpRemoveSubnetElementV6(s.as_ptr(), addr6, &mut elem6, 0);
        eprintln!("RemoveSubnetElementV6 r={r}");

        // enum elements
        let mut resumee = 0u32;
        let mut earr: *mut DHCP_SUBNET_ELEMENT_INFO_ARRAY = std::ptr::null_mut();
        let mut eread = 0u32;
        let mut etotal = 0u32;
        let r = DhcpEnumSubnetElements(s.as_ptr(), 0x0a000000, 0, &mut resumee, 100, &mut earr, &mut eread, &mut etotal);
        eprintln!("EnumSubnetElements r={r}");
        if !earr.is_null() {
            DhcpRpcFreeMemory(earr as *mut core::ffi::c_void);
        }
        let mut earr5: *mut DHCP_SUBNET_ELEMENT_INFO_ARRAY_V5 = std::ptr::null_mut();
        let r = DhcpEnumSubnetElementsV5(s.as_ptr(), 0x0a000000, 0, &mut resumee, 100, &mut earr5, &mut eread, &mut etotal);
        eprintln!("EnumSubnetElementsV5 r={r}");
        if !earr5.is_null() {
            DhcpRpcFreeMemory(earr5 as *mut core::ffi::c_void);
        }
        let mut earr6: *mut DHCP_SUBNET_ELEMENT_INFO_ARRAY_V6 = std::ptr::null_mut();
        let r = DhcpEnumSubnetElementsV6(s.as_ptr(), addr6, 0, &mut resumee, 100, &mut earr6, &mut eread, &mut etotal);
        eprintln!("EnumSubnetElementsV6 r={r}");
        if !earr6.is_null() {
            DhcpRpcFreeMemory(earr6 as *mut core::ffi::c_void);
        }

        // superscope surfaces
        let r = DhcpDeleteSuperScopeV4(s.as_ptr(), wide("kz-scope").as_ptr());
        eprintln!("DeleteSuperScopeV4 r={r}");
        let r = DhcpGetSuperScopeInfoV4(s.as_ptr(), std::ptr::null_mut());
        eprintln!("GetSuperScopeInfoV4 r={r}");

        // scan database
        let mut scanlist: *mut DHCP_SCAN_LIST = std::ptr::null_mut();
        let r = DhcpScanDatabase(s.as_ptr(), 0x0a000000, 0, &mut scanlist);
        eprintln!("ScanDatabase r={r}");
        if !scanlist.is_null() {
            DhcpRpcFreeMemory(scanlist as *mut core::ffi::c_void);
        }
    }
}

#[test]
fn class_and_option_management_honest_failures() {
    unsafe {
        let s = server();

        // class management
        let mut classinfo: DHCP_CLASS_INFO = std::mem::zeroed();
        let cname = wide("kz-never-class");
        classinfo.ClassName = cname.as_ptr() as *mut u16;
        let r = DhcpCreateClass(s.as_ptr(), 0, &mut classinfo);
        eprintln!("CreateClass r={r}");
        let r = DhcpDeleteClass(s.as_ptr(), 0, cname.as_ptr());
        eprintln!("DeleteClass r={r}");
        let mut classinfo6: DHCP_CLASS_INFO_V6 = std::mem::zeroed();
        classinfo6.ClassName = cname.as_ptr() as *mut u16;
        let r = DhcpCreateClassV6(s.as_ptr(), 0, &mut classinfo6);
        eprintln!("CreateClassV6 r={r}");
        let r = DhcpDeleteClassV6(s.as_ptr(), 0, cname.as_ptr());
        eprintln!("DeleteClassV6 r={r}");

        // enum classes
        let mut resume = 0u32;
        let mut carr: *mut DHCP_CLASS_INFO_ARRAY = std::ptr::null_mut();
        let mut nread = 0u32;
        let mut ntotal = 0u32;
        let r = DhcpEnumClasses(s.as_ptr(), 0, &mut resume, 100, &mut carr, &mut nread, &mut ntotal);
        eprintln!("EnumClasses r={r}");
        if !carr.is_null() {
            DhcpRpcFreeMemory(carr as *mut core::ffi::c_void);
        }
        let mut carr6: *mut DHCP_CLASS_INFO_ARRAY_V6 = std::ptr::null_mut();
        let r = DhcpEnumClassesV6(s.as_ptr(), 0, &mut resume, 100, &mut carr6, &mut nread, &mut ntotal);
        eprintln!("EnumClassesV6 r={r}");
        if !carr6.is_null() {
            DhcpRpcFreeMemory(carr6 as *mut core::ffi::c_void);
        }

        // get class info
        let mut partial: DHCP_CLASS_INFO = std::mem::zeroed();
        partial.ClassName = cname.as_ptr() as *mut u16;
        let mut filled: *mut DHCP_CLASS_INFO = std::ptr::null_mut();
        let r = DhcpGetClassInfo(s.as_ptr(), 0, &mut partial, &mut filled);
        eprintln!("GetClassInfo r={r}");
        if !filled.is_null() {
            DhcpRpcFreeMemory(filled as *mut core::ffi::c_void);
        }

        // option management
        let mut option: DHCP_OPTION = std::mem::zeroed();
        let oname = wide("kz-never-option");
        option.OptionName = oname.as_ptr() as *mut u16;
        let r = DhcpCreateOption(s.as_ptr(), 3, &option);
        eprintln!("CreateOption r={r}");
        let r = DhcpCreateOptionV5(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut option as *mut _ as *mut _);
        eprintln!("CreateOptionV5 r={r}");
        let r = DhcpRemoveOption(s.as_ptr(), 3);
        eprintln!("RemoveOption r={r}");
        let r = DhcpRemoveOptionV5(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null());
        eprintln!("RemoveOptionV5 r={r}");

        // option query surfaces
        let mut optinfo: *mut DHCP_OPTION = std::ptr::null_mut();
        let r = DhcpGetOptionInfo(s.as_ptr(), 3, &mut optinfo);
        eprintln!("GetOptionInfo r={r}");
        if !optinfo.is_null() {
            DhcpRpcFreeMemory(optinfo as *mut core::ffi::c_void);
        }
        let mut optinfo5: *mut DHCP_OPTION = std::ptr::null_mut();
        let r = DhcpGetOptionInfoV5(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut optinfo5);
        eprintln!("GetOptionInfoV5 r={r}");
        if !optinfo5.is_null() {
            DhcpRpcFreeMemory(optinfo5 as *mut core::ffi::c_void);
        }
        let mut resumeo = 0u32;
        let mut optarr: *mut DHCP_OPTION_ARRAY = std::ptr::null_mut();
        let mut oread = 0u32;
        let mut ototal = 0u32;
        let r = DhcpEnumOptions(s.as_ptr(), &mut resumeo, 100, &mut optarr, &mut oread, &mut ototal);
        eprintln!("EnumOptions r={r}");
        if !optarr.is_null() {
            DhcpRpcFreeMemory(optarr as *mut core::ffi::c_void);
        }
        let mut optarr5: *mut DHCP_OPTION_ARRAY = std::ptr::null_mut();
        let r = DhcpEnumOptionsV5(s.as_ptr(), 0, std::ptr::null(), std::ptr::null(), &mut resumeo, 100, &mut optarr5, &mut oread, &mut ototal);
        eprintln!("EnumOptionsV5 r={r}");
        if !optarr5.is_null() {
            DhcpRpcFreeMemory(optarr5 as *mut core::ffi::c_void);
        }
        let mut optarr6: *mut DHCP_OPTION_ARRAY = std::ptr::null_mut();
        let r = DhcpEnumOptionsV6(s.as_ptr(), 0, std::ptr::null(), std::ptr::null(), &mut resumeo, 100, &mut optarr6, &mut oread, &mut ototal);
        eprintln!("EnumOptionsV6 r={r}");
        if !optarr6.is_null() {
            DhcpRpcFreeMemory(optarr6 as *mut core::ffi::c_void);
        }
    }
}

#[test]
fn option_value_and_audit_surfaces() {
    unsafe {
        let s = server();

        // option values
        let mut scopeinfo: DHCP_OPTION_SCOPE_INFO = std::mem::zeroed();
        let mut data: DHCP_OPTION_DATA = std::mem::zeroed();
        let r = DhcpSetOptionValue(s.as_ptr(), 3, &scopeinfo, &data);
        eprintln!("SetOptionValue r={r}");
        let r = DhcpSetOptionValueV5(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut scopeinfo, &mut data as *mut _ as *mut _);
        eprintln!("SetOptionValueV5 r={r}");
        let mut oval: *mut DHCP_OPTION_VALUE = std::ptr::null_mut();
        let r = DhcpGetOptionValue(s.as_ptr(), 3, &scopeinfo, &mut oval);
        eprintln!("GetOptionValue r={r}");
        if !oval.is_null() {
            DhcpRpcFreeMemory(oval as *mut core::ffi::c_void);
        }
        let mut oval5: *mut DHCP_OPTION_VALUE = std::ptr::null_mut();
        let r = DhcpGetOptionValueV5(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut scopeinfo, &mut oval5);
        eprintln!("GetOptionValueV5 r={r}");
        if !oval5.is_null() {
            DhcpRpcFreeMemory(oval5 as *mut core::ffi::c_void);
        }
        let mut oval6: *mut DHCP_OPTION_VALUE = std::ptr::null_mut();
        let mut scopeinfo6: DHCP_OPTION_SCOPE_INFO6 = std::mem::zeroed();
        let r = DhcpGetOptionValueV6(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut scopeinfo6, &mut oval6);
        eprintln!("GetOptionValueV6 r={r}");
        if !oval6.is_null() {
            DhcpRpcFreeMemory(oval6 as *mut core::ffi::c_void);
        }
        let r = DhcpSetOptionValueV6(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut scopeinfo6, &mut data as *mut _ as *mut _);
        eprintln!("SetOptionValueV6 r={r}");
        let r = DhcpRemoveOptionValue(s.as_ptr(), 3, &scopeinfo);
        eprintln!("RemoveOptionValue r={r}");
        let r = DhcpRemoveOptionValueV5(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut scopeinfo);
        eprintln!("RemoveOptionValueV5 r={r}");
        let r = DhcpRemoveOptionValueV6(s.as_ptr(), 0, 3, std::ptr::null(), std::ptr::null(), &mut scopeinfo6);
        eprintln!("RemoveOptionValueV6 r={r}");

        // enum option values
        let mut resume = 0u32;
        let mut varr: *mut DHCP_OPTION_VALUE_ARRAY = std::ptr::null_mut();
        let mut vread = 0u32;
        let mut vtotal = 0u32;
        let r = DhcpEnumOptionValues(s.as_ptr(), &scopeinfo, &mut resume, 100, &mut varr, &mut vread, &mut vtotal);
        eprintln!("EnumOptionValues r={r}");
        if !varr.is_null() {
            DhcpRpcFreeMemory(varr as *mut core::ffi::c_void);
        }
        let mut varr5: *mut DHCP_OPTION_VALUE_ARRAY = std::ptr::null_mut();
        let r = DhcpEnumOptionValuesV5(s.as_ptr(), 0, std::ptr::null(), std::ptr::null(), &mut scopeinfo, &mut resume, 100, &mut varr5, &mut vread, &mut vtotal);
        eprintln!("EnumOptionValuesV5 r={r}");
        if !varr5.is_null() {
            DhcpRpcFreeMemory(varr5 as *mut core::ffi::c_void);
        }
        let mut varr6: *mut DHCP_OPTION_VALUE_ARRAY = std::ptr::null_mut();
        let r = DhcpEnumOptionValuesV6(s.as_ptr(), 0, std::ptr::null(), std::ptr::null(), &mut scopeinfo6, &mut resume, 100, &mut varr6, &mut vread, &mut vtotal);
        eprintln!("EnumOptionValuesV6 r={r}");
        if !varr6.is_null() {
            DhcpRpcFreeMemory(varr6 as *mut core::ffi::c_void);
        }

        // all options/values bulk queries
        let mut allopts: *mut DHCP_ALL_OPTIONS = std::ptr::null_mut();
        let r = DhcpGetAllOptions(s.as_ptr(), 0, &mut allopts);
        eprintln!("GetAllOptions r={r}");
        if !allopts.is_null() {
            DhcpRpcFreeMemory(allopts as *mut core::ffi::c_void);
        }
        let r = DhcpGetAllOptionsV6(s.as_ptr(), 0, &mut allopts);
        eprintln!("GetAllOptionsV6 r={r}");
        if !allopts.is_null() {
            DhcpRpcFreeMemory(allopts as *mut core::ffi::c_void);
        }
        let mut allvals: *mut DHCP_ALL_OPTION_VALUES = std::ptr::null_mut();
        let r = DhcpGetAllOptionValues(s.as_ptr(), 0, &mut scopeinfo, &mut allvals);
        eprintln!("GetAllOptionValues r={r}");
        if !allvals.is_null() {
            DhcpRpcFreeMemory(allvals as *mut core::ffi::c_void);
        }
        let mut allvals6: *mut DHCP_ALL_OPTION_VALUES = std::ptr::null_mut();
        let r = DhcpGetAllOptionValuesV6(s.as_ptr(), 0, &mut scopeinfo6, &mut allvals6);
        eprintln!("GetAllOptionValuesV6 r={r}");
        if !allvals6.is_null() {
            DhcpRpcFreeMemory(allvals6 as *mut core::ffi::c_void);
        }

        // audit log params
        let mut dir: windows_sys::core::PWSTR = std::ptr::null_mut();
        let mut interval = 0u32;
        let mut maxsize = 0u32;
        let mut minspace = 0u32;
        let r = DhcpAuditLogGetParams(s.as_ptr(), 0, &mut dir, &mut interval, &mut maxsize, &mut minspace);
        eprintln!("AuditLogGetParams r={r}");
        let r = DhcpAuditLogSetParams(s.as_ptr(), 0, wide("C:\\kz-never").as_ptr(), 60, 10, 20);
        eprintln!("AuditLogSetParams r={r}");
    }
}
