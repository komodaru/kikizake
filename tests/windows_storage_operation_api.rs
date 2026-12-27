#![cfg(windows)]

use windows_sys::Win32::Storage::OperationRecorder::{
    OperationEnd, OperationStart, OPERATION_END_DISCARD, OPERATION_END_PARAMETERS,
    OPERATION_START_PARAMETERS, OPERATION_START_TRACE_CURRENT_THREAD,
};

#[test]
fn operation_recorder_start_and_discard_end_round_trip() {
    unsafe {
        let start = OPERATION_START_PARAMETERS {
            Version: 1,
            OperationId: 0x4b5a,
            Flags: OPERATION_START_TRACE_CURRENT_THREAD,
        };
        assert_ne!(OperationStart(&raw const start), 0);

        let end = OPERATION_END_PARAMETERS {
            Version: 1,
            OperationId: 0x4b5a,
            Flags: OPERATION_END_DISCARD,
        };
        assert_ne!(OperationEnd(&raw const end), 0);
    }
}
