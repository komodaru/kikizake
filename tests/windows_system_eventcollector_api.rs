#![cfg(windows)]

use windows_sys::Win32::System::EventCollector::{
    EcClose, EcDeleteSubscription, EcEnumNextSubscription, EcGetObjectArrayProperty,
    EcGetObjectArraySize, EcGetSubscriptionProperty, EcGetSubscriptionRunTimeStatus,
    EcInsertObjectArrayElement, EcOpenSubscription, EcOpenSubscriptionEnum,
    EcRemoveObjectArrayElement, EcRetrySubscription, EcSaveSubscription, EcSetObjectArrayProperty,
    EcSetSubscriptionProperty, EcSubscriptionDescription, EcSubscriptionRunTimeStatusActive,
    EC_OPEN_EXISTING, EC_READ_ACCESS, EC_VARIANT,
};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[test]
fn event_collector_enumeration_and_invalid_handle_error_paths_execute() {
    unsafe {
        let enumeration = EcOpenSubscriptionEnum(0);
        if enumeration != 0 {
            let mut name_buffer = [0u16; 256];
            let mut used = 0;
            while EcEnumNextSubscription(
                enumeration,
                u32::try_from(name_buffer.len()).unwrap(),
                name_buffer.as_mut_ptr(),
                &raw mut used,
            ) != 0
            {
                assert!(used <= name_buffer.len() as u32);
                name_buffer.fill(0);
            }
        }

        let missing = wide("kikizake-no-such-subscription");
        assert_eq!(
            EcOpenSubscription(missing.as_ptr(), EC_READ_ACCESS, EC_OPEN_EXISTING),
            0
        );
        assert_eq!(EcDeleteSubscription(missing.as_ptr(), 0), 0);

        let wrong = enumeration;
        let mut value = EC_VARIANT::default();
        let mut used = 0;
        if wrong != 0 {
            assert_eq!(
                EcGetSubscriptionProperty(
                    wrong,
                    EcSubscriptionDescription,
                    0,
                    0,
                    &raw mut value,
                    &raw mut used,
                ),
                0
            );
            assert_eq!(
                EcSetSubscriptionProperty(wrong, EcSubscriptionDescription, 0, &raw mut value),
                0
            );
            assert_eq!(EcSaveSubscription(wrong, 0), 0);
            let mut size = 0;
            assert_eq!(EcGetObjectArraySize(wrong, &raw mut size), 0);
            assert_eq!(
                EcGetObjectArrayProperty(
                    wrong,
                    EcSubscriptionDescription,
                    0,
                    0,
                    0,
                    &raw mut value,
                    &raw mut used,
                ),
                0
            );
            assert_eq!(
                EcSetObjectArrayProperty(wrong, EcSubscriptionDescription, 0, 0, &raw mut value),
                0
            );
            assert_eq!(EcInsertObjectArrayElement(wrong, 0), 0);
            assert_eq!(EcRemoveObjectArrayElement(wrong, 0), 0);
        }

        assert_eq!(
            EcGetSubscriptionRunTimeStatus(
                missing.as_ptr(),
                EcSubscriptionRunTimeStatusActive,
                core::ptr::null(),
                0,
                0,
                &raw mut value,
                &raw mut used,
            ),
            0
        );
        assert_eq!(
            EcRetrySubscription(missing.as_ptr(), core::ptr::null(), 0),
            0
        );

        if enumeration != 0 {
            assert_ne!(EcClose(enumeration), 0);
        }
    }
}
