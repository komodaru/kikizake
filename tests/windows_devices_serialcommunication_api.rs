#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Devices::SerialCommunication::{
    ComDBClaimNextFreePort, ComDBClaimPort, ComDBClose, ComDBGetCurrentPortUsage, ComDBOpen,
    ComDBReleasePort, ComDBResizeDatabase, CDB_REPORT_BITS, CDB_REPORT_BYTES,
};

#[test]
fn com_database_open_usage_and_invalid_handle_error_paths_execute() {
    unsafe {
        let mut database = ptr::null_mut();
        let open_result = ComDBOpen(&raw mut database);
        assert!(open_result == 0 || open_result == 5);

        if open_result == 0 {
            assert!(!database.is_null());
            let mut database_size = 0;
            assert_eq!(
                ComDBGetCurrentPortUsage(
                    database,
                    ptr::null_mut(),
                    0,
                    CDB_REPORT_BYTES,
                    &raw mut database_size,
                ),
                0
            );
            assert!(database_size >= 256);
            let mut usage = vec![0u8; usize::try_from(database_size).unwrap()];
            let mut reported = 0;
            assert_eq!(
                ComDBGetCurrentPortUsage(
                    database,
                    usage.as_mut_ptr(),
                    u32::try_from(usage.len()).unwrap(),
                    CDB_REPORT_BYTES,
                    &raw mut reported,
                ),
                0
            );
            assert_eq!(reported, database_size);
            let bit_len = database_size.div_ceil(8);
            let mut usage_bits = vec![0u8; usize::try_from(bit_len).unwrap()];
            assert_eq!(
                ComDBGetCurrentPortUsage(
                    database,
                    usage_bits.as_mut_ptr(),
                    u32::try_from(usage_bits.len()).unwrap(),
                    CDB_REPORT_BITS,
                    &raw mut reported,
                ),
                0
            );
            assert_eq!(ComDBClose(database), 0);
        } else {
            assert_ne!(ComDBClose(database), 0);
        }

        let invalid = ptr::without_provenance_mut::<core::ffi::c_void>(usize::MAX);
        let mut port = 0;
        assert_ne!(ComDBClaimNextFreePort(invalid, &raw mut port), 0);
        let mut forced = 0;
        assert_ne!(ComDBClaimPort(invalid, 4_095, 0, &raw mut forced), 0);
        assert_ne!(ComDBReleasePort(invalid, 4_095), 0);
        assert_ne!(ComDBResizeDatabase(invalid, 256), 0);
        assert_ne!(
            ComDBGetCurrentPortUsage(invalid, ptr::null_mut(), 0, CDB_REPORT_BYTES, &raw mut port,),
            0
        );
        assert_ne!(ComDBClose(invalid), 0);
    }
}
