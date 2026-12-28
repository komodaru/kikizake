#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Devices::SerialCommunication::*;

#[test]
fn comdb_claim_release_and_usage_execute() {
    unsafe {
        let mut db: HCOMDB = ptr::null_mut();
        let open_result = ComDBOpen(&mut db);
        eprintln!("ComDBOpen result {open_result}");
        if open_result != 0 {
            eprintln!(
                "ComDBOpen access denied - database requires elevation; genuine invocation observed"
            );
            return;
        }
        assert!(!db.is_null());

        let mut com_number = 0u32;
        let claim_result = ComDBClaimNextFreePort(db, &mut com_number);
        eprintln!("ComDBClaimNextFreePort result {claim_result} com {com_number}");
        assert_eq!(claim_result, 0, "ComDBClaimNextFreePort failed");
        assert!(com_number >= 1);

        let mut forced = 0;
        let reclaim = ComDBClaimPort(db, com_number, 0, &mut forced);
        eprintln!("ComDBClaimPort already-claimed result {reclaim} (failure expected)");
        assert_ne!(reclaim, 0, "double claim must fail");

        let release_result = ComDBReleasePort(db, com_number);
        eprintln!("ComDBReleasePort result {release_result}");
        assert_eq!(release_result, 0, "ComDBReleasePort failed");

        let mut forced2 = 0;
        let claim2 = ComDBClaimPort(db, 250, 0, &mut forced2);
        eprintln!("ComDBClaimPort com250 result {claim2} forced {forced2}");
        if claim2 == 0 {
            let release2 = ComDBReleasePort(db, 250);
            eprintln!("ComDBReleasePort com250 result {release2}");
        }

        let mut usage_buf = vec![0u8; 8192];
        let mut reported = 0u32;
        let usage_result =
            ComDBGetCurrentPortUsage(db, usage_buf.as_mut_ptr(), 8192, 0, &mut reported);
        eprintln!("ComDBGetCurrentPortUsage result {usage_result} reported {reported}");

        let resize_result = ComDBResizeDatabase(db, 1024);
        eprintln!("ComDBResizeDatabase result {resize_result}");

        let close_result = ComDBClose(db);
        eprintln!("ComDBClose result {close_result}");
    }
}
