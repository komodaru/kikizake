#![cfg(windows)]

use std::process::{Child, Command, Stdio};
use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE};
use windows_sys::Win32::System::JobObjects::*;
use windows_sys::Win32::System::SystemServices::{
    JOB_OBJECT_ASSIGN_PROCESS, JOB_OBJECT_QUERY, JOB_OBJECT_SET_ATTRIBUTES, JOB_OBJECT_TERMINATE,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

struct OwnedHandle(HANDLE);

impl OwnedHandle {
    fn new(handle: HANDLE) -> Self {
        assert!(!handle.is_null());
        Self(handle)
    }
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        unsafe {
            assert_ne!(CloseHandle(self.0), 0);
        }
    }
}

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn job_access() -> u32 {
    JOB_OBJECT_ASSIGN_PROCESS | JOB_OBJECT_SET_ATTRIBUTES | JOB_OBJECT_QUERY | JOB_OBJECT_TERMINATE
}

#[test]
fn named_job_objects_open_and_form_a_job_set() {
    unsafe {
        let suffix = std::process::id();
        let wide_name = wide(&format!("kikizake-job-w-{suffix}"));
        let ansi_name = format!("kikizake-job-a-{suffix}\0");

        let wide_job = OwnedHandle::new(CreateJobObjectW(ptr::null(), wide_name.as_ptr()));
        let wide_open = OwnedHandle::new(OpenJobObjectW(job_access(), 0, wide_name.as_ptr()));
        let ansi_job = OwnedHandle::new(CreateJobObjectA(ptr::null(), ansi_name.as_ptr()));
        let ansi_open = OwnedHandle::new(OpenJobObjectA(job_access(), 0, ansi_name.as_ptr()));

        let members = [
            JOB_SET_ARRAY {
                JobHandle: wide_open.0,
                MemberLevel: 1,
                Flags: 0,
            },
            JOB_SET_ARRAY {
                JobHandle: ansi_open.0,
                MemberLevel: 2,
                Flags: 0,
            },
        ];
        let created = CreateJobSet(members.len() as u32, members.as_ptr(), 0);
        if created == 0 {
            assert_ne!(GetLastError(), 0);
        }
        drop(wide_job);
        drop(ansi_job);
    }
}

#[test]
fn job_limits_ui_restrictions_and_user_handle_access_round_trip() {
    unsafe {
        let job = OwnedHandle::new(CreateJobObjectW(ptr::null(), ptr::null()));

        let mut extended = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        extended.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
        extended.BasicLimitInformation.ActiveProcessLimit = 2;
        assert_ne!(
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                &raw const extended as *const _,
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            ),
            0
        );

        let mut actual = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        let mut returned = 0u32;
        assert_ne!(
            QueryInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                &raw mut actual as *mut _,
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                &mut returned,
            ),
            0
        );
        assert_eq!(returned as usize, size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>());
        assert_ne!(actual.BasicLimitInformation.LimitFlags & JOB_OBJECT_LIMIT_ACTIVE_PROCESS, 0);
        assert_eq!(actual.BasicLimitInformation.ActiveProcessLimit, 2);

        let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        assert_ne!(
            QueryInformationJobObject(
                job.0,
                JobObjectBasicAccountingInformation,
                &raw mut accounting as *mut _,
                size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(accounting.ActiveProcesses, 0);

        let ui = JOBOBJECT_BASIC_UI_RESTRICTIONS {
            UIRestrictionsClass: JOB_OBJECT_UILIMIT_HANDLES,
        };
        assert_ne!(
            SetInformationJobObject(
                job.0,
                JobObjectBasicUIRestrictions,
                &raw const ui as *const _,
                size_of::<JOBOBJECT_BASIC_UI_RESTRICTIONS>() as u32,
            ),
            0
        );
        let mut actual_ui = JOBOBJECT_BASIC_UI_RESTRICTIONS::default();
        assert_ne!(
            QueryInformationJobObject(
                job.0,
                JobObjectBasicUIRestrictions,
                &raw mut actual_ui as *mut _,
                size_of::<JOBOBJECT_BASIC_UI_RESTRICTIONS>() as u32,
                ptr::null_mut(),
            ),
            0
        );
        assert_eq!(actual_ui.UIRestrictionsClass, JOB_OBJECT_UILIMIT_HANDLES);

        let class = wide("STATIC");
        let title = wide("kikizake job probe");
        let window = CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            0,
            0,
            0,
            1,
            1,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!window.is_null());
        assert_ne!(UserHandleGrantAccess(window, job.0, 1), 0);
        assert_ne!(UserHandleGrantAccess(window, job.0, 0), 0);
        assert_ne!(DestroyWindow(window), 0);
    }
}

fn spawn_child() -> Option<Child> {
    Command::new("ping.exe")
        .args(["127.0.0.1", "-n", "30"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()
        .or_else(|| {
            Command::new("cmd.exe")
                .args(["/c", "timeout", "/t", "30", "/nobreak"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok()
        })
}

#[test]
fn job_assignment_query_and_termination_use_a_child_process() {
    let Some(child) = spawn_child() else {
        eprintln!("skipped: could not spawn a child process");
        return;
    };
    let mut child = ChildGuard(child);
    unsafe {
        let job = OwnedHandle::new(CreateJobObjectW(ptr::null(), ptr::null()));
        let process = OwnedHandle::new(OpenProcess(
            PROCESS_SET_QUOTA | PROCESS_TERMINATE | PROCESS_QUERY_INFORMATION,
            0,
            child.0.id(),
        ));

        let assigned = AssignProcessToJobObject(job.0, process.0) != 0;
        if !assigned {
            eprintln!(
                "child process could not be assigned to a new job; it may already be inside a job (error {})",
                GetLastError()
            );
        }

        let mut in_job = 0;
        assert_ne!(IsProcessInJob(process.0, job.0, &mut in_job), 0);
        if assigned {
            assert_eq!(in_job, 1);
        }

        assert_ne!(TerminateJobObject(job.0, 0x2a), 0);
    }
    let _ = child.0.try_wait();
}

#[test]
fn legacy_io_rate_control_surfaces_execute_and_free_query_memory() {
    unsafe {
        let job = OwnedHandle::new(CreateJobObjectW(ptr::null(), ptr::null()));
        let info = JOBOBJECT_IO_RATE_CONTROL_INFORMATION {
            MaxIops: 0,
            MaxBandwidth: 0,
            ReservationIops: 0,
            VolumeName: ptr::null(),
            BaseIoSize: 4096,
            ControlFlags: JOB_OBJECT_IO_RATE_CONTROL_ENABLE as u32,
        };

        assert_ne!(SetIoRateControlInformationJobObject(job.0, &info), 0);

        let mut blocks = ptr::null_mut();
        let mut block_count = 0u32;
        let query_result = QueryIoRateControlInformationJobObject(
            job.0,
            ptr::null(),
            &mut blocks,
            &mut block_count,
        );
        if query_result != 0 {
            assert!(!blocks.is_null());
            assert_ne!(block_count, 0);
            FreeMemoryJobObject(blocks as *const _);
        } else {
            assert_ne!(GetLastError(), 0);
            FreeMemoryJobObject(ptr::null());
        }
    }
}
