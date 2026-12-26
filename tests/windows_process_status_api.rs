#![cfg(windows)]

use std::mem::{size_of, size_of_val};
use std::ptr;

use windows_sys::Win32::System::ProcessStatus::*;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

unsafe extern "system" fn count_page_file_a(
    context: *mut core::ffi::c_void,
    _info: *mut ENUM_PAGE_FILE_INFORMATION,
    _filename: windows_sys::core::PCSTR,
) -> windows_sys::core::BOOL {
    unsafe {
        *(context as *mut usize) += 1;
    }
    1
}

unsafe extern "system" fn count_page_file_w(
    context: *mut core::ffi::c_void,
    _info: *mut ENUM_PAGE_FILE_INFORMATION,
    _filename: windows_sys::core::PCWSTR,
) -> windows_sys::core::BOOL {
    unsafe {
        *(context as *mut usize) += 1;
    }
    1
}

macro_rules! exercise_process_module_surface {
    (
        $enum_processes:path,
        $enum_modules:path,
        $enum_modules_ex:path,
        $base_name_a:path,
        $base_name_w:path,
        $file_name_ex_a:path,
        $file_name_ex_w:path,
        $module_information:path,
        $mapped_name_a:path,
        $mapped_name_w:path,
        $image_name_a:path,
        $image_name_w:path
    ) => {{
        let process = GetCurrentProcess();
        let mut process_ids = [0u32; 2048];
        let mut needed = 0u32;
        assert_ne!(
            $enum_processes(
                process_ids.as_mut_ptr(),
                size_of_val(&process_ids) as u32,
                &mut needed,
            ),
            0
        );
        let process_count = (needed as usize / size_of::<u32>()).min(process_ids.len());
        assert!(process_count > 0);
        assert!(process_ids[..process_count].contains(&std::process::id()));

        let mut modules = [ptr::null_mut(); 256];
        assert_ne!(
            $enum_modules(
                process,
                modules.as_mut_ptr(),
                size_of_val(&modules) as u32,
                &mut needed,
            ),
            0
        );
        assert!(needed as usize >= size_of::<*mut core::ffi::c_void>());
        let module = modules[0];
        assert!(!module.is_null());
        assert_ne!(
            $enum_modules_ex(
                process,
                modules.as_mut_ptr(),
                size_of_val(&modules) as u32,
                &mut needed,
                LIST_MODULES_ALL,
            ),
            0
        );

        let mut base_a = [0u8; 1024];
        assert_ne!(
            $base_name_a(process, module, base_a.as_mut_ptr(), base_a.len() as u32),
            0
        );
        assert_ne!(base_a[0], 0);
        let mut base_w = [0u16; 1024];
        assert_ne!(
            $base_name_w(process, module, base_w.as_mut_ptr(), base_w.len() as u32),
            0
        );
        assert_ne!(base_w[0], 0);

        let mut filename_a = [0u8; 1024];
        assert_ne!(
            $file_name_ex_a(
                process,
                module,
                filename_a.as_mut_ptr(),
                filename_a.len() as u32
            ),
            0
        );
        assert_ne!(filename_a[0], 0);
        let mut filename_w = [0u16; 1024];
        assert_ne!(
            $file_name_ex_w(
                process,
                module,
                filename_w.as_mut_ptr(),
                filename_w.len() as u32
            ),
            0
        );
        assert_ne!(filename_w[0], 0);

        let mut module_info = MODULEINFO::default();
        assert_ne!(
            $module_information(
                process,
                module,
                &mut module_info,
                size_of::<MODULEINFO>() as u32,
            ),
            0
        );
        assert_eq!(module_info.lpBaseOfDll, module);
        assert!(module_info.SizeOfImage > 0);

        let mut mapped_a = [0u8; 1024];
        assert_ne!(
            $mapped_name_a(
                process,
                module,
                mapped_a.as_mut_ptr(),
                mapped_a.len() as u32
            ),
            0
        );
        assert_ne!(mapped_a[0], 0);
        let mut mapped_w = [0u16; 1024];
        assert_ne!(
            $mapped_name_w(
                process,
                module,
                mapped_w.as_mut_ptr(),
                mapped_w.len() as u32
            ),
            0
        );
        assert_ne!(mapped_w[0], 0);

        let mut image_a = [0u8; 1024];
        assert_ne!(
            $image_name_a(process, image_a.as_mut_ptr(), image_a.len() as u32),
            0
        );
        assert_ne!(image_a[0], 0);
        let mut image_w = [0u16; 1024];
        assert_ne!(
            $image_name_w(process, image_w.as_mut_ptr(), image_w.len() as u32),
            0
        );
        assert_ne!(image_w[0], 0);
    }};
}

macro_rules! exercise_memory_status_surface {
    (
        $empty_working_set:path,
        $initialize_ws_watch:path,
        $get_ws_changes:path,
        $get_ws_changes_ex:path,
        $query_working_set:path,
        $query_working_set_ex:path,
        $process_memory_info:path,
        $performance_info:path,
        $enum_page_files_a:path,
        $enum_page_files_w:path,
        $enum_device_drivers:path,
        $driver_base_a:path,
        $driver_base_w:path,
        $driver_file_a:path,
        $driver_file_w:path
    ) => {{
        let process = GetCurrentProcess();
        assert_ne!($empty_working_set(process), 0);
        assert_ne!($initialize_ws_watch(process), 0);

        let mut watch = vec![PSAPI_WS_WATCH_INFORMATION::default(); 65_536];
        assert_ne!(
            $get_ws_changes(process, watch.as_mut_ptr(), size_of_val(&watch[..]) as u32),
            0
        );
        let mut watch_ex = vec![PSAPI_WS_WATCH_INFORMATION_EX::default(); 32_768];
        let mut watch_ex_size = size_of_val(&watch_ex[..]) as u32;
        assert_ne!(
            $get_ws_changes_ex(process, watch_ex.as_mut_ptr(), &mut watch_ex_size),
            0
        );

        let mut working_set = vec![0usize; 128 * 1024];
        assert_ne!(
            $query_working_set(
                process,
                working_set.as_mut_ptr() as *mut core::ffi::c_void,
                size_of_val(&working_set[..]) as u32,
            ),
            0
        );
        assert_ne!(
            $query_working_set_ex(
                process,
                working_set.as_mut_ptr() as *mut core::ffi::c_void,
                size_of_val(&working_set[..]) as u32,
            ),
            0
        );

        let mut counters = PROCESS_MEMORY_COUNTERS {
            cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            ..PROCESS_MEMORY_COUNTERS::default()
        };
        assert_ne!(
            $process_memory_info(
                process,
                &mut counters,
                size_of::<PROCESS_MEMORY_COUNTERS>() as u32
            ),
            0
        );
        assert!(counters.WorkingSetSize > 0);

        let mut performance = PERFORMANCE_INFORMATION {
            cb: size_of::<PERFORMANCE_INFORMATION>() as u32,
            ..PERFORMANCE_INFORMATION::default()
        };
        assert_ne!(
            $performance_info(
                &mut performance,
                size_of::<PERFORMANCE_INFORMATION>() as u32
            ),
            0
        );
        assert!(performance.PageSize > 0);

        let mut page_files_a = 0usize;
        assert_ne!(
            $enum_page_files_a(
                Some(count_page_file_a),
                &raw mut page_files_a as *mut core::ffi::c_void,
            ),
            0
        );
        let mut page_files_w = 0usize;
        assert_ne!(
            $enum_page_files_w(
                Some(count_page_file_w),
                &raw mut page_files_w as *mut core::ffi::c_void,
            ),
            0
        );

        let mut drivers = [ptr::null_mut(); 512];
        let mut drivers_needed = 0u32;
        assert_ne!(
            $enum_device_drivers(
                drivers.as_mut_ptr(),
                size_of_val(&drivers) as u32,
                &mut drivers_needed,
            ),
            0
        );
        assert!(drivers_needed as usize >= size_of::<*mut core::ffi::c_void>());
        let driver = drivers[0];

        let mut driver_base_a = [0u8; 1024];
        assert_ne!(
            $driver_base_a(
                driver,
                driver_base_a.as_mut_ptr(),
                driver_base_a.len() as u32
            ),
            0
        );
        assert_ne!(driver_base_a[0], 0);
        let mut driver_base_w = [0u16; 1024];
        assert_ne!(
            $driver_base_w(
                driver,
                driver_base_w.as_mut_ptr(),
                driver_base_w.len() as u32
            ),
            0
        );
        assert_ne!(driver_base_w[0], 0);
        let mut driver_file_a = [0u8; 1024];
        assert_ne!(
            $driver_file_a(
                driver,
                driver_file_a.as_mut_ptr(),
                driver_file_a.len() as u32
            ),
            0
        );
        assert_ne!(driver_file_a[0], 0);
        let mut driver_file_w = [0u16; 1024];
        assert_ne!(
            $driver_file_w(
                driver,
                driver_file_w.as_mut_ptr(),
                driver_file_w.len() as u32
            ),
            0
        );
        assert_ne!(driver_file_w[0], 0);
    }};
}

#[test]
fn process_and_module_query_surfaces_execute() {
    unsafe {
        exercise_process_module_surface!(
            EnumProcesses,
            EnumProcessModules,
            EnumProcessModulesEx,
            GetModuleBaseNameA,
            GetModuleBaseNameW,
            GetModuleFileNameExA,
            GetModuleFileNameExW,
            GetModuleInformation,
            GetMappedFileNameA,
            GetMappedFileNameW,
            GetProcessImageFileNameA,
            GetProcessImageFileNameW
        );
        exercise_process_module_surface!(
            K32EnumProcesses,
            K32EnumProcessModules,
            K32EnumProcessModulesEx,
            K32GetModuleBaseNameA,
            K32GetModuleBaseNameW,
            K32GetModuleFileNameExA,
            K32GetModuleFileNameExW,
            K32GetModuleInformation,
            K32GetMappedFileNameA,
            K32GetMappedFileNameW,
            K32GetProcessImageFileNameA,
            K32GetProcessImageFileNameW
        );
    }
}

#[test]
fn memory_system_status_and_driver_query_surfaces_execute() {
    unsafe {
        exercise_memory_status_surface!(
            EmptyWorkingSet,
            InitializeProcessForWsWatch,
            GetWsChanges,
            GetWsChangesEx,
            QueryWorkingSet,
            QueryWorkingSetEx,
            GetProcessMemoryInfo,
            GetPerformanceInfo,
            EnumPageFilesA,
            EnumPageFilesW,
            EnumDeviceDrivers,
            GetDeviceDriverBaseNameA,
            GetDeviceDriverBaseNameW,
            GetDeviceDriverFileNameA,
            GetDeviceDriverFileNameW
        );
        exercise_memory_status_surface!(
            K32EmptyWorkingSet,
            K32InitializeProcessForWsWatch,
            K32GetWsChanges,
            K32GetWsChangesEx,
            K32QueryWorkingSet,
            K32QueryWorkingSetEx,
            K32GetProcessMemoryInfo,
            K32GetPerformanceInfo,
            K32EnumPageFilesA,
            K32EnumPageFilesW,
            K32EnumDeviceDrivers,
            K32GetDeviceDriverBaseNameA,
            K32GetDeviceDriverBaseNameW,
            K32GetDeviceDriverFileNameA,
            K32GetDeviceDriverFileNameW
        );
    }
}
