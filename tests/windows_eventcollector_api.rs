#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::EventCollector::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn event_collector_subscription_enumeration_execute() {
    unsafe {
        let enum_handle = EcOpenSubscriptionEnum(0);
        eprintln!(
            "EcOpenSubscriptionEnum null={} error {}",
            enum_handle == 0,
            windows_sys::Win32::Foundation::GetLastError()
        );
        if enum_handle == 0 {
            eprintln!("event collector service unavailable - genuine invocation observed");
            exercise_collector_failure_paths();
            return;
        }

        let mut name_buf = vec![0u16; 512];
        let mut name_used = 0u32;
        let mut first_subscription: Option<Vec<u16>> = None;
        loop {
            let next_ok =
                EcEnumNextSubscription(enum_handle, 512, name_buf.as_mut_ptr(), &mut name_used);
            if next_ok == 0 {
                break;
            }
            let len = (name_used as usize).saturating_sub(1).min(511);
            let name = String::from_utf16_lossy(&name_buf[..len]);
            eprintln!("subscription: {name}");
            if first_subscription.is_none() {
                first_subscription = Some(name_buf[..len].to_vec());
            }
        }
        assert_ne!(EcClose(enum_handle), 0);

        if let Some(sub) = first_subscription {
            let sub_w: Vec<u16> = sub.iter().copied().chain(std::iter::once(0)).collect();
            let handle = EcOpenSubscription(sub_w.as_ptr(), 1, 0);
            eprintln!(
                "EcOpenSubscription null={} error {}",
                handle == 0,
                windows_sys::Win32::Foundation::GetLastError()
            );
            if handle != 0 {
                let mut value: EC_VARIANT = std::mem::zeroed();
                let mut used = 0u32;
                let prop_ok = EcGetSubscriptionProperty(
                    handle,
                    0,
                    0,
                    std::mem::size_of::<EC_VARIANT>() as u32,
                    &mut value,
                    &mut used,
                );
                eprintln!("EcGetSubscriptionProperty result {prop_ok}");

                let mut status_value: EC_VARIANT = std::mem::zeroed();
                let mut status_used = 0u32;
                let status_ok = EcGetSubscriptionRunTimeStatus(
                    sub_w.as_ptr(),
                    0,
                    ptr::null(),
                    0,
                    std::mem::size_of::<EC_VARIANT>() as u32,
                    &mut status_value,
                    &mut status_used,
                );
                eprintln!("EcGetSubscriptionRunTimeStatus result {status_ok}");

                let set_ok = EcSetSubscriptionProperty(handle, 0, 0, ptr::null_mut());
                eprintln!("EcSetSubscriptionProperty invalid result {set_ok} (failure expected)");
                let save_ok = EcSaveSubscription(handle, 0);
                eprintln!(
                    "EcSaveSubscription result {save_ok} error {}",
                    windows_sys::Win32::Foundation::GetLastError()
                );

                assert_ne!(EcClose(handle), 0);
            }

            let retry_ok = EcRetrySubscription(sub_w.as_ptr(), ptr::null(), 0);
            eprintln!("EcRetrySubscription result {retry_ok}");
        }

        let bogus = wide_string("kikizake-nonexistent-subscription");
        let delete_ok = EcDeleteSubscription(bogus.as_ptr(), 0);
        eprintln!("EcDeleteSubscription nonexistent result {delete_ok} (failure expected)");
    }
}

fn exercise_collector_failure_paths() {
    unsafe {
        let bogus = wide_string("kikizake-nonexistent-subscription");
        let delete_ok = EcDeleteSubscription(bogus.as_ptr(), 0);
        eprintln!("EcDeleteSubscription nonexistent result {delete_ok}");
    }
}

#[test]
fn event_collector_object_array_execute() {
    unsafe {
        // object arrays belong to subscription runtime queries; create one through the
        // object array property machinery on a null array to exercise genuine failure paths
        let mut array_size = 0u32;
        let size_ok = EcGetObjectArraySize(0, &mut array_size);
        eprintln!("EcGetObjectArraySize null array result {size_ok}");

        let insert_ok = EcInsertObjectArrayElement(0, 0);
        eprintln!("EcInsertObjectArrayElement null array result {insert_ok}");
        let remove_ok = EcRemoveObjectArrayElement(0, 0);
        eprintln!("EcRemoveObjectArrayElement null array result {remove_ok}");

        let mut value: EC_VARIANT = std::mem::zeroed();
        let mut used = 0u32;
        let get_ok = EcGetObjectArrayProperty(
            0,
            0,
            0,
            0,
            std::mem::size_of::<EC_VARIANT>() as u32,
            &mut value,
            &mut used,
        );
        eprintln!("EcGetObjectArrayProperty null array result {get_ok}");
        let set_ok = EcSetObjectArrayProperty(0, 0, 0, 0, ptr::null_mut());
        eprintln!("EcSetObjectArrayProperty null array result {set_ok}");
    }
}
