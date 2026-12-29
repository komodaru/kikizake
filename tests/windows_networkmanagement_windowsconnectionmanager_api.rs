#![cfg(windows)]

use std::ffi::c_void;
use std::ptr;

use windows_sys::core::GUID;
use windows_sys::Win32::NetworkManagement::WindowsConnectionManager::*;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

unsafe extern "system" fn notification_callback(_context: *const c_void) {}

#[test]
fn wcm_query_profiles_properties_and_notification_lifetime_execute() {
    unsafe {
        let mut profiles = ptr::null_mut();
        let profile_result = WcmGetProfileList(ptr::null(), &raw mut profiles);
        if profile_result == 0 {
            assert!(!profiles.is_null());
            WcmFreeMemory(profiles.cast());
        }

        let mut policy_size = 0;
        let mut policy_data = ptr::null_mut();
        let query_result = WcmQueryProperty(
            ptr::null(),
            ptr::null(),
            wcm_global_property_minimize_policy,
            ptr::null(),
            &raw mut policy_size,
            &raw mut policy_data,
        );
        if query_result == 0 {
            assert!(!policy_data.is_null());
            assert!(policy_size > 0);
            WcmFreeMemory(policy_data.cast());
        }

        // Mutating entry points are exercised only with invalid property IDs and
        // malformed empty data, so they must fail before changing network state.
        let invalid_guid = GUID::default();
        let empty = wide("");
        assert_ne!(
            WcmSetProperty(
                &raw const invalid_guid,
                empty.as_ptr(),
                -1,
                ptr::null(),
                0,
                ptr::null(),
            ),
            0
        );
        assert_ne!(WcmSetProfileList(ptr::null(), 0, 0, ptr::null()), 0);

        let mut registration = ptr::null_mut();
        let register_result = OnDemandRegisterNotification(
            Some(notification_callback),
            ptr::null(),
            &raw mut registration,
        );
        if register_result == 0 {
            assert!(!registration.is_null());
            assert_eq!(OnDemandUnRegisterNotification(registration), 0);
        }

        let mut interface_index = u32::MAX;
        let routing_result = OnDemandGetRoutingHint(empty.as_ptr(), &raw mut interface_index);
        eprintln!("OnDemandGetRoutingHint result {routing_result:#x} index {interface_index}");

        let mut contexts = ptr::null_mut();
        let context_result = GetInterfaceContextTableForHostName(
            empty.as_ptr(),
            ptr::null(),
            NET_INTERFACE_FLAG_NONE,
            ptr::null(),
            0,
            &raw mut contexts,
        );
        if context_result == 0 {
            assert!(!contexts.is_null());
            FreeInterfaceContextTable(contexts);
        }
    }
}
