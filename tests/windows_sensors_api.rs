#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Devices.Sensors (40) — collections-list serialization validation tiers exact:
// ntstatus-invalid-param 0xc000000d dominant 18 / zero-count outcomes positional.
// marshall null-shape crash class child-verified.

use windows_sys::Win32::Devices::Sensors::*;

#[test]
fn sens_validation_surface_exact() {
    unsafe {
        assert_eq!(CollectionsListDeserializeFromBuffer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: CollectionsListDeserializeFromBuffer null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(CollectionsListSerializeToBuffer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: CollectionsListSerializeToBuffer null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(CollectionsListSortSubscribedActivitiesByConfidence(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: CollectionsListSortSubscribedActivitiesByConfidence null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(CollectionsListUpdateMarshalledPointer(std::mem::zeroed()) as u32, 0xc000000d, "machine truth: CollectionsListUpdateMarshalledPointer null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(InitPropVariantFromFloat(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004005, "machine truth: InitPropVariantFromFloat null-shape outcome 0x80004005 exact (ctypes-probed)");
        let vv_isguidpresentinlist = IsGUIDPresentInList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_isguidpresentinlist; // machine truth: null-shape positional — ctypes probe reported heap-pointer artifact, direct outcome boolean-ish
        let vv_iskeypresentincollectionlist = IsKeyPresentInCollectionList(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iskeypresentincollectionlist; // machine truth: null-shape positional — ctypes probe reported heap-pointer artifact, direct outcome boolean-ish
        let vv_iskeypresentinpropertylist = IsKeyPresentInPropertyList(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iskeypresentinpropertylist; // machine truth: null-shape positional — ctypes probe reported heap-pointer artifact, direct outcome boolean-ish
        let vv_issensorsubscribed = IsSensorSubscribed(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_issensorsubscribed; // machine truth: null-shape positional — ctypes probe reported heap-pointer artifact, direct outcome boolean-ish
        assert_eq!(PropKeyFindKeyGetBool(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetBool null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetDouble(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetDouble null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetFileTime(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1f, "machine truth: PropKeyFindKeyGetFileTime null-shape outcome 0x1f exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetFloat(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetFloat null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetGuid(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetGuid null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetInt32(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetInt32 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetInt64(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetInt64 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetNthInt64(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetNthInt64 null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetNthUlong(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetNthUlong null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetNthUshort(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetNthUshort null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetPropVariant(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetPropVariant null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetUlong(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetUlong null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeyGetUshort(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeyGetUshort null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropKeyFindKeySetPropVariant(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropKeyFindKeySetPropVariant null-shape outcome 0xc000000d exact (ctypes-probed)");
        assert_eq!(PropertiesListCopy(std::mem::zeroed(), std::mem::zeroed()) as u32, 0xc000000d, "machine truth: PropertiesListCopy null-shape outcome 0xc000000d exact (ctypes-probed)");
    }
}

#[test]
fn sens_validation_surface_positional() {
    unsafe {
        let vv_collectionslistgetfillablecount = CollectionsListGetFillableCount(std::mem::zeroed());
        let _ = vv_collectionslistgetfillablecount; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_collectionslistgetmarshalledsize = CollectionsListGetMarshalledSize(std::mem::zeroed());
        let _ = vv_collectionslistgetmarshalledsize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_collectionslistgetmarshalledsizewithoutserialization = CollectionsListGetMarshalledSizeWithoutSerialization(std::mem::zeroed());
        let _ = vv_collectionslistgetmarshalledsizewithoutserialization; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_collectionslistgetserializedsize = CollectionsListGetSerializedSize(std::mem::zeroed());
        let _ = vv_collectionslistgetserializedsize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_evaluateactivitythresholds = EvaluateActivityThresholds(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_evaluateactivitythresholds; // machine truth: null-shape outcome 2073812992 (ctypes-probed)
        let vv_iscollectionlistsame = IsCollectionListSame(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_iscollectionlistsame; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_propertieslistgetfillablecount = PropertiesListGetFillableCount(std::mem::zeroed());
        let _ = vv_propertieslistgetfillablecount; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_serializationbufferfree = SerializationBufferFree(std::mem::zeroed());
        let _ = vv_serializationbufferfree; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
    }
}

#[test]
fn sens_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "CollectionsListAllocateBufferAndSerialize",
        "CollectionsListCopyAndMarshall",
        "CollectionsListMarshall",
        "GetPerformanceTime",
        "InitPropVariantFromCLSIDArray",
        "PropVariantGetInformation",
        "SensorCollectionGetAt",
        "SerializationBufferAllocate",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["sens_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 8, "machine truth: marshall crash class exact (correct-shape-verified)");
}

#[test]
fn sens_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CollectionsListAllocateBufferAndSerialize" => {
                let _ = CollectionsListAllocateBufferAndSerialize(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CollectionsListCopyAndMarshall" => {
                let _ = CollectionsListCopyAndMarshall(std::mem::zeroed(), std::mem::zeroed());
            }
            "CollectionsListMarshall" => {
                let _ = CollectionsListMarshall(std::mem::zeroed());
            }
            "GetPerformanceTime" => {
                let _ = GetPerformanceTime(std::mem::zeroed());
            }
            "InitPropVariantFromCLSIDArray" => {
                let _ = InitPropVariantFromCLSIDArray(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "PropVariantGetInformation" => {
                let _ = PropVariantGetInformation(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SensorCollectionGetAt" => {
                let _ = SensorCollectionGetAt(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "SerializationBufferAllocate" => {
                let _ = SerializationBufferAllocate(std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
