#![cfg(windows)]

#[cfg(target_arch = "x86")]
use windows_sys::Win32::System::SystemInformation::IMAGE_FILE_MACHINE_I386;
use windows_sys::Win32::System::Threading::*;

#[derive(Clone, Copy)]
struct SharedBarrier(*mut SYNCHRONIZATION_BARRIER);
unsafe impl Send for SharedBarrier {}

#[test]
fn synchronization_barrier_releases_one_of_two_waiting_threads() {
    unsafe {
        let mut barrier = SYNCHRONIZATION_BARRIER::default();
        assert_ne!(InitializeSynchronizationBarrier(&mut barrier, 2, -1), 0);
        let shared = SharedBarrier(&mut barrier);
        let mut worker_result = None;
        std::thread::scope(|scope| {
            let shared = SharedBarrier(shared.0);
            let worker_shared = shared;
            let worker = scope.spawn(move || {
                let shared = worker_shared;
                EnterSynchronizationBarrier(shared.0, SYNCHRONIZATION_BARRIER_FLAGS_BLOCK_ONLY)
            });
            let main_result =
                EnterSynchronizationBarrier(shared.0, SYNCHRONIZATION_BARRIER_FLAGS_BLOCK_ONLY);
            worker_result = Some((worker.join().unwrap(), main_result));
        });
        let (worker_result, main_result) = worker_result.unwrap();
        assert_ne!(worker_result, main_result);
        assert!(
            (worker_result == 0 && main_result == 1) || (worker_result == 1 && main_result == 0)
        );
        assert_ne!(DeleteSynchronizationBarrier(&mut barrier), 0);
    }
}

#[test]
fn thread_stack_limits_wow64_machine_and_stack_guarantee_are_reported() {
    unsafe {
        let mut low_limit = 0usize;
        let mut high_limit = 0usize;
        GetCurrentThreadStackLimits(&mut low_limit, &mut high_limit);
        assert!(low_limit < high_limit);
        let stack_variable = 0usize;
        let stack_address = &raw const stack_variable as usize;
        assert!(stack_address >= low_limit);
        assert!(stack_address < high_limit);

        let mut process_machine = 0u16;
        let mut native_machine = 0u16;
        assert_ne!(
            IsWow64Process2(
                GetCurrentProcess(),
                &mut process_machine,
                &mut native_machine,
            ),
            0
        );
        #[cfg(target_arch = "x86_64")]
        assert_eq!(process_machine, 0);
        #[cfg(target_arch = "x86")]
        assert_eq!(process_machine, IMAGE_FILE_MACHINE_I386);
        assert_ne!(native_machine, 0);

        let mut initial = 0u32;
        assert_ne!(SetThreadStackGuarantee(&mut initial), 0);
        let original = initial;
        let mut requested = original.max(4096);
        assert_ne!(SetThreadStackGuarantee(&mut requested), 0);
        assert_eq!(requested, original);
        let mut restore = original;
        assert_ne!(SetThreadStackGuarantee(&mut restore), 0);
    }
}

#[test]
fn process_and_thread_information_memory_priorities_round_trip() {
    unsafe {
        let process = GetCurrentProcess();
        let thread = GetCurrentThread();
        let mut process_priority = MEMORY_PRIORITY_INFORMATION { MemoryPriority: 0 };
        assert_ne!(
            GetProcessInformation(
                process,
                ProcessMemoryPriority,
                &raw mut process_priority as *mut core::ffi::c_void,
                size_of::<MEMORY_PRIORITY_INFORMATION>() as u32,
            ),
            0
        );
        assert!((1..=5).contains(&process_priority.MemoryPriority));
        assert_ne!(
            SetProcessInformation(
                process,
                ProcessMemoryPriority,
                &raw const process_priority as *const core::ffi::c_void,
                size_of::<MEMORY_PRIORITY_INFORMATION>() as u32,
            ),
            0
        );

        let mut thread_priority = MEMORY_PRIORITY_INFORMATION { MemoryPriority: 0 };
        assert_ne!(
            GetThreadInformation(
                thread,
                ThreadMemoryPriority,
                &raw mut thread_priority as *mut core::ffi::c_void,
                size_of::<MEMORY_PRIORITY_INFORMATION>() as u32,
            ),
            0
        );
        assert!((1..=5).contains(&thread_priority.MemoryPriority));
        assert_ne!(
            SetThreadInformation(
                thread,
                ThreadMemoryPriority,
                &raw const thread_priority as *const core::ffi::c_void,
                size_of::<MEMORY_PRIORITY_INFORMATION>() as u32,
            ),
            0
        );
    }
}

#[test]
fn process_affinity_mask_and_auto_update_mode_are_set_to_their_current_values() {
    unsafe {
        let process = GetCurrentProcess();
        let mut process_mask = 0usize;
        let mut system_mask = 0usize;
        assert_ne!(
            GetProcessAffinityMask(process, &mut process_mask, &mut system_mask),
            0
        );
        assert_ne!(SetProcessAffinityMask(process, process_mask), 0);

        let mut update_mode = u32::MAX;
        assert_ne!(QueryProcessAffinityUpdateMode(process, &mut update_mode), 0);
        assert!(update_mode <= 1);
        assert_ne!(SetProcessAffinityUpdateMode(process, update_mode), 0);
    }
}
