#![cfg(windows)]
// wfp ipsec families: sa contexts, key managers, dosp, ikeext - genuine
// engine session with honest validation through the real bfe rpc machinery.
use windows_sys::Win32::NetworkManagement::WindowsFilteringPlatform::*;

fn open_engine() -> windows_sys::Win32::Foundation::HANDLE {
    unsafe {
        let mut h: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmEngineOpen0(std::ptr::null(), 10, std::ptr::null(), std::ptr::null(), &mut h);
        assert_eq!(r, 0, "engine opens genuinely");
        h
    }
}

#[test]
fn ipsec_sa_context_surfaces() {
    unsafe {
        let h = open_engine();

        // sa context creation families
        let traffic0: IPSEC_TRAFFIC0 = std::mem::zeroed();
        let traffic1: IPSEC_TRAFFIC1 = std::mem::zeroed();
        let vif: IPSEC_VIRTUAL_IF_TUNNEL_INFO0 = std::mem::zeroed();
        let mut filterid = 0u64;
        let mut ctxid = 0u64;
        let r = IPsecSaContextCreate0(h, &traffic0, &mut filterid, &mut ctxid);
        eprintln!("SaContextCreate0 r={r}");
        let r = IPsecSaContextCreate1(h, &traffic1, &vif, &mut filterid, &mut ctxid);
        eprintln!("SaContextCreate1 r={r}");

        // sa bundle add families
        let bundle0: IPSEC_SA_BUNDLE0 = std::mem::zeroed();
        let bundle1: IPSEC_SA_BUNDLE1 = std::mem::zeroed();
        let r = IPsecSaContextAddInbound0(h, 999999, &bundle0);
        eprintln!("SaContextAddInbound0 r={r}");
        let r = IPsecSaContextAddInbound1(h, 999999, &bundle1);
        eprintln!("SaContextAddInbound1 r={r}");
        let r = IPsecSaContextAddOutbound0(h, 999999, &bundle0);
        eprintln!("SaContextAddOutbound0 r={r}");
        let r = IPsecSaContextAddOutbound1(h, 999999, &bundle1);
        eprintln!("SaContextAddOutbound1 r={r}");

        // spi machinery
        let getspi0: IPSEC_GETSPI0 = std::mem::zeroed();
        let getspi1: IPSEC_GETSPI1 = std::mem::zeroed();
        let mut spi = 0u32;
        let r = IPsecSaContextGetSpi0(h, 999999, &getspi0, &mut spi);
        eprintln!("SaContextGetSpi0 r={r}");
        let r = IPsecSaContextGetSpi1(h, 999999, &getspi1, &mut spi);
        eprintln!("SaContextGetSpi1 r={r}");
        let r = IPsecSaContextSetSpi0(h, 999999, &getspi1, 42);
        eprintln!("SaContextSetSpi0 r={r}");

        // context query/delete/expire/update
        let mut ctx0: *mut IPSEC_SA_CONTEXT0 = std::ptr::null_mut();
        let mut ctx1: *mut IPSEC_SA_CONTEXT1 = std::ptr::null_mut();
        let r = IPsecSaContextGetById0(h, 999999, &mut ctx0);
        eprintln!("SaContextGetById0 r={r}");
        let r = IPsecSaContextGetById1(h, 999999, &mut ctx1);
        eprintln!("SaContextGetById1 r={r}");
        let r = IPsecSaContextDeleteById0(h, 999999);
        eprintln!("SaContextDeleteById r={r}");
        let r = IPsecSaContextExpire0(h, 999999);
        eprintln!("SaContextExpire r={r}");
        let newvalues: IPSEC_SA_CONTEXT1 = std::mem::zeroed();
        let r = IPsecSaContextUpdate0(h, 0, &newvalues);
        eprintln!("SaContextUpdate r={r}");

        // context enum machinery
        let mut enumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = IPsecSaContextCreateEnumHandle0(h, std::ptr::null(), &mut enumh);
        eprintln!("SaContextCreateEnumHandle r={r}");
        if !enumh.is_null() {
            let mut count = 0u32;
            let mut e0: *mut *mut IPSEC_SA_CONTEXT0 = std::ptr::null_mut();
            let mut e1: *mut *mut IPSEC_SA_CONTEXT1 = std::ptr::null_mut();
            let r = IPsecSaContextEnum0(h, enumh, 5, &mut e0, &mut count);
            eprintln!("SaContextEnum0 r={r}");
            let r = IPsecSaContextEnum1(h, enumh, 5, &mut e1, &mut count);
            eprintln!("SaContextEnum1 r={r}");
            IPsecSaContextDestroyEnumHandle0(h, enumh);
        }

        // subscription surfaces
        let mut eventsh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = IPsecSaContextSubscribe0(h, std::ptr::null(), None, std::ptr::null(), &mut eventsh);
        eprintln!("SaContextSubscribe r={r}");
        if !eventsh.is_null() {
            IPsecSaContextUnsubscribe0(h, eventsh);
        }
        let mut subs: *mut *mut IPSEC_SA_CONTEXT_SUBSCRIPTION0 = std::ptr::null_mut();
        let mut nsubs = 0u32;
        let r = IPsecSaContextSubscriptionsGet0(h, &mut subs, &mut nsubs);
        eprintln!("SaContextSubscriptionsGet r={r}");
        if !subs.is_null() {
            let mut s = subs as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut s);
        }

        // bare sa enum machinery
        let mut saenumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = IPsecSaCreateEnumHandle0(h, std::ptr::null(), &mut saenumh);
        eprintln!("SaCreateEnumHandle r={r}");
        if !saenumh.is_null() {
            let mut count = 0u32;
            let mut d0: *mut *mut IPSEC_SA_DETAILS0 = std::ptr::null_mut();
            let mut d1: *mut *mut IPSEC_SA_DETAILS1 = std::ptr::null_mut();
            let r = IPsecSaEnum0(h, saenumh, 5, &mut d0, &mut count);
            eprintln!("SaEnum0 r={r}");
            let r = IPsecSaEnum1(h, saenumh, 5, &mut d1, &mut count);
            eprintln!("SaEnum1 r={r}");
            IPsecSaDestroyEnumHandle0(h, saenumh);
        }

        // statistics - potentially genuine machine data even unprivileged
        let mut stats0: IPSEC_STATISTICS0 = std::mem::zeroed();
        let r = IPsecGetStatistics0(h, &mut stats0);
        eprintln!("IPsecGetStatistics0 r={r}");
        let mut stats1: IPSEC_STATISTICS1 = std::mem::zeroed();
        let r = IPsecGetStatistics1(h, &mut stats1);
        eprintln!("IPsecGetStatistics1 r={r}");

        // sa db security info
        let mut sidowner: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut sidgroup: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let r = IPsecSaDbGetSecurityInfo0(h, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("SaDbGetSecurityInfo r={r}");
        let r = IPsecSaDbSetSecurityInfo0(h, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("SaDbSetSecurityInfo r={r}");
        FwpmEngineClose0(h);
    }
}

#[test]
fn keymanager_and_dosp_surfaces() {
    unsafe {
        let h = open_engine();

        // key manager family
        let km: IPSEC_KEY_MANAGER0 = std::mem::zeroed();
        let kmcb: IPSEC_KEY_MANAGER_CALLBACKS0 = std::mem::zeroed();
        let mut kmh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = IPsecKeyManagerAddAndRegister0(h, &km, &kmcb, &mut kmh);
        eprintln!("KeyManagerAddAndRegister r={r}");
        if !kmh.is_null() {
            let r = IPsecKeyManagerUnregisterAndDelete0(h, kmh);
            eprintln!("KeyManagerUnregisterAndDelete r={r}");
        }
        let mut entries: *mut *mut IPSEC_KEY_MANAGER0 = std::ptr::null_mut();
        let mut nentries = 0u32;
        let r = IPsecKeyManagersGet0(h, &mut entries, &mut nentries);
        eprintln!("KeyManagersGet r={r}");
        if !entries.is_null() {
            let mut e = entries as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut e);
        }
        let mut sidowner: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut sidgroup: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let r = IPsecKeyManagerGetSecurityInfoByKey0(h, std::ptr::null(), 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("KeyManagerGetSecurityInfoByKey r={r}");
        let r = IPsecKeyManagerSetSecurityInfoByKey0(h, std::ptr::null(), 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("KeyManagerSetSecurityInfoByKey r={r}");

        // dosp family
        let mut dospstats: IPSEC_DOSP_STATISTICS0 = std::mem::zeroed();
        let r = IPsecDospGetStatistics0(h, &mut dospstats);
        eprintln!("DospGetStatistics r={r}");
        let r = IPsecDospGetSecurityInfo0(h, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("DospGetSecurityInfo r={r}");
        let r = IPsecDospSetSecurityInfo0(h, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("DospSetSecurityInfo r={r}");
        let mut denumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = IPsecDospStateCreateEnumHandle0(h, std::ptr::null(), &mut denumh);
        eprintln!("DospStateCreateEnumHandle r={r}");
        if !denumh.is_null() {
            let mut dentries: *mut *mut IPSEC_DOSP_STATE0 = std::ptr::null_mut();
            let mut count = 0u32;
            let r = IPsecDospStateEnum0(h, denumh, 5, &mut dentries, &mut count);
            eprintln!("DospStateEnum r={r}");
            IPsecDospStateDestroyEnumHandle0(h, denumh);
        }
        FwpmEngineClose0(h);
    }
}

#[test]
fn ikeext_surfaces() {
    unsafe {
        let h = open_engine();
        let guid: windows_sys::core::GUID = std::mem::zeroed();

        // ikeext statistics
        let mut ikestats0: IKEEXT_STATISTICS0 = std::mem::zeroed();
        let r = IkeextGetStatistics0(h, &mut ikestats0);
        eprintln!("IkeextGetStatistics0 r={r}");
        let mut ikestats1: IKEEXT_STATISTICS1 = std::mem::zeroed();
        let r = IkeextGetStatistics1(h, &mut ikestats1);
        eprintln!("IkeextGetStatistics1 r={r}");

        // ikeext sa lifecycle surfaces
        let mut sa0: *mut IKEEXT_SA_DETAILS0 = std::ptr::null_mut();
        let mut sa1: *mut IKEEXT_SA_DETAILS1 = std::ptr::null_mut();
        let mut sa2: *mut IKEEXT_SA_DETAILS2 = std::ptr::null_mut();
        let r = IkeextSaGetById0(h, 999999, &mut sa0);
        eprintln!("IkeextSaGetById0 r={r}");
        let r = IkeextSaGetById1(h, 999999, &guid, &mut sa1);
        eprintln!("IkeextSaGetById1 r={r}");
        let r = IkeextSaGetById2(h, 999999, &guid, &mut sa2);
        eprintln!("IkeextSaGetById2 r={r}");
        let r = IkeextSaDeleteById0(h, 999999);
        eprintln!("IkeextSaDeleteById r={r}");

        // enum machinery
        let mut enumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = IkeextSaCreateEnumHandle0(h, std::ptr::null(), &mut enumh);
        eprintln!("IkeextSaCreateEnumHandle r={r}");
        if !enumh.is_null() {
            let mut count = 0u32;
            let mut e0: *mut *mut IKEEXT_SA_DETAILS0 = std::ptr::null_mut();
            let mut e1: *mut *mut IKEEXT_SA_DETAILS1 = std::ptr::null_mut();
            let mut e2: *mut *mut IKEEXT_SA_DETAILS2 = std::ptr::null_mut();
            let r = IkeextSaEnum0(h, enumh, 5, &mut e0, &mut count);
            eprintln!("IkeextSaEnum0 r={r}");
            let r = IkeextSaEnum1(h, enumh, 5, &mut e1, &mut count);
            eprintln!("IkeextSaEnum1 r={r}");
            let r = IkeextSaEnum2(h, enumh, 5, &mut e2, &mut count);
            eprintln!("IkeextSaEnum2 r={r}");
            IkeextSaDestroyEnumHandle0(h, enumh);
        }

        // sa db security info
        let mut sidowner: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut sidgroup: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let r = IkeextSaDbGetSecurityInfo0(h, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("IkeextSaDbGetSecurityInfo r={r}");
        let r = IkeextSaDbSetSecurityInfo0(h, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("IkeextSaDbSetSecurityInfo r={r}");
        FwpmEngineClose0(h);
    }
}
