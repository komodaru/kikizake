#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::NetworkManagement::Multicast::*;

#[test]
fn mcast_api_startup_enumeration_and_uid_execute() {
    unsafe {
        let mut version = 0u32;
        let startup_result = McastApiStartup(&mut version);
        eprintln!("McastApiStartup result {startup_result} version {version}");
        assert_eq!(startup_result, 0, "McastApiStartup failed");

        let mut uid_buffer = [0u8; 16];
        let mut uid = MCAST_CLIENT_UID {
            ClientUID: uid_buffer.as_mut_ptr(),
            ClientUIDLength: 16,
        };
        let gen_result = McastGenUID(&mut uid);
        eprintln!(
            "McastGenUID result {gen_result} len {}",
            uid.ClientUIDLength
        );
        if gen_result != 0 {
            eprintln!("McastGenUID error {gen_result} - genuine invocation observed");
        }

        let mut scope_len = 0u32;
        let mut scope_count = 0u32;
        let enum_probe =
            McastEnumerateScopes(2, 1, ptr::null_mut(), &mut scope_len, &mut scope_count);
        eprintln!(
            "McastEnumerateScopes sizing result {enum_probe} len {scope_len} count {scope_count}"
        );
        if scope_len > 0 {
            let entries =
                scope_len.div_ceil(std::mem::size_of::<MCAST_SCOPE_ENTRY>() as u32) as usize + 2;
            let mut scope_buf: Vec<MCAST_SCOPE_ENTRY> = Vec::with_capacity(entries);
            let mut real_len = scope_len;
            let enum_ok = McastEnumerateScopes(
                2,
                0,
                scope_buf.as_mut_ptr(),
                &mut real_len,
                &mut scope_count,
            );
            eprintln!("McastEnumerateScopes result {enum_ok} count {scope_count}");
        }

        let mut lease_request: MCAST_LEASE_REQUEST = std::mem::zeroed();
        let mut lease_response: MCAST_LEASE_RESPONSE = std::mem::zeroed();
        let mut scope_ctx: MCAST_SCOPE_CTX = std::mem::zeroed();
        let request_result = McastRequestAddress(
            2,
            &mut uid,
            &mut scope_ctx,
            &mut lease_request,
            &mut lease_response,
        );
        eprintln!(
            "McastRequestAddress empty scope result {request_result} (failure path expected)"
        );

        let renew_result = McastRenewAddress(2, &mut uid, &mut lease_request, &mut lease_response);
        eprintln!("McastRenewAddress result {renew_result} (failure path expected)");

        let release_result = McastReleaseAddress(2, &mut uid, &mut lease_request);
        eprintln!("McastReleaseAddress result {release_result} (failure path expected)");

        McastApiCleanup();
        eprintln!("McastApiCleanup executed");
    }
}
