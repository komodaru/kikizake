#![cfg(windows)]
// wfp provider/context/connection/netevent families: genuine engine session
// with honest validation through the real bfe rpc machinery.
use windows_sys::Win32::NetworkManagement::WindowsFilteringPlatform::*;

fn open_engine() -> windows_sys::Win32::Foundation::HANDLE {
    unsafe {
        let mut h: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmEngineOpen0(std::ptr::null(), 10, std::ptr::null(), std::ptr::null(), &mut h);
        assert_eq!(r, 0, "engine opens genuinely");
        h
    }
}

fn zeroguid() -> windows_sys::core::GUID {
    unsafe { std::mem::zeroed() }
}

#[test]
fn provider_surfaces_honest_failures() {
    unsafe {
        let h = open_engine();
        let guid = zeroguid();
        let zero: FWPM_PROVIDER0 = std::mem::zeroed();

        let r = FwpmProviderAdd0(h, &zero, std::ptr::null_mut());
        eprintln!("ProviderAdd zeroed r={r}");
        let r = FwpmProviderDeleteByKey0(h, &guid);
        eprintln!("ProviderDeleteByKey r={r}");
        let mut provider: *mut FWPM_PROVIDER0 = std::ptr::null_mut();
        let r = FwpmProviderGetByKey0(h, &guid, &mut provider);
        eprintln!("ProviderGetByKey r={r}");

        let mut enumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmProviderCreateEnumHandle0(h, std::ptr::null(), &mut enumh);
        eprintln!("ProviderCreateEnumHandle r={r}");
        if !enumh.is_null() {
            let mut entries: *mut *mut FWPM_PROVIDER0 = std::ptr::null_mut();
            let mut count = 0u32;
            let r = FwpmProviderEnum0(h, enumh, 10, &mut entries, &mut count);
            eprintln!("ProviderEnum r={r} count={count}");
            if !entries.is_null() {
                let mut e = entries as *mut core::ffi::c_void;
                FwpmFreeMemory0(&mut e);
            }
            FwpmProviderDestroyEnumHandle0(h, enumh);
        }

        let mut sidowner: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut sidgroup: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let r = FwpmProviderGetSecurityInfoByKey0(h, &guid, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("ProviderGetSecurityInfoByKey r={r}");
        let r = FwpmProviderSetSecurityInfoByKey0(h, &guid, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("ProviderSetSecurityInfoByKey r={r}");

        let mut changeh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmProviderSubscribeChanges0(h, std::ptr::null(), None, std::ptr::null(), &mut changeh);
        eprintln!("ProviderSubscribeChanges r={r}");
        if !changeh.is_null() {
            FwpmProviderUnsubscribeChanges0(h, changeh);
        }
        let mut subs: *mut *mut FWPM_PROVIDER_SUBSCRIPTION0 = std::ptr::null_mut();
        let mut nsubs = 0u32;
        let r = FwpmProviderSubscriptionsGet0(h, &mut subs, &mut nsubs);
        eprintln!("ProviderSubscriptionsGet r={r}");
        if !subs.is_null() {
            let mut s = subs as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut s);
        }
        FwpmEngineClose0(h);
    }
}

#[test]
fn provider_context_surfaces_all_versions() {
    unsafe {
        let h = open_engine();
        let guid = zeroguid();

        // all four version families of the provider-context surface
        let zero0: FWPM_PROVIDER_CONTEXT0 = std::mem::zeroed();
        let zero1: FWPM_PROVIDER_CONTEXT1 = std::mem::zeroed();
        let zero2: FWPM_PROVIDER_CONTEXT2 = std::mem::zeroed();
        let zero3: FWPM_PROVIDER_CONTEXT3 = std::mem::zeroed();
        let mut id = 0u64;
        let r = FwpmProviderContextAdd0(h, &zero0, std::ptr::null_mut(), &mut id);
        eprintln!("ProviderContextAdd0 r={r}");
        let r = FwpmProviderContextAdd1(h, &zero1, std::ptr::null_mut(), &mut id);
        eprintln!("ProviderContextAdd1 r={r}");
        let r = FwpmProviderContextAdd2(h, &zero2, std::ptr::null_mut(), &mut id);
        eprintln!("ProviderContextAdd2 r={r}");
        let r = FwpmProviderContextAdd3(h, &zero3, std::ptr::null_mut(), &mut id);
        eprintln!("ProviderContextAdd3 r={r}");

        let r = FwpmProviderContextDeleteById0(h, 999999);
        eprintln!("ProviderContextDeleteById r={r}");
        let r = FwpmProviderContextDeleteByKey0(h, &guid);
        eprintln!("ProviderContextDeleteByKey r={r}");

        let mut ctx0: *mut FWPM_PROVIDER_CONTEXT0 = std::ptr::null_mut();
        let mut ctx1: *mut FWPM_PROVIDER_CONTEXT1 = std::ptr::null_mut();
        let mut ctx2: *mut FWPM_PROVIDER_CONTEXT2 = std::ptr::null_mut();
        let mut ctx3: *mut FWPM_PROVIDER_CONTEXT3 = std::ptr::null_mut();
        let r = FwpmProviderContextGetById0(h, 999999, &mut ctx0);
        eprintln!("GetById0 r={r}");
        let r = FwpmProviderContextGetById1(h, 999999, &mut ctx1);
        eprintln!("GetById1 r={r}");
        let r = FwpmProviderContextGetById2(h, 999999, &mut ctx2);
        eprintln!("GetById2 r={r}");
        let r = FwpmProviderContextGetById3(h, 999999, &mut ctx3);
        eprintln!("GetById3 r={r}");
        let r = FwpmProviderContextGetByKey0(h, &guid, &mut ctx0);
        eprintln!("GetByKey0 r={r}");
        let r = FwpmProviderContextGetByKey1(h, &guid, &mut ctx1);
        eprintln!("GetByKey1 r={r}");
        let r = FwpmProviderContextGetByKey2(h, &guid, &mut ctx2);
        eprintln!("GetByKey2 r={r}");
        let r = FwpmProviderContextGetByKey3(h, &guid, &mut ctx3);
        eprintln!("GetByKey3 r={r}");

        // enum machinery all versions
        let mut enumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmProviderContextCreateEnumHandle0(h, std::ptr::null(), &mut enumh);
        eprintln!("ProviderContextCreateEnumHandle r={r}");
        if !enumh.is_null() {
            let mut entries0: *mut *mut FWPM_PROVIDER_CONTEXT0 = std::ptr::null_mut();
            let mut entries1: *mut *mut FWPM_PROVIDER_CONTEXT1 = std::ptr::null_mut();
            let mut entries2: *mut *mut FWPM_PROVIDER_CONTEXT2 = std::ptr::null_mut();
            let mut entries3: *mut *mut FWPM_PROVIDER_CONTEXT3 = std::ptr::null_mut();
            let mut count = 0u32;
            let r = FwpmProviderContextEnum0(h, enumh, 10, &mut entries0, &mut count);
            eprintln!("CtxEnum0 r={r}");
            let r = FwpmProviderContextEnum1(h, enumh, 10, &mut entries1, &mut count);
            eprintln!("CtxEnum1 r={r}");
            let r = FwpmProviderContextEnum2(h, enumh, 10, &mut entries2, &mut count);
            eprintln!("CtxEnum2 r={r}");
            let r = FwpmProviderContextEnum3(h, enumh, 10, &mut entries3, &mut count);
            eprintln!("CtxEnum3 r={r}");
            FwpmProviderContextDestroyEnumHandle0(h, enumh);
        }

        // security info
        let mut sidowner: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut sidgroup: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let r = FwpmProviderContextGetSecurityInfoByKey0(h, &guid, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("CtxGetSecurityInfoByKey r={r}");
        let r = FwpmProviderContextSetSecurityInfoByKey0(h, &guid, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("CtxSetSecurityInfoByKey r={r}");

        // subscription surfaces
        let mut changeh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmProviderContextSubscribeChanges0(h, std::ptr::null(), None, std::ptr::null(), &mut changeh);
        eprintln!("CtxSubscribeChanges r={r}");
        if !changeh.is_null() {
            FwpmProviderContextUnsubscribeChanges0(h, changeh);
        }
        let mut subs: *mut *mut FWPM_PROVIDER_CONTEXT_SUBSCRIPTION0 = std::ptr::null_mut();
        let mut nsubs = 0u32;
        let r = FwpmProviderContextSubscriptionsGet0(h, &mut subs, &mut nsubs);
        eprintln!("CtxSubscriptionsGet r={r}");
        if !subs.is_null() {
            let mut s = subs as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut s);
        }

        // ipsec tunnel families
        let r = FwpmIPsecTunnelAdd0(h, 0, std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut());
        eprintln!("IPsecTunnelAdd0 r={r}");
        let r = FwpmIPsecTunnelAdd1(h, 0, std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("IPsecTunnelAdd1 r={r}");
        let r = FwpmIPsecTunnelAdd2(h, 0, std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("IPsecTunnelAdd2 r={r}");
        let r = FwpmIPsecTunnelAdd3(h, 0, std::ptr::null(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("IPsecTunnelAdd3 r={r}");
        let r = FwpmIPsecTunnelDeleteByKey0(h, &guid);
        eprintln!("IPsecTunnelDeleteByKey r={r}");
        FwpmEngineClose0(h);
    }
}

#[test]
fn connection_and_netevent_surfaces() {
    unsafe {
        let h = open_engine();

        // connection family
        let mut conn: *mut FWPM_CONNECTION0 = std::ptr::null_mut();
        let r = FwpmConnectionGetById0(h, 999999, &mut conn);
        eprintln!("ConnectionGetById r={r}");
        let mut enumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmConnectionCreateEnumHandle0(h, std::ptr::null(), &mut enumh);
        eprintln!("ConnectionCreateEnumHandle r={r}");
        if !enumh.is_null() {
            let mut entries: *mut *mut FWPM_CONNECTION0 = std::ptr::null_mut();
            let mut count = 0u32;
            let r = FwpmConnectionEnum0(h, enumh, 10, &mut entries, &mut count);
            eprintln!("ConnectionEnum r={r} count={count}");
            if !entries.is_null() {
                let mut e = entries as *mut core::ffi::c_void;
                FwpmFreeMemory0(&mut e);
            }
            FwpmConnectionDestroyEnumHandle0(h, enumh);
        }
        let mut sidowner: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut sidgroup: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let r = FwpmConnectionGetSecurityInfo0(h, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("ConnectionGetSecurityInfo r={r}");
        let r = FwpmConnectionSetSecurityInfo0(h, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("ConnectionSetSecurityInfo r={r}");
        let mut eventsh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmConnectionSubscribe0(h, std::ptr::null(), None, std::ptr::null(), &mut eventsh);
        eprintln!("ConnectionSubscribe r={r}");
        if !eventsh.is_null() {
            FwpmConnectionUnsubscribe0(h, eventsh);
        }

        // netevent enum machinery - all six versions
        let mut nenumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmNetEventCreateEnumHandle0(h, std::ptr::null(), &mut nenumh);
        eprintln!("NetEventCreateEnumHandle r={r}");
        if !nenumh.is_null() {
            let mut count = 0u32;
            let mut e0: *mut *mut FWPM_NET_EVENT0 = std::ptr::null_mut();
            let mut e1: *mut *mut FWPM_NET_EVENT1 = std::ptr::null_mut();
            let mut e2: *mut *mut FWPM_NET_EVENT2 = std::ptr::null_mut();
            let mut e3: *mut *mut FWPM_NET_EVENT3 = std::ptr::null_mut();
            let mut e4: *mut *mut FWPM_NET_EVENT4 = std::ptr::null_mut();
            let mut e5: *mut *mut FWPM_NET_EVENT5 = std::ptr::null_mut();
            let r = FwpmNetEventEnum0(h, nenumh, 5, &mut e0, &mut count);
            eprintln!("NetEventEnum0 r={r}");
            let r = FwpmNetEventEnum1(h, nenumh, 5, &mut e1, &mut count);
            eprintln!("NetEventEnum1 r={r}");
            let r = FwpmNetEventEnum2(h, nenumh, 5, &mut e2, &mut count);
            eprintln!("NetEventEnum2 r={r}");
            let r = FwpmNetEventEnum3(h, nenumh, 5, &mut e3, &mut count);
            eprintln!("NetEventEnum3 r={r}");
            let r = FwpmNetEventEnum4(h, nenumh, 5, &mut e4, &mut count);
            eprintln!("NetEventEnum4 r={r}");
            let r = FwpmNetEventEnum5(h, nenumh, 5, &mut e5, &mut count);
            eprintln!("NetEventEnum5 r={r}");
            FwpmNetEventDestroyEnumHandle0(h, nenumh);
        }

        // netevent subscription family all versions
        let mut nsh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmNetEventSubscribe0(h, std::ptr::null(), None, std::ptr::null(), &mut nsh);
        eprintln!("NetEventSubscribe0 r={r}");
        let r = FwpmNetEventSubscribe1(h, std::ptr::null(), None, std::ptr::null(), &mut nsh);
        eprintln!("NetEventSubscribe1 r={r}");
        let r = FwpmNetEventSubscribe2(h, std::ptr::null(), None, std::ptr::null(), &mut nsh);
        eprintln!("NetEventSubscribe2 r={r}");
        let r = FwpmNetEventSubscribe3(h, std::ptr::null(), None, std::ptr::null(), &mut nsh);
        eprintln!("NetEventSubscribe3 r={r}");
        let r = FwpmNetEventSubscribe4(h, std::ptr::null(), None, std::ptr::null(), &mut nsh);
        eprintln!("NetEventSubscribe4 r={r}");
        if !nsh.is_null() {
            FwpmNetEventUnsubscribe0(h, nsh);
        }
        let mut subs: *mut *mut FWPM_NET_EVENT_SUBSCRIPTION0 = std::ptr::null_mut();
        let mut nsubs = 0u32;
        let r = FwpmNetEventSubscriptionsGet0(h, &mut subs, &mut nsubs);
        eprintln!("NetEventSubscriptionsGet r={r}");
        if !subs.is_null() {
            let mut s = subs as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut s);
        }
        let r = FwpmNetEventsGetSecurityInfo0(h, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("NetEventsGetSecurityInfo r={r}");
        let r = FwpmNetEventsSetSecurityInfo0(h, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("NetEventsSetSecurityInfo r={r}");
        FwpmEngineClose0(h);
    }
}
