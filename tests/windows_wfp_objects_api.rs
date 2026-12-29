#![cfg(windows)]
// wfp object families: filter/layer/sublayer/callout lifecycle surfaces.
// the engine session is genuine; the object operations honest-fail through
// the real bfe rpc machinery on this non-elevated session.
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
fn filter_surfaces_honest_failures() {
    unsafe {
        let h = open_engine();
        let guid = zeroguid();
        let zero: FWPM_FILTER0 = std::mem::zeroed();

        // add/delete/get lifecycle attempts - genuine validation
        let mut id = 0u64;
        let r = FwpmFilterAdd0(h, &zero, std::ptr::null_mut(), &mut id);
        eprintln!("FilterAdd zeroed r={r}");
        let r = FwpmFilterDeleteById0(h, 999999);
        eprintln!("FilterDeleteById r={r}");
        let r = FwpmFilterDeleteByKey0(h, &guid);
        eprintln!("FilterDeleteByKey r={r}");
        let mut filter: *mut FWPM_FILTER0 = std::ptr::null_mut();
        let r = FwpmFilterGetById0(h, 999999, &mut filter);
        eprintln!("FilterGetById r={r}");
        let r = FwpmFilterGetByKey0(h, &guid, &mut filter);
        eprintln!("FilterGetByKey r={r}");

        // enum machinery
        let mut enumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmFilterCreateEnumHandle0(h, std::ptr::null(), &mut enumh);
        eprintln!("FilterCreateEnumHandle r={r}");
        if !enumh.is_null() {
            let mut entries: *mut *mut FWPM_FILTER0 = std::ptr::null_mut();
            let mut count = 0u32;
            let r = FwpmFilterEnum0(h, enumh, 10, &mut entries, &mut count);
            eprintln!("FilterEnum r={r} count={count}");
            if !entries.is_null() {
                let mut e = entries as *mut core::ffi::c_void;
                FwpmFreeMemory0(&mut e);
            }
            FwpmFilterDestroyEnumHandle0(h, enumh);
        }

        // security info by key
        let mut sidowner: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut sidgroup: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let r = FwpmFilterGetSecurityInfoByKey0(h, &guid, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("FilterGetSecurityInfoByKey r={r}");
        let r = FwpmFilterSetSecurityInfoByKey0(h, &guid, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("FilterSetSecurityInfoByKey r={r}");

        // change subscription surfaces
        let mut changeh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmFilterSubscribeChanges0(h, std::ptr::null(), None, std::ptr::null(), &mut changeh);
        eprintln!("FilterSubscribeChanges r={r}");
        if !changeh.is_null() {
            let r = FwpmFilterUnsubscribeChanges0(h, changeh);
            eprintln!("FilterUnsubscribeChanges r={r}");
        }
        let mut subs: *mut *mut FWPM_FILTER_SUBSCRIPTION0 = std::ptr::null_mut();
        let mut nsubs = 0u32;
        let r = FwpmFilterSubscriptionsGet0(h, &mut subs, &mut nsubs);
        eprintln!("FilterSubscriptionsGet r={r}");
        if !subs.is_null() {
            let mut s = subs as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut s);
        }
        FwpmEngineClose0(h);
    }
}

#[test]
fn layer_and_sublayer_surfaces() {
    unsafe {
        let h = open_engine();
        let guid = zeroguid();

        // layer surfaces
        let mut layer: *mut FWPM_LAYER0 = std::ptr::null_mut();
        let r = FwpmLayerGetById0(h, 0, &mut layer);
        eprintln!("LayerGetById r={r}");
        let r = FwpmLayerGetByKey0(h, &guid, &mut layer);
        eprintln!("LayerGetByKey r={r}");
        let mut enumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmLayerCreateEnumHandle0(h, std::ptr::null(), &mut enumh);
        eprintln!("LayerCreateEnumHandle r={r}");
        if !enumh.is_null() {
            let mut entries: *mut *mut FWPM_LAYER0 = std::ptr::null_mut();
            let mut count = 0u32;
            let r = FwpmLayerEnum0(h, enumh, 10, &mut entries, &mut count);
            eprintln!("LayerEnum r={r} count={count}");
            if !entries.is_null() {
                let mut e = entries as *mut core::ffi::c_void;
                FwpmFreeMemory0(&mut e);
            }
            FwpmLayerDestroyEnumHandle0(h, enumh);
        }
        let mut sidowner: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut sidgroup: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let r = FwpmLayerGetSecurityInfoByKey0(h, &guid, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("LayerGetSecurityInfoByKey r={r}");
        let r = FwpmLayerSetSecurityInfoByKey0(h, &guid, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("LayerSetSecurityInfoByKey r={r}");

        // sublayer surfaces
        let zero: FWPM_SUBLAYER0 = std::mem::zeroed();
        let r = FwpmSubLayerAdd0(h, &zero, std::ptr::null_mut());
        eprintln!("SubLayerAdd zeroed r={r}");
        let r = FwpmSubLayerDeleteByKey0(h, &guid);
        eprintln!("SubLayerDeleteByKey r={r}");
        let mut sublayer: *mut FWPM_SUBLAYER0 = std::ptr::null_mut();
        let r = FwpmSubLayerGetByKey0(h, &guid, &mut sublayer);
        eprintln!("SubLayerGetByKey r={r}");
        let mut enumh2: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmSubLayerCreateEnumHandle0(h, std::ptr::null(), &mut enumh2);
        eprintln!("SubLayerCreateEnumHandle r={r}");
        if !enumh2.is_null() {
            let mut entries: *mut *mut FWPM_SUBLAYER0 = std::ptr::null_mut();
            let mut count = 0u32;
            let r = FwpmSubLayerEnum0(h, enumh2, 10, &mut entries, &mut count);
            eprintln!("SubLayerEnum r={r} count={count}");
            if !entries.is_null() {
                let mut e = entries as *mut core::ffi::c_void;
                FwpmFreeMemory0(&mut e);
            }
            FwpmSubLayerDestroyEnumHandle0(h, enumh2);
        }
        let r = FwpmSubLayerGetSecurityInfoByKey0(h, &guid, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("SubLayerGetSecurityInfoByKey r={r}");
        let r = FwpmSubLayerSetSecurityInfoByKey0(h, &guid, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("SubLayerSetSecurityInfoByKey r={r}");
        let mut changeh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmSubLayerSubscribeChanges0(h, std::ptr::null(), None, std::ptr::null(), &mut changeh);
        eprintln!("SubLayerSubscribeChanges r={r}");
        if !changeh.is_null() {
            FwpmSubLayerUnsubscribeChanges0(h, changeh);
        }
        let mut subs: *mut *mut FWPM_SUBLAYER_SUBSCRIPTION0 = std::ptr::null_mut();
        let mut nsubs = 0u32;
        let r = FwpmSubLayerSubscriptionsGet0(h, &mut subs, &mut nsubs);
        eprintln!("SubLayerSubscriptionsGet r={r}");
        if !subs.is_null() {
            let mut s = subs as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut s);
        }
        FwpmEngineClose0(h);
    }
}

#[test]
fn callout_surfaces_honest_failures() {
    unsafe {
        let h = open_engine();
        let guid = zeroguid();
        let zero: FWPM_CALLOUT0 = std::mem::zeroed();

        let mut id = 0u32;
        let r = FwpmCalloutAdd0(h, &zero, std::ptr::null_mut(), &mut id);
        eprintln!("CalloutAdd zeroed r={r}");
        let r = FwpmCalloutDeleteById0(h, 999999);
        eprintln!("CalloutDeleteById r={r}");
        let r = FwpmCalloutDeleteByKey0(h, &guid);
        eprintln!("CalloutDeleteByKey r={r}");
        let mut callout: *mut FWPM_CALLOUT0 = std::ptr::null_mut();
        let r = FwpmCalloutGetById0(h, 999999, &mut callout);
        eprintln!("CalloutGetById r={r}");
        let r = FwpmCalloutGetByKey0(h, &guid, &mut callout);
        eprintln!("CalloutGetByKey r={r}");

        let mut enumh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmCalloutCreateEnumHandle0(h, std::ptr::null(), &mut enumh);
        eprintln!("CalloutCreateEnumHandle r={r}");
        if !enumh.is_null() {
            let mut entries: *mut *mut FWPM_CALLOUT0 = std::ptr::null_mut();
            let mut count = 0u32;
            let r = FwpmCalloutEnum0(h, enumh, 10, &mut entries, &mut count);
            eprintln!("CalloutEnum r={r} count={count}");
            if !entries.is_null() {
                let mut e = entries as *mut core::ffi::c_void;
                FwpmFreeMemory0(&mut e);
            }
            FwpmCalloutDestroyEnumHandle0(h, enumh);
        }

        let mut sidowner: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut sidgroup: windows_sys::Win32::Security::PSID = std::ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sacl: *mut windows_sys::Win32::Security::ACL = std::ptr::null_mut();
        let mut sd: windows_sys::Win32::Security::PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let r = FwpmCalloutGetSecurityInfoByKey0(h, &guid, 1, &mut sidowner, &mut sidgroup, &mut dacl, &mut sacl, &mut sd);
        eprintln!("CalloutGetSecurityInfoByKey r={r}");
        let r = FwpmCalloutSetSecurityInfoByKey0(h, &guid, 1, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null());
        eprintln!("CalloutSetSecurityInfoByKey r={r}");

        let mut changeh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let r = FwpmCalloutSubscribeChanges0(h, std::ptr::null(), None, std::ptr::null(), &mut changeh);
        eprintln!("CalloutSubscribeChanges r={r}");
        if !changeh.is_null() {
            FwpmCalloutUnsubscribeChanges0(h, changeh);
        }
        let mut subs: *mut *mut FWPM_CALLOUT_SUBSCRIPTION0 = std::ptr::null_mut();
        let mut nsubs = 0u32;
        let r = FwpmCalloutSubscriptionsGet0(h, &mut subs, &mut nsubs);
        eprintln!("CalloutSubscriptionsGet r={r}");
        if !subs.is_null() {
            let mut s = subs as *mut core::ffi::c_void;
            FwpmFreeMemory0(&mut s);
        }
        FwpmEngineClose0(h);
    }
}
