#![cfg(windows)]

use std::mem::size_of;

use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, ERROR_NO_DATA, ERROR_TIMEOUT};
use windows_sys::Win32::NetworkManagement::Multicast::{
    McastApiCleanup, McastApiStartup, McastEnumerateScopes, McastGenUID, McastReleaseAddress,
    McastRenewAddress, McastRequestAddress, MCAST_CLIENT_ID_LEN, MCAST_CLIENT_UID,
    MCAST_LEASE_REQUEST, MCAST_LEASE_RESPONSE, MCAST_SCOPE_CTX, MCAST_SCOPE_ENTRY,
};

const AF_INET_VALUE: u16 = 2;

#[test]
fn madcap_startup_scopes_uid_and_invalid_lease_requests_execute() {
    unsafe {
        let mut version = 0;
        assert_eq!(McastApiStartup(&raw mut version), 0);
        assert_ne!(version, 0);

        let mut scope_buffer = vec![0u8; size_of::<MCAST_SCOPE_ENTRY>() * 8];
        let mut scope_len = scope_buffer.len() as u32;
        let mut scope_count = 0;
        let enumerate_result = McastEnumerateScopes(
            AF_INET_VALUE,
            0,
            scope_buffer.as_mut_ptr().cast::<MCAST_SCOPE_ENTRY>(),
            &raw mut scope_len,
            &raw mut scope_count,
        );
        assert!(
            matches!(
                enumerate_result,
                0 | ERROR_MORE_DATA | ERROR_NO_DATA | ERROR_TIMEOUT
            ),
            "enumerate_result={enumerate_result}",
        );
        if enumerate_result == 0 {
            assert!(scope_count <= 8);
            assert!(scope_len as usize <= scope_buffer.len());
        }

        let mut uid_bytes = [0u8; MCAST_CLIENT_ID_LEN as usize];
        let mut uid = MCAST_CLIENT_UID {
            ClientUID: uid_bytes.as_mut_ptr(),
            ClientUIDLength: MCAST_CLIENT_ID_LEN,
        };
        assert_eq!(McastGenUID(&raw mut uid), 0);
        assert!(uid_bytes.iter().any(|byte| *byte != 0));

        let mut scope = MCAST_SCOPE_CTX::default();
        let mut request = MCAST_LEASE_REQUEST::default();
        let mut response = MCAST_LEASE_RESPONSE::default();
        assert_ne!(
            McastRequestAddress(
                AF_INET_VALUE,
                &raw mut uid,
                &raw mut scope,
                &raw mut request,
                &raw mut response,
            ),
            0
        );
        assert_ne!(
            McastRenewAddress(
                AF_INET_VALUE,
                &raw mut uid,
                &raw mut request,
                &raw mut response,
            ),
            0
        );
        assert_ne!(
            McastReleaseAddress(AF_INET_VALUE, &raw mut uid, &raw mut request),
            0
        );

        McastApiCleanup();
    }
}
