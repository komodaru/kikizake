#![cfg(windows)]

use std::mem::size_of;
use std::os::windows::io::AsRawHandle;
use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_NO_TOKEN, FILETIME, HANDLE};
use windows_sys::Win32::Security::TOKEN_QUERY;
use windows_sys::Win32::System::Kernel::PROCESSOR_NUMBER;
use windows_sys::Win32::System::Threading::*;

unsafe extern "system" {
    fn FlsGetValue2(flsindex: u32) -> *mut core::ffi::c_void;
    fn TlsGetValue2(tlsindex: u32) -> *mut core::ffi::c_void;
    fn LocalFree(mem: *mut core::ffi::c_void) -> HANDLE;
}

#[allow(non_snake_case)]
fn GetCurrentProcessToken() -> HANDLE {
    -4isize as HANDLE
}

#[allow(non_snake_case)]
fn GetCurrentThreadToken() -> HANDLE {
    -5isize as HANDLE
}

#[allow(non_snake_case)]
fn GetCurrentThreadEffectiveToken() -> HANDLE {
    -6isize as HANDLE
}

#[repr(C)]
struct ProcessMitigationDepPolicy {
    flags: u32,
    permanent: u8,
    _padding: [u8; 3],
}

unsafe fn close_handle(handle: HANDLE) {
    assert!(!handle.is_null());
    assert_ne!(unsafe { CloseHandle(handle) }, 0);
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

#[test]
fn current_process_thread_identity_priority_and_query_surfaces_execute() {
    unsafe {
        let process = GetCurrentProcess();
        let thread = GetCurrentThread();
        assert!(!process.is_null());
        assert!(!thread.is_null());
        assert_eq!(GetCurrentProcessId(), std::process::id());
        assert_ne!(GetCurrentThreadId(), 0);
        assert_eq!(GetCurrentProcessToken(), -4isize as HANDLE);
        assert_eq!(GetCurrentThreadToken(), -5isize as HANDLE);
        assert_eq!(GetCurrentThreadEffectiveToken(), -6isize as HANDLE);

        let real_process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, GetCurrentProcessId());
        close_handle(real_process);
        let real_thread = OpenThread(
            THREAD_QUERY_INFORMATION | THREAD_SET_INFORMATION,
            0,
            GetCurrentThreadId(),
        );
        assert!(!real_thread.is_null());
        assert_eq!(GetProcessId(process), GetCurrentProcessId());
        assert_eq!(GetProcessIdOfThread(real_thread), GetCurrentProcessId());
        assert_eq!(GetThreadId(real_thread), GetCurrentThreadId());

        let mut process_exit_code = 0;
        assert_ne!(GetExitCodeProcess(process, &mut process_exit_code), 0);
        let mut thread_exit_code = 0;
        assert_ne!(GetExitCodeThread(real_thread, &mut thread_exit_code), 0);

        let _gdi_objects = GetGuiResources(process, GR_GDIOBJECTS);
        let machine = if cfg!(target_arch = "x86_64") {
            0x8664
        } else {
            0x14c
        };
        let mut machine_attributes = 0;
        assert_eq!(
            GetMachineTypeAttributes(machine, &mut machine_attributes),
            0
        );

        let priority_class = GetPriorityClass(process);
        assert_ne!(priority_class, 0);
        assert_ne!(SetPriorityClass(process, priority_class), 0);

        let mut process_affinity = 0usize;
        let mut system_affinity = 0usize;
        assert_ne!(
            GetProcessAffinityMask(process, &mut process_affinity, &mut system_affinity),
            0
        );
        assert_ne!(process_affinity, 0);
        assert_ne!(system_affinity, 0);

        let mut dep_flags = 0;
        let mut dep_permanent = 0;
        assert_ne!(
            GetProcessDEPPolicy(process, &mut dep_flags, &mut dep_permanent),
            0
        );
        assert_eq!(size_of::<ProcessMitigationDepPolicy>(), 8);
        let mut dep_policy = ProcessMitigationDepPolicy {
            flags: 0,
            permanent: 0,
            _padding: [0; 3],
        };
        assert_ne!(
            GetProcessMitigationPolicy(
                process,
                ProcessDEPPolicy,
                &raw mut dep_policy as *mut core::ffi::c_void,
                size_of::<ProcessMitigationDepPolicy>(),
            ),
            0
        );

        let mut required_cpu_sets = u32::MAX;
        let mut process_cpu_sets = [0u32; 8];
        assert_ne!(
            GetProcessDefaultCpuSets(
                process,
                process_cpu_sets.as_mut_ptr(),
                8,
                &mut required_cpu_sets
            ),
            0
        );
        let mut group_count = 8u16;
        let mut groups = [0u16; 8];
        assert_ne!(
            GetProcessGroupAffinity(process, &mut group_count, groups.as_mut_ptr()),
            0
        );
        assert!(group_count > 0);

        let mut handle_count = 0;
        assert_ne!(GetProcessHandleCount(process, &mut handle_count), 0);
        assert!(handle_count > 0);

        let mut io_counters = IO_COUNTERS::default();
        assert_ne!(GetProcessIoCounters(process, &mut io_counters), 0);

        let mut process_priority_boost = 0;
        assert_ne!(
            GetProcessPriorityBoost(process, &mut process_priority_boost),
            0
        );
        assert_ne!(SetProcessPriorityBoost(process, process_priority_boost), 0);

        let mut shutdown_level = 0;
        let mut shutdown_flags = 0;
        assert_ne!(
            GetProcessShutdownParameters(&mut shutdown_level, &mut shutdown_flags),
            0
        );
        assert_ne!(
            SetProcessShutdownParameters(shutdown_level, shutdown_flags),
            0
        );

        let mut creation_time = FILETIME::default();
        let mut exit_time = FILETIME::default();
        let mut kernel_time = FILETIME::default();
        let mut user_time = FILETIME::default();
        assert_ne!(
            GetProcessTimes(
                process,
                &mut creation_time,
                &mut exit_time,
                &mut kernel_time,
                &mut user_time
            ),
            0
        );
        assert_ne!(GetProcessVersion(GetCurrentProcessId()), 0);

        let mut minimum_working_set = 0usize;
        let mut maximum_working_set = 0usize;
        assert_ne!(
            GetProcessWorkingSetSize(process, &mut minimum_working_set, &mut maximum_working_set),
            0
        );
        assert!(maximum_working_set >= minimum_working_set);

        let mut startup_a = STARTUPINFOA::default();
        GetStartupInfoA(&mut startup_a);
        let mut startup_w = STARTUPINFOW::default();
        GetStartupInfoW(&mut startup_w);

        let mut idle_time = FILETIME::default();
        let mut system_kernel_time = FILETIME::default();
        let mut system_user_time = FILETIME::default();
        assert_ne!(
            GetSystemTimes(
                &mut idle_time,
                &mut system_kernel_time,
                &mut system_user_time
            ),
            0
        );

        let description = wide("kikizake-thread-description");
        assert!(SetThreadDescription(real_thread, description.as_ptr()) >= 0);
        let mut queried_description = ptr::null_mut();
        assert!(GetThreadDescription(real_thread, &mut queried_description) >= 0);
        assert!(!queried_description.is_null());
        assert_eq!(*queried_description, 'k' as u16);
        LocalFree(queried_description as *mut core::ffi::c_void);

        let mut io_pending = 1;
        assert_ne!(GetThreadIOPendingFlag(real_thread, &mut io_pending), 0);

        let mut ideal_processor = PROCESSOR_NUMBER::default();
        assert_ne!(
            GetThreadIdealProcessorEx(real_thread, &mut ideal_processor),
            0
        );

        let mut memory_priority = MEMORY_PRIORITY_INFORMATION::default();
        assert_ne!(
            GetThreadInformation(
                real_thread,
                ThreadMemoryPriority,
                &raw mut memory_priority as *mut core::ffi::c_void,
                size_of::<MEMORY_PRIORITY_INFORMATION>() as u32,
            ),
            0
        );
        assert_ne!(memory_priority.MemoryPriority, 0);

        let thread_priority = GetThreadPriority(real_thread);
        assert_ne!(thread_priority, i32::MAX);
        assert_ne!(SetThreadPriority(real_thread, thread_priority), 0);
        let mut thread_priority_boost = 0;
        assert_ne!(
            GetThreadPriorityBoost(real_thread, &mut thread_priority_boost),
            0
        );
        assert_ne!(
            SetThreadPriorityBoost(real_thread, thread_priority_boost),
            0
        );

        let mut required_thread_cpu_sets = u32::MAX;
        let mut thread_cpu_sets = [0u32; 8];
        assert_ne!(
            GetThreadSelectedCpuSets(
                real_thread,
                thread_cpu_sets.as_mut_ptr(),
                8,
                &mut required_thread_cpu_sets
            ),
            0
        );

        let mut thread_creation = FILETIME::default();
        let mut thread_exit = FILETIME::default();
        let mut thread_kernel = FILETIME::default();
        let mut thread_user = FILETIME::default();
        assert_ne!(
            GetThreadTimes(
                real_thread,
                &mut thread_creation,
                &mut thread_exit,
                &mut thread_kernel,
                &mut thread_user
            ),
            0
        );

        let _immersive = IsImmersiveProcess(process);
        let mut process_critical = 0;
        assert_ne!(IsProcessCritical(process, &mut process_critical), 0);
        let _nx_present = IsProcessorFeaturePresent(PF_NX_ENABLED);
        assert_eq!(IsThreadAFiber(), 0);
        let mut wow64 = 0;
        assert_ne!(IsWow64Process(process, &mut wow64), 0);

        let mut process_token = ptr::null_mut();
        assert_ne!(
            OpenProcessToken(process, TOKEN_QUERY, &mut process_token),
            0
        );
        close_handle(process_token);
        let mut thread_token = ptr::null_mut();
        if OpenThreadToken(real_thread, TOKEN_QUERY, 1, &mut thread_token) != 0 {
            close_handle(thread_token);
        } else {
            assert_eq!(GetLastError(), ERROR_NO_TOKEN);
        }

        let mut image_a = [0u8; 1024];
        let mut image_a_len = image_a.len() as u32;
        assert_ne!(
            QueryFullProcessImageNameA(
                process,
                PROCESS_NAME_WIN32,
                image_a.as_mut_ptr(),
                &mut image_a_len
            ),
            0
        );
        assert!(image_a_len > 0);
        let mut image_w = [0u16; 1024];
        let mut image_w_len = image_w.len() as u32;
        assert_ne!(
            QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                image_w.as_mut_ptr(),
                &mut image_w_len
            ),
            0
        );
        assert!(image_w_len > 0);

        let mut affinity_update_flags = 0;
        assert_ne!(
            QueryProcessAffinityUpdateMode(process, &mut affinity_update_flags),
            0
        );
        FlushProcessWriteBuffers();

        close_handle(real_thread);
    }
}

#[test]
fn processor_group_and_numa_query_surfaces_execute() {
    unsafe {
        let active_groups = GetActiveProcessorGroupCount();
        let maximum_groups = GetMaximumProcessorGroupCount();
        assert!(active_groups > 0);
        assert!(maximum_groups >= active_groups);
        assert!(GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) > 0);
        assert!(GetMaximumProcessorCount(ALL_PROCESSOR_GROUPS) > 0);
        let _current_processor = GetCurrentProcessorNumber();
        let mut processor_number = PROCESSOR_NUMBER::default();
        GetCurrentProcessorNumberEx(&mut processor_number);

        let mut highest_node = u32::MAX;
        assert_ne!(GetNumaHighestNodeNumber(&mut highest_node), 0);
        let mut available_bytes = 0u64;
        assert_ne!(GetNumaAvailableMemoryNode(0, &mut available_bytes), 0);
        let mut available_bytes_ex = 0u64;
        assert_ne!(GetNumaAvailableMemoryNodeEx(0, &mut available_bytes_ex), 0);

        let temp_path =
            std::env::temp_dir().join(format!("kikizake-numa-{}.tmp", std::process::id()));
        let temp = std::fs::File::create(&temp_path).unwrap();
        let mut handle_node = u16::MAX;
        assert_ne!(
            GetNumaNodeNumberFromHandle(temp.as_raw_handle() as HANDLE, &mut handle_node),
            0
        );
        drop(temp);
        std::fs::remove_file(&temp_path).unwrap();
        assert!(handle_node <= highest_node as u16);

        let mut processor_mask = 0u64;
        assert_ne!(GetNumaNodeProcessorMask(0, &mut processor_mask), 0);
        assert_ne!(processor_mask, 0);
        let mut processor_node = u8::MAX;
        assert_ne!(GetNumaProcessorNode(0, &mut processor_node), 0);
        let mut processor_node_ex = u16::MAX;
        assert_ne!(
            GetNumaProcessorNodeEx(&processor_number, &mut processor_node_ex),
            0
        );
        let mut proximity_node = u8::MAX;
        assert_ne!(GetNumaProximityNode(0, &mut proximity_node), 0);
        let mut proximity_node_ex = u16::MAX;
        assert_ne!(GetNumaProximityNodeEx(0, &mut proximity_node_ex), 0);
    }
}

#[test]
fn tls_and_fls_slots_roundtrip_values() {
    unsafe {
        let tls = TlsAlloc();
        assert_ne!(tls, u32::MAX);
        assert!(TlsGetValue(tls).is_null());
        let tls_value = 0x1234usize as *const core::ffi::c_void;
        assert_ne!(TlsSetValue(tls, tls_value), 0);
        assert_eq!(TlsGetValue(tls), tls_value as *mut core::ffi::c_void);
        assert_eq!(TlsGetValue2(tls), tls_value as *mut core::ffi::c_void);
        assert_ne!(TlsFree(tls), 0);

        let fls = FlsAlloc(None);
        assert_ne!(fls, u32::MAX);
        assert!(FlsGetValue(fls).is_null());
        let fls_value = 0x5678usize as *const core::ffi::c_void;
        assert_ne!(FlsSetValue(fls, fls_value), 0);
        assert_eq!(FlsGetValue(fls), fls_value as *mut core::ffi::c_void);
        assert_eq!(FlsGetValue2(fls), fls_value as *mut core::ffi::c_void);
        assert_ne!(FlsFree(fls), 0);
    }
}
