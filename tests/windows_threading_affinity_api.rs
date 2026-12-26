#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::System::Kernel::PROCESSOR_NUMBER;
use windows_sys::Win32::System::SystemInformation::GROUP_AFFINITY;
use windows_sys::Win32::System::Threading::*;

#[test]
fn affinity_masks_groups_and_ideal_processors_round_trip() {
    unsafe {
        let process = GetCurrentProcess();
        let thread = GetCurrentThread();

        let mut process_mask = 0usize;
        let mut system_mask = 0usize;
        assert_ne!(
            GetProcessAffinityMask(process, &mut process_mask, &mut system_mask),
            0
        );
        assert_ne!(process_mask, 0);
        assert_ne!(system_mask, 0);
        assert_eq!(process_mask & !system_mask, 0);

        let previous_affinity = SetThreadAffinityMask(thread, process_mask);
        assert_ne!(previous_affinity, 0);
        assert_ne!(SetThreadAffinityMask(thread, previous_affinity), 0);

        let first_processor = process_mask.trailing_zeros();
        let previous_ideal = SetThreadIdealProcessor(thread, first_processor);
        assert_ne!(previous_ideal, u32::MAX);
        let _restored_ideal = SetThreadIdealProcessor(thread, previous_ideal);

        let mut ideal = PROCESSOR_NUMBER {
            Group: 0,
            Number: 0,
            Reserved: 0,
        };
        assert_ne!(GetThreadIdealProcessorEx(thread, &mut ideal), 0);
        let mut previous_ideal_ex = PROCESSOR_NUMBER {
            Group: 0,
            Number: 0,
            Reserved: 0,
        };
        assert_ne!(
            SetThreadIdealProcessorEx(thread, &ideal, &mut previous_ideal_ex),
            0
        );

        let mut affinity = GROUP_AFFINITY::default();
        assert_ne!(GetThreadGroupAffinity(thread, &mut affinity), 0);
        assert_ne!(affinity.Mask, 0);
        let mut previous_group_affinity = GROUP_AFFINITY::default();
        assert_ne!(
            SetThreadGroupAffinity(thread, &affinity, &mut previous_group_affinity),
            0
        );

        let mut group_count = 16u16;
        let mut groups = [0u16; 16];
        assert_ne!(
            GetProcessGroupAffinity(process, &mut group_count, groups.as_mut_ptr()),
            0
        );
        assert!(group_count >= 1);
        assert!(groups[..group_count as usize].contains(&affinity.Group));
    }
}

#[test]
fn default_and_selected_cpu_sets_clear_and_query_empty_selections() {
    unsafe {
        let process = GetCurrentProcess();
        let thread = GetCurrentThread();

        assert_ne!(SetProcessDefaultCpuSets(process, ptr::null(), 0), 0);
        assert_ne!(SetProcessDefaultCpuSetMasks(process, ptr::null(), 0), 0);
        assert_ne!(SetThreadSelectedCpuSets(thread, ptr::null(), 0), 0);
        assert_ne!(SetThreadSelectedCpuSetMasks(thread, ptr::null(), 0), 0);

        let mut required_ids = u32::MAX;
        assert_ne!(
            GetProcessDefaultCpuSets(process, ptr::null_mut(), 0, &mut required_ids),
            0
        );
        assert_eq!(required_ids, 0);
        let mut process_ids = [u32::MAX; 4];
        assert_ne!(
            GetProcessDefaultCpuSets(process, process_ids.as_mut_ptr(), 4, &mut required_ids),
            0
        );
        assert_eq!(required_ids, 0);

        let mut required_masks = u16::MAX;
        assert_ne!(
            GetProcessDefaultCpuSetMasks(process, ptr::null_mut(), 0, &mut required_masks),
            0
        );
        assert_eq!(required_masks, 0);
        let mut process_masks = [GROUP_AFFINITY::default(); 4];
        assert_ne!(
            GetProcessDefaultCpuSetMasks(
                process,
                process_masks.as_mut_ptr(),
                4,
                &mut required_masks
            ),
            0
        );
        assert_eq!(required_masks, 0);

        assert_ne!(
            GetThreadSelectedCpuSets(thread, ptr::null_mut(), 0, &mut required_ids),
            0
        );
        assert_eq!(required_ids, 0);
        let mut thread_ids = [u32::MAX; 4];
        assert_ne!(
            GetThreadSelectedCpuSets(thread, thread_ids.as_mut_ptr(), 4, &mut required_ids),
            0
        );
        assert_eq!(required_ids, 0);

        assert_ne!(
            GetThreadSelectedCpuSetMasks(thread, ptr::null_mut(), 0, &mut required_masks),
            0
        );
        assert_eq!(required_masks, 0);
        let mut thread_masks = [GROUP_AFFINITY::default(); 4];
        assert_ne!(
            GetThreadSelectedCpuSetMasks(thread, thread_masks.as_mut_ptr(), 4, &mut required_masks),
            0
        );
        assert_eq!(required_masks, 0);
    }
}

#[test]
fn thread_descriptions_round_trip_and_startup_info_is_populated() {
    unsafe {
        let thread = GetCurrentThread();
        let description: Vec<u16> = "kikizake-thread-description"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        assert!(SetThreadDescription(thread, description.as_ptr()) >= 0);

        let mut returned = ptr::null_mut::<u16>();
        assert!(GetThreadDescription(thread, &mut returned) >= 0);
        assert!(!returned.is_null());
        let len = (0..).take_while(|index| *returned.add(*index) != 0).count();
        let returned_text: Vec<u16> = std::slice::from_raw_parts(returned, len + 1).to_vec();
        assert_eq!(returned_text, description);
        assert!(LocalFree(returned as *mut core::ffi::c_void).is_null());

        let mut startup = STARTUPINFOW::default();
        GetStartupInfoW(&mut startup);
        assert_ne!(startup.cb, 0);
    }
}
