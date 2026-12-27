#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::JobObjects::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn nul_terminated(text: &str) -> Vec<u8> {
    text.bytes().chain(std::iter::once(0)).collect()
}

#[test]
fn job_object_lifecycle_and_information_execute() {
    unsafe {
        let job_name = format!("kikizake-test-job-{}", std::process::id());
        let job_name_w = wide_string(&job_name);
        let job = CreateJobObjectW(ptr::null(), job_name_w.as_ptr());
        assert!(
            !job.is_null(),
            "CreateJobObjectW failed with {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let reopened = OpenJobObjectW(0x0010 | 0x0004, 0, job_name_w.as_ptr());
        assert!(!reopened.is_null(), "OpenJobObjectW by name failed");
        assert_ne!(windows_sys::Win32::Foundation::CloseHandle(reopened), 0);

        let job_name_a = nul_terminated(&job_name);
        let job_a = CreateJobObjectA(ptr::null(), ptr::null());
        assert!(!job_a.is_null(), "CreateJobObjectA failed");
        assert_ne!(windows_sys::Win32::Foundation::CloseHandle(job_a), 0);
        let reopened_a = OpenJobObjectA(0x0010 | 0x0004, 0, job_name_a.as_ptr());
        assert!(!reopened_a.is_null(), "OpenJobObjectA by name failed");
        assert_ne!(windows_sys::Win32::Foundation::CloseHandle(reopened_a), 0);

        let mut basic: JOBOBJECT_BASIC_LIMIT_INFORMATION = std::mem::zeroed();
        basic.LimitFlags = 0x8;
        basic.ActiveProcessLimit = 16;
        let set_ok = SetInformationJobObject(
            job,
            JobObjectBasicLimitInformation,
            (&raw const basic).cast(),
            std::mem::size_of::<JOBOBJECT_BASIC_LIMIT_INFORMATION>() as u32,
        );
        assert_ne!(
            set_ok,
            0,
            "SetInformationJobObject failed with {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut ext: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        let mut ret_len = 0u32;
        let query_ok = QueryInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw mut ext).cast(),
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            &mut ret_len,
        );
        assert_ne!(query_ok, 0, "QueryInformationJobObject failed");
        assert_eq!(
            ext.BasicLimitInformation.ActiveProcessLimit, 16,
            "set limit not reflected"
        );

        let cmdline = wide_string("cmd.exe /c exit 0");
        let mut si: windows_sys::Win32::System::Threading::STARTUPINFOW = std::mem::zeroed();
        si.cb = std::mem::size_of::<windows_sys::Win32::System::Threading::STARTUPINFOW>() as u32;
        let mut pi: windows_sys::Win32::System::Threading::PROCESS_INFORMATION = std::mem::zeroed();
        let create_ok = windows_sys::Win32::System::Threading::CreateProcessW(
            ptr::null(),
            cmdline.as_ptr().cast_mut(),
            ptr::null(),
            ptr::null(),
            0,
            windows_sys::Win32::System::Threading::CREATE_SUSPENDED,
            ptr::null(),
            ptr::null(),
            &si,
            &mut pi,
        );
        assert_ne!(create_ok, 0, "CreateProcessW cmd failed");

        let assign_ok = AssignProcessToJobObject(job, pi.hProcess);
        assert_ne!(
            assign_ok,
            0,
            "AssignProcessToJobObject failed with {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut in_job = 0;
        assert_ne!(IsProcessInJob(pi.hProcess, job, &mut in_job), 0);
        assert_ne!(in_job, 0, "child process not in job");

        let mut in_job_own = 0;
        assert_ne!(
            IsProcessInJob(
                windows_sys::Win32::System::Threading::GetCurrentProcess(),
                job,
                &mut in_job_own
            ),
            0
        );
        assert_eq!(in_job_own, 0, "own process must not be in job");

        let terminate_ok = TerminateJobObject(job, 42);
        assert_ne!(terminate_ok, 0, "TerminateJobObject failed");
        let exit = windows_sys::Win32::System::Threading::WaitForSingleObject(pi.hProcess, 5000);
        assert_eq!(exit, 0, "terminated child did not exit");

        windows_sys::Win32::Foundation::CloseHandle(pi.hThread);
        windows_sys::Win32::Foundation::CloseHandle(pi.hProcess);
        assert_ne!(windows_sys::Win32::Foundation::CloseHandle(job), 0);
    }
}

#[test]
fn job_io_rate_control_jobset_and_handle_access_execute() {
    unsafe {
        let job = CreateJobObjectW(ptr::null(), ptr::null());
        assert!(!job.is_null());

        let mut io_info: JOBOBJECT_IO_RATE_CONTROL_INFORMATION = std::mem::zeroed();
        io_info.MaxIops = 1000;
        io_info.MaxBandwidth = 1024 * 1024;
        io_info.ControlFlags = 1;
        let set_io_result = SetIoRateControlInformationJobObject(job, &io_info);
        eprintln!("SetIoRateControlInformationJobObject result {set_io_result}");

        let mut info_blocks: *mut JOBOBJECT_IO_RATE_CONTROL_INFORMATION = ptr::null_mut();
        let mut info_count = 0u32;
        let query_io_result = QueryIoRateControlInformationJobObject(
            job,
            ptr::null(),
            &mut info_blocks,
            &mut info_count,
        );
        eprintln!(
            "QueryIoRateControlInformationJobObject result {query_io_result} count {info_count}"
        );
        if query_io_result == 0 && !info_blocks.is_null() {
            FreeMemoryJobObject(info_blocks.cast());
            eprintln!("FreeMemoryJobObject executed");
        }

        let job2 = CreateJobObjectW(ptr::null(), ptr::null());
        assert!(!job2.is_null());
        let entries = [
            JOB_SET_ARRAY {
                JobHandle: job,
                MemberLevel: 0,
                Flags: 0,
            },
            JOB_SET_ARRAY {
                JobHandle: job2,
                MemberLevel: 0,
                Flags: 0,
            },
        ];
        let jobset_ok = CreateJobSet(2, entries.as_ptr(), 0);
        eprintln!(
            "CreateJobSet result {jobset_ok} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );
        windows_sys::Win32::Foundation::CloseHandle(job2);

        let grant_ok = UserHandleGrantAccess(ptr::null_mut(), job, 1);
        eprintln!(
            "UserHandleGrantAccess null handle result {grant_ok} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        windows_sys::Win32::Foundation::CloseHandle(job);
    }
}
