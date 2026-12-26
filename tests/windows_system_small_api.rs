#![cfg(windows)]

use std::os::windows::ffi::OsStrExt;
use std::ptr;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::Storage::OperationRecorder::*;
use windows_sys::Win32::System::CorrelationVector::*;
use windows_sys::Win32::System::Diagnostics::Ceip::CeipIsOptedIn;
use windows_sys::Win32::System::Performance::HardwareCounterProfiling::*;
use windows_sys::Win32::System::Threading::GetCurrentThread;
use windows_sys::core::PCWSTR;

const STATUS_SUCCESS: u32 = 0;
const STATUS_INVALID_PARAMETER: u32 = 0xC000000D;
const STATUS_OBJECT_NAME_NOT_FOUND: u32 = 0xC0000034;
const THREAD_PROFILING_FLAG_DISPATCH: u32 = 1;
const READ_THREAD_PROFILING_FLAG_DISPATCHING: u32 = 1;
const PERFORMANCE_DATA_VERSION: u8 = 1;

#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlGetImageFileMachines(file_name: PCWSTR, machine_type_flags: *mut u32) -> u32;
}

fn correlation_bytes(vector: &CORRELATION_VECTOR) -> Vec<u8> {
    vector
        .Vector
        .iter()
        .take_while(|unit| **unit != 0)
        .map(|unit| *unit as u8)
        .collect()
}

fn wide_os(text: &std::ffi::OsStr) -> Vec<u16> {
    text.encode_wide().chain(Some(0)).collect()
}

#[test]
fn correlation_vector_initializes_increments_extends_and_validates() {
    unsafe {
        let guid = windows_sys::core::GUID::from_u128(0x00112233_4455_6677_8899_aabbccddeeff);
        for (version, prefix_len) in [
            (1, RTL_CORRELATION_VECTOR_V1_PREFIX_LENGTH as usize),
            (2, RTL_CORRELATION_VECTOR_V2_PREFIX_LENGTH as usize),
        ] {
            let mut vector = CORRELATION_VECTOR::default();
            assert_eq!(RtlInitializeCorrelationVector(&mut vector, version, &guid), STATUS_SUCCESS);
            assert_eq!(vector.Version as i32, version);
            assert_eq!(RtlValidateCorrelationVector(&vector), STATUS_SUCCESS);
            let initial = correlation_bytes(&vector);
            assert_eq!(initial.len(), prefix_len + 2);
            assert!(initial.ends_with(b".0"));

            assert_eq!(RtlIncrementCorrelationVector(&mut vector), STATUS_SUCCESS);
            let incremented = correlation_bytes(&vector);
            assert_eq!(incremented.len(), prefix_len + 2);
            assert!(incremented.ends_with(b".1"));
            assert_eq!(RtlValidateCorrelationVector(&vector), STATUS_SUCCESS);

            assert_eq!(RtlExtendCorrelationVector(&mut vector), STATUS_SUCCESS);
            let extended = correlation_bytes(&vector);
            assert_eq!(extended.len(), prefix_len + 4);
            assert!(extended.ends_with(b".1.0"));
            assert_eq!(RtlValidateCorrelationVector(&vector), STATUS_SUCCESS);
        }

        let mut invalid = CORRELATION_VECTOR::default();
        assert_eq!(
            RtlInitializeCorrelationVector(&mut invalid, 3, &guid),
            STATUS_INVALID_PARAMETER
        );
        assert_eq!(RtlValidateCorrelationVector(&invalid), STATUS_INVALID_PARAMETER);
    }
}

#[test]
fn thread_profiling_enable_query_read_and_disable_execute_on_current_thread() {
    unsafe {
        let thread = GetCurrentThread();
        let mut enabled = true;
        assert_eq!(QueryThreadProfiling(thread, &mut enabled), ERROR_SUCCESS);
        assert!(!enabled);

        let mut profiling_handle = ptr::null_mut();
        assert_eq!(
            EnableThreadProfiling(thread, THREAD_PROFILING_FLAG_DISPATCH, 0, &mut profiling_handle),
            ERROR_SUCCESS
        );
        assert!(!profiling_handle.is_null());

        enabled = false;
        assert_eq!(QueryThreadProfiling(thread, &mut enabled), ERROR_SUCCESS);
        assert!(enabled);

        let mut data = PERFORMANCE_DATA::default();
        data.Size = size_of::<PERFORMANCE_DATA>() as u16;
        data.Version = PERFORMANCE_DATA_VERSION;
        assert_eq!(
            ReadThreadProfilingData(profiling_handle, READ_THREAD_PROFILING_FLAG_DISPATCHING, &mut data),
            ERROR_SUCCESS
        );
        assert_eq!(data.Size as usize, size_of::<PERFORMANCE_DATA>());
        assert_eq!(data.Version, PERFORMANCE_DATA_VERSION);
        assert!(data.HwCountersCount as usize <= data.HwCounters.len());

        assert_eq!(DisableThreadProfiling(profiling_handle), ERROR_SUCCESS);
        enabled = true;
        assert_eq!(QueryThreadProfiling(thread, &mut enabled), ERROR_SUCCESS);
        assert!(!enabled);
    }
}

#[test]
fn customer_experience_improvement_program_state_is_stable_within_process() {
    unsafe {
        let first = CeipIsOptedIn();
        let second = CeipIsOptedIn();
        assert!(matches!(first, 0 | 1));
        assert_eq!(first, second);
    }
}

#[test]
fn operation_recorder_start_and_discard_end_execute() {
    unsafe {
        let operation_id = 0x4B5A0000u32 ^ std::process::id();
        let start = OPERATION_START_PARAMETERS {
            Version: 1,
            OperationId: operation_id,
            Flags: OPERATION_START_TRACE_CURRENT_THREAD,
        };
        let started = OperationStart(&start);
        let mut ended = 0;
        if started != 0 {
            let end = OPERATION_END_PARAMETERS {
                Version: 1,
                OperationId: operation_id,
                Flags: OPERATION_END_DISCARD,
            };
            ended = OperationEnd(&end);
        }
        assert_ne!(started, 0);
        assert_ne!(ended, 0);
    }
}

#[test]
fn image_file_machines_identify_current_executable_and_reject_missing_image() {
    unsafe {
        let executable = std::env::current_exe().expect("current executable path");
        let executable_wide = wide_os(executable.as_os_str());
        let mut machines = 0u32;
        assert_eq!(
            RtlGetImageFileMachines(executable_wide.as_ptr(), &mut machines),
            STATUS_SUCCESS
        );
        let expected_machine = if cfg!(target_arch = "x86") { 1 } else { 2 };
        assert_ne!(machines & expected_machine, 0);

        let missing = wide_os(std::ffi::OsStr::new(r"C:\kikizake-no-such-image.dll"));
        let mut missing_machines = u32::MAX;
        assert_eq!(
            RtlGetImageFileMachines(missing.as_ptr(), &mut missing_machines),
            STATUS_OBJECT_NAME_NOT_FOUND
        );
        assert_eq!(missing_machines, 0);
    }
}
