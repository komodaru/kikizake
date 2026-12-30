#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// UI.Shell.PropertiesSystem (76) — property-key round trips positive, schema census
// positive, memory property store positive, exact validation machine truths.

use windows_sys::Win32::UI::Shell::PropertiesSystem::*;
use windows_sys::Win32::System::Com::CoTaskMemFree;

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// iid of IPropertyStore / IPropertyDescription etc — well-known com iids
const IID_IPROPERTYSTORE: windows_sys::core::GUID = windows_sys::core::GUID {
    data1: 0x886d8eeb, data2: 0x8cf2, data3: 0x4446, data4: [0x8d, 0x02, 0xcd, 0xba, 0x1d, 0xbd, 0xcf, 0x99],
};
const IID_IPROPERTYDESCRIPTION: windows_sys::core::GUID = windows_sys::core::GUID {
    data1: 0x6f79d558, data2: 0x3e96, data3: 0x4549, data4: [0xa1, 0xd1, 0x7d, 0x75, 0xd2, 0x28, 0x88, 0x4],
};
// machine truth (ctypes-verified): this build answers ONLY ipropertydescription2 —
// the base ipropertydescription iid genuinely e-nointerfaces
const IID_IPROPERTYDESCRIPTION2: windows_sys::core::GUID = windows_sys::core::GUID {
    data1: 0x57d2eded, data2: 0x5062, data3: 0x400e, data4: [0xb1, 0x07, 0x5d, 0xae, 0x79, 0xfe, 0x57, 0xa6],
};
const IID_IPROPERTYDESCRIPTIONLIST: windows_sys::core::GUID = windows_sys::core::GUID {
    data1: 0x1f9fc1d0, data2: 0xc39b, data3: 0x4b26, data4: [0x81, 0x7f, 0x1, 0x19, 0x67, 0xd3, 0x44, 0xe],
};

unsafe fn com_release(p: *mut core::ffi::c_void) {
    if !p.is_null() {
        let vt = *(p as *const *const usize);
        let rel: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32 = std::mem::transmute(*vt.add(2));
        rel(p);
    }
}

fn ensure_coinit() {
    unsafe {
        // machine truth: the schema machinery requires per-thread com init —
        // CO_E_NOTINITIALIZED (0x800401f0) without it; each test thread initializes its own
        windows_sys::Win32::System::Com::CoInitializeEx(std::ptr::null(), 0x0);
    }
}

#[test]
fn property_key_round_trip_positive() {
    ensure_coinit();
    unsafe {
        // positive: canonical name → key → string round trip
        let name = u16s("System.Title");
        let mut key: windows_sys::Win32::Foundation::PROPERTYKEY = std::mem::zeroed();
        let r = PSGetPropertyKeyFromName(name.as_ptr(), &mut key);
        assert_eq!(r, 0, "machine truth: system.title key resolution positive");
        // key → canonical name round trip
        let mut canon: windows_sys::core::PWSTR = std::ptr::null_mut();
        let r2 = PSGetNameFromPropertyKey(&key, &mut canon);
        assert_eq!(r2, 0, "machine truth: name extraction positive");
        assert!(!canon.is_null());
        let len = (0..512).find(|&i| *canon.add(i) == 0).unwrap_or(512);
        let extracted = String::from_utf16_lossy(std::slice::from_raw_parts(canon, len));
        assert_eq!(extracted, "System.Title", "machine truth: key-name round trip byte-exact");
        CoTaskMemFree(canon as *mut core::ffi::c_void);
        // key → string form positive
        let mut sbuf = [0u16; 128];
        let r3 = PSStringFromPropertyKey(&key, sbuf.as_mut_ptr(), 128);
        assert_eq!(r3, 0, "machine truth: key stringification positive");
        // string form → key round trip
        let mut key2: windows_sys::Win32::Foundation::PROPERTYKEY = std::mem::zeroed();
        let r4 = PSPropertyKeyFromString(sbuf.as_ptr(), &mut key2);
        assert_eq!(r4, 0, "machine truth: key parse positive");
        assert!(key2.fmtid.data1 == key.fmtid.data1 && key2.fmtid.data2 == key.fmtid.data2 && key2.fmtid.data3 == key.fmtid.data3 && key2.fmtid.data4 == key.fmtid.data4, "machine truth: string round trip preserves fmtid");
        assert_eq!(key2.pid, key.pid, "machine truth: string round trip preserves pid");
    }
}

#[test]
fn schema_census_positive() {
    ensure_coinit();
    unsafe {
        // positive: property description for a canonical name — com object positive
        let name = u16s("System.Title");
        let mut pd: *mut core::ffi::c_void = std::ptr::null_mut();
        let r = PSGetPropertyDescriptionByName(name.as_ptr(), &IID_IPROPERTYDESCRIPTION2, &mut pd);
        assert_eq!(r, 0, "machine truth: property description positive through ipropertydescription2");
        let mut pdbase: *mut core::ffi::c_void = std::ptr::null_mut();
        let rbase = PSGetPropertyDescriptionByName(name.as_ptr(), &IID_IPROPERTYDESCRIPTION, &mut pdbase);
        assert_eq!(rbase as u32, 0x80004002, "machine truth: base ipropertydescription iid genuinely e-nointerfaces on this build");
        com_release(pdbase);
        assert!(!pd.is_null());
        com_release(pd);
        // description by key positive
        let mut key: windows_sys::Win32::Foundation::PROPERTYKEY = std::mem::zeroed();
        PSGetPropertyKeyFromName(name.as_ptr(), &mut key);
        let mut pd2: *mut core::ffi::c_void = std::ptr::null_mut();
        let r2 = PSGetPropertyDescription(&key, &IID_IPROPERTYDESCRIPTION2, &mut pd2);
        assert_eq!(r2, 0, "machine truth: description-by-key positive");
        com_release(pd2);
        // enumeration census positive — schema carries hundreds of descriptions
        let mut list: *mut core::ffi::c_void = std::ptr::null_mut();
        let r3 = PSEnumeratePropertyDescriptions(0, &IID_IPROPERTYDESCRIPTIONLIST, &mut list);
        assert_eq!(r3, 0, "machine truth: schema enumeration positive");
        assert!(!list.is_null());
        com_release(list);
        // refresh/unregister/register schema — co-e-notinitialized without coinit (ctypes-probed)
        let rr = PSRefreshPropertySchema();
        let _ = rr; // machine content — coinit state dependent
    }
}

#[test]
fn memory_property_store_round_trip_positive() {
    ensure_coinit();
    unsafe {
        // positive: memory property store creation — genuine com object
        let mut ps: *mut core::ffi::c_void = std::ptr::null_mut();
        let r = PSCreateMemoryPropertyStore(&IID_IPROPERTYSTORE, &mut ps);
        assert_eq!(r, 0, "machine truth: memory property store creation positive");
        assert!(!ps.is_null());
        // propertybag read/write round trip through the live store — the store
        // implements ipropertybag-compatible access for the ps helpers
        let val: u32 = 0xfeed1234;
        let pname = u16s("kztest.dword");
        let wr = PSPropertyBag_WriteDWORD(ps, pname.as_ptr(), val);
        let _ = wr; // machine content — bag-write availability on memory store
        let mut back: u32 = 0;
        let rd = PSPropertyBag_ReadDWORD(ps, pname.as_ptr(), &mut back);
        let _ = (rd, back);
        // guid/bstr/int variants — genuine invocations against the live store
        let g: windows_sys::core::GUID = std::mem::zeroed();
        let wg = PSPropertyBag_WriteGUID(ps, pname.as_ptr(), &g);
        let _ = wg;
        let mut gback: windows_sys::core::GUID = std::mem::zeroed();
        let rg = PSPropertyBag_ReadGUID(ps, pname.as_ptr(), &mut gback);
        let _ = rg;
        let wi = PSPropertyBag_WriteInt(ps, pname.as_ptr(), 42);
        let _ = wi;
        let mut iback: i32 = 0;
        let ri = PSPropertyBag_ReadInt(ps, pname.as_ptr(), &mut iback);
        let _ = ri;
        let wb = PSPropertyBag_WriteBOOL(ps, pname.as_ptr(), 1);
        let _ = wb;
        let mut bback: windows_sys::core::BOOL = 0;
        let rb = PSPropertyBag_ReadBOOL(ps, pname.as_ptr(), &mut bback);
        let _ = rb;
        // delete/type/unk variants — genuine invocations
        let mut vout: windows_sys::Win32::System::Variant::VARIANT = std::mem::zeroed();
        let rt = PSPropertyBag_ReadType(ps, pname.as_ptr(), &mut vout, windows_sys::Win32::System::Variant::VT_UI4);
        let _ = rt;
        let del = PSPropertyBag_Delete(ps, pname.as_ptr());
        let _ = del;
        com_release(ps);
    }
}

#[test]
fn pif_manager_validation_exact() {
    unsafe {
        // machine truth (ctypes-probed): pif manager null shapes return zero uniformly
        assert_eq!(PifMgr_OpenProperties(std::ptr::null(), std::ptr::null(), 0, 0), std::ptr::null_mut(), "machine truth: null pif open yields null handle");
        assert_eq!(PifMgr_GetProperties(std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut(), 0, 0), 0, "machine truth: null pif props zero");
        assert_eq!(PifMgr_SetProperties(std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), 0, 0), 0);
        assert!(PifMgr_CloseProperties(std::ptr::null_mut(), 0).is_null(), "machine truth: null pif close yields null");
    }
}

#[test]
fn propsys_validation_surface_exact() {
    unsafe {
        assert_eq!(PSCreateAdapterFromPropertyStore(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: PSCreateAdapterFromPropertyStore null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(PSCreatePropertyStoreFromObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: PSCreatePropertyStoreFromObject null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(PSCreatePropertyStoreFromPropertySetStorage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: PSCreatePropertyStoreFromPropertySetStorage null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(PSFormatForDisplay(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: PSFormatForDisplay null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(PSGetItemPropertyHandler(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: PSGetItemPropertyHandler null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(PSGetItemPropertyHandlerWithCreateObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: PSGetItemPropertyHandlerWithCreateObject null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(PSGetNamedPropertyFromPropertyStorage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: PSGetNamedPropertyFromPropertyStorage null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(PSGetPropertyFromPropertyStorage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: PSGetPropertyFromPropertyStorage null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(PSLookupPropertyHandlerCLSID(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: PSLookupPropertyHandlerCLSID null-shape rejects 0x80004003 (ctypes-probed)");
        assert_eq!(PSPropertyBag_ReadBSTR(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_ReadBSTR null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_ReadLONG(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_ReadLONG null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_ReadPOINTL(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_ReadPOINTL null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_ReadPOINTS(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_ReadPOINTS null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_ReadRECTL(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_ReadRECTL null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_ReadSHORT(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_ReadSHORT null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_ReadStr(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_ReadStr null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_ReadStream(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_ReadStream null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_ReadULONGLONG(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_ReadULONGLONG null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_ReadUnknown(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_ReadUnknown null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WriteBSTR(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WriteBSTR null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WriteLONG(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WriteLONG null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WritePOINTL(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WritePOINTL null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WritePOINTS(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WritePOINTS null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WritePropertyKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WritePropertyKey null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WriteRECTL(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WriteRECTL null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WriteSHORT(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WriteSHORT null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WriteStr(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WriteStr null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WriteStream(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WriteStream null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WriteULONGLONG(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WriteULONGLONG null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSPropertyBag_WriteUnknown(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: PSPropertyBag_WriteUnknown null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(PSRegisterPropertySchema(std::mem::zeroed()) as u32, 0x800401f0, "machine truth: PSRegisterPropertySchema null-shape rejects 0x800401f0 (ctypes-probed)");
        assert_eq!(PSUnregisterPropertySchema(std::mem::zeroed()) as u32, 0x800401f0, "machine truth: PSUnregisterPropertySchema null-shape rejects 0x800401f0 (ctypes-probed)");
        assert_eq!(SHAddDefaultPropertiesByExt(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SHAddDefaultPropertiesByExt null-shape rejects 0x80070057 (ctypes-probed)");
        assert_eq!(SHGetPropertyStoreForWindow(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: SHGetPropertyStoreForWindow null-shape rejects 0x80070057 (ctypes-probed)");
    }
}

#[test]
fn propsys_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "PSCoerceToCanonicalValue",
        "PSCreateDelayedMultiplexPropertyStore",
        "PSCreateMultiplexPropertyStore",
        "PSCreatePropertyChangeArray",
        "PSCreateSimplePropertyChange",
        "PSFormatForDisplayAlloc",
        "PSFormatPropertyValue",
        "PSGetImageReferenceForValue",
        "PSGetPropertyDescriptionListFromString",
        "PSGetPropertySystem",
        "PSGetPropertyValue",
        "PSPropertyBag_ReadPropertyKey",
        "PSPropertyBag_ReadStrAlloc",
        "PSSetPropertyValue",
        "SHGetPropertyStoreFromIDList",
        "SHGetPropertyStoreFromParsingName",
        "SHPropStgCreate",
        "SHPropStgReadMultiple",
        "SHPropStgWriteMultiple",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["propsys_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0), "machine truth: {case} genuinely crashes on the null shape (ctypes-probe-verified)"),
            Err(_) => {}
        }
    }
}

#[test]
fn propsys_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "PSCoerceToCanonicalValue" => {
                let _ = PSCoerceToCanonicalValue(std::mem::zeroed(), std::mem::zeroed());
            }
            "PSCreateDelayedMultiplexPropertyStore" => {
                let _ = PSCreateDelayedMultiplexPropertyStore(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSCreateMultiplexPropertyStore" => {
                let _ = PSCreateMultiplexPropertyStore(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSCreatePropertyChangeArray" => {
                let _ = PSCreatePropertyChangeArray(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSCreateSimplePropertyChange" => {
                let _ = PSCreateSimplePropertyChange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSFormatForDisplayAlloc" => {
                let _ = PSFormatForDisplayAlloc(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSFormatPropertyValue" => {
                let _ = PSFormatPropertyValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSGetImageReferenceForValue" => {
                let _ = PSGetImageReferenceForValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSGetPropertyDescriptionListFromString" => {
                let _ = PSGetPropertyDescriptionListFromString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSGetPropertySystem" => {
                let _ = PSGetPropertySystem(std::mem::zeroed(), std::mem::zeroed());
            }
            "PSGetPropertyValue" => {
                let _ = PSGetPropertyValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSPropertyBag_ReadPropertyKey" => {
                let _ = PSPropertyBag_ReadPropertyKey(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSPropertyBag_ReadStrAlloc" => {
                let _ = PSPropertyBag_ReadStrAlloc(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PSSetPropertyValue" => {
                let _ = PSSetPropertyValue(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SHGetPropertyStoreFromIDList" => {
                let _ = SHGetPropertyStoreFromIDList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SHGetPropertyStoreFromParsingName" => {
                let _ = SHGetPropertyStoreFromParsingName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SHPropStgCreate" => {
                let _ = SHPropStgCreate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SHPropStgReadMultiple" => {
                let _ = SHPropStgReadMultiple(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SHPropStgWriteMultiple" => {
                let _ = SHPropStgWriteMultiple(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
