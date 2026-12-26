#![cfg(windows)]

use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HMODULE};
use windows_sys::Win32::System::ProcessStatus::*;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ,
};

static PAGEFILE_VISITS: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn pagefile_callback_a(
    _context: *mut core::ffi::c_void,
    info: *mut ENUM_PAGE_FILE_INFORMATION,
    filename: windows_sys::core::PCSTR,
) -> i32 {
    assert!(!info.is_null());
    assert!(!filename.is_null());
    PAGEFILE_VISITS.fetch_add(1, Ordering::Relaxed);
    1
}

unsafe extern "system" fn pagefile_callback_w(
    _context: *mut core::ffi::c_void,
    info: *mut ENUM_PAGE_FILE_INFORMATION,
    filename: windows_sys::core::PCWSTR,
) -> i32 {
    assert!(!info.is_null());
    assert!(!filename.is_null());
    PAGEFILE_VISITS.fetch_add(1, Ordering::Relaxed);
    1
}

unsafe fn own_process() -> HANDLE {
    unsafe {
        let process = OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
            0,
            GetCurrentProcessId(),
        );
        assert!(!process.is_null());
        process
    }
}

fn ascii_len(buffer: &[u8]) -> usize {
    buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len())
}

fn wide_len(buffer: &[u16]) -> usize {
    buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len())
}

macro_rules! module_queries {
    ($process:expr, $module:expr, $base_a:ident, $base_w:ident, $file_a:ident, $file_w:ident, $info_fn:ident) => {{
        let mut base_a = [0u8; 260];
        let mut base_w = [0u16; 260];
        let mut file_a = [0u8; 1024];
        let mut file_w = [0u16; 1024];
        assert!($base_a($process, $module, base_a.as_mut_ptr(), base_a.len() as u32) > 0);
        assert!($base_w($process, $module, base_w.as_mut_ptr(), base_w.len() as u32) > 0);
        assert!($file_a($process, $module, file_a.as_mut_ptr(), file_a.len() as u32) > 0);
        assert!($file_w($process, $module, file_w.as_mut_ptr(), file_w.len() as u32) > 0);
        let base = ascii_len(&base_a);
        assert!(base > 0);
        let file_len = ascii_len(&file_a);
        assert!(file_len >= base);
        assert!(base_a[..base].eq_ignore_ascii_case(&file_a[file_len - base..file_len]));
        let mut info = MODULEINFO::default();
        assert_ne!(
            $info_fn(
                $process,
                $module,
                &mut info,
                std::mem::size_of::<MODULEINFO>() as u32,
            ),
            0
        );
        assert!(!info.lpBaseOfDll.is_null());
        assert!(info.SizeOfImage > 0);
    }};
}

#[test]
fn process_and_module_enumeration_queries_execute_for_psapi_and_k32() {
    unsafe {
        let own_pid = GetCurrentProcessId();

        let mut pids = [0u32; 8192];
        let mut needed = 0u32;
        assert_ne!(
            EnumProcesses(
                pids.as_mut_ptr(),
                std::mem::size_of_val(&pids) as u32,
                &mut needed
            ),
            0
        );
        let count = needed as usize / 4;
        assert!(count > 0 && count <= pids.len());
        assert!(pids[..count].contains(&own_pid));

        needed = 0;
        assert_ne!(
            K32EnumProcesses(
                pids.as_mut_ptr(),
                std::mem::size_of_val(&pids) as u32,
                &mut needed
            ),
            0
        );
        assert!(pids[..(needed as usize / 4).min(pids.len())].contains(&own_pid));

        let process = own_process();

        let mut modules = [ptr::null_mut::<core::ffi::c_void>() as HMODULE; 1024];
        let mut bytes = 0u32;
        assert_ne!(
            EnumProcessModules(
                process,
                modules.as_mut_ptr(),
                std::mem::size_of_val(&modules) as u32,
                &mut bytes
            ),
            0
        );
        let module_count = bytes as usize / std::mem::size_of::<HMODULE>();
        assert!(module_count > 0);
        let main_module = modules[0];
        assert!(!main_module.is_null());

        let mut bytes_ex = 0u32;
        assert_ne!(
            EnumProcessModulesEx(
                process,
                modules.as_mut_ptr(),
                std::mem::size_of_val(&modules) as u32,
                &mut bytes_ex,
                LIST_MODULES_ALL,
            ),
            0
        );
        assert!(bytes_ex >= bytes);

        let mut kbytes = 0u32;
        assert_ne!(
            K32EnumProcessModules(
                process,
                modules.as_mut_ptr(),
                std::mem::size_of_val(&modules) as u32,
                &mut kbytes
            ),
            0
        );
        assert!(kbytes > 0);
        let mut kbytes_ex = 0u32;
        assert_ne!(
            K32EnumProcessModulesEx(
                process,
                modules.as_mut_ptr(),
                std::mem::size_of_val(&modules) as u32,
                &mut kbytes_ex,
                LIST_MODULES_ALL,
            ),
            0
        );
        assert!(kbytes_ex > 0);

        module_queries!(
            process,
            main_module,
            GetModuleBaseNameA,
            GetModuleBaseNameW,
            GetModuleFileNameExA,
            GetModuleFileNameExW,
            GetModuleInformation
        );
        module_queries!(
            process,
            main_module,
            K32GetModuleBaseNameA,
            K32GetModuleBaseNameW,
            K32GetModuleFileNameExA,
            K32GetModuleFileNameExW,
            K32GetModuleInformation
        );

        let mut image_a = [0u8; 1024];
        let mut image_w = [0u16; 1024];
        assert!(GetProcessImageFileNameA(process, image_a.as_mut_ptr(), image_a.len() as u32) > 0);
        assert!(GetProcessImageFileNameW(process, image_w.as_mut_ptr(), image_w.len() as u32) > 0);
        assert!(
            K32GetProcessImageFileNameA(process, image_a.as_mut_ptr(), image_a.len() as u32) > 0
        );
        assert!(
            K32GetProcessImageFileNameW(process, image_w.as_mut_ptr(), image_w.len() as u32) > 0
        );

        let mut mapped_a = [0u8; 1024];
        let mut mapped_w = [0u16; 1024];
        assert!(
            GetMappedFileNameA(
                process,
                main_module.cast(),
                mapped_a.as_mut_ptr(),
                mapped_a.len() as u32
            ) > 0
        );
        assert!(
            GetMappedFileNameW(
                process,
                main_module.cast(),
                mapped_w.as_mut_ptr(),
                mapped_w.len() as u32
            ) > 0
        );
        assert!(
            K32GetMappedFileNameA(
                process,
                main_module.cast(),
                mapped_a.as_mut_ptr(),
                mapped_a.len() as u32
            ) > 0
        );
        assert!(
            K32GetMappedFileNameW(
                process,
                main_module.cast(),
                mapped_w.as_mut_ptr(),
                mapped_w.len() as u32
            ) > 0
        );
        assert!(wide_len(&mapped_w) > 0);

        let mut counters = PROCESS_MEMORY_COUNTERS::default();
        counters.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        assert_ne!(GetProcessMemoryInfo(process, &mut counters, counters.cb), 0);
        assert!(counters.WorkingSetSize > 0);
        assert_ne!(
            K32GetProcessMemoryInfo(process, &mut counters, counters.cb),
            0
        );

        let mut performance = PERFORMANCE_INFORMATION::default();
        performance.cb = std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32;
        assert_ne!(GetPerformanceInfo(&mut performance, performance.cb), 0);
        assert!(performance.ProcessCount > 0);
        assert!(performance.PageSize >= 4096);
        assert_ne!(K32GetPerformanceInfo(&mut performance, performance.cb), 0);

        let mut ws = vec![0usize; 65536];
        assert_ne!(
            QueryWorkingSet(
                process,
                ws.as_mut_ptr().cast(),
                (ws.len() * std::mem::size_of::<usize>()) as u32
            ),
            0
        );
        assert!(ws[0] > 0);
        assert_ne!(
            K32QueryWorkingSet(
                process,
                ws.as_mut_ptr().cast(),
                (ws.len() * std::mem::size_of::<usize>()) as u32
            ),
            0
        );
        assert_ne!(
            QueryWorkingSetEx(
                process,
                ws.as_mut_ptr().cast(),
                (ws.len() * std::mem::size_of::<usize>()) as u32
            ),
            0
        );
        assert_ne!(
            K32QueryWorkingSetEx(
                process,
                ws.as_mut_ptr().cast(),
                (ws.len() * std::mem::size_of::<usize>()) as u32
            ),
            0
        );

        assert_ne!(CloseHandle(process), 0);
    }
}

#[test]
fn drivers_pagefiles_ws_watch_and_working_set_trim_execute() {
    unsafe {
        let mut drivers = [ptr::null_mut::<core::ffi::c_void>(); 1024];
        let mut needed = 0u32;
        assert_ne!(
            EnumDeviceDrivers(
                drivers.as_mut_ptr(),
                std::mem::size_of_val(&drivers) as u32,
                &mut needed,
            ),
            0
        );
        let count = needed as usize / std::mem::size_of::<*mut core::ffi::c_void>();
        assert!(count > 0);
        let driver = drivers[..count.min(drivers.len())]
            .iter()
            .copied()
            .find(|driver| !driver.is_null())
            .unwrap_or(ptr::null_mut());

        let mut base_a = [0u8; 260];
        let mut base_w = [0u16; 260];
        let mut file_a = [0u8; 1024];
        let mut file_w = [0u16; 1024];
        let base_a_len = GetDeviceDriverBaseNameA(driver, base_a.as_mut_ptr(), base_a.len() as u32);
        let base_w_len = GetDeviceDriverBaseNameW(driver, base_w.as_mut_ptr(), base_w.len() as u32);
        let file_a_len = GetDeviceDriverFileNameA(driver, file_a.as_mut_ptr(), file_a.len() as u32);
        let file_w_len = GetDeviceDriverFileNameW(driver, file_w.as_mut_ptr(), file_w.len() as u32);
        assert_ne!(
            K32EnumDeviceDrivers(
                drivers.as_mut_ptr(),
                std::mem::size_of_val(&drivers) as u32,
                &mut needed,
            ),
            0
        );
        let kbase_a_len =
            K32GetDeviceDriverBaseNameA(driver, base_a.as_mut_ptr(), base_a.len() as u32);
        let kbase_w_len =
            K32GetDeviceDriverBaseNameW(driver, base_w.as_mut_ptr(), base_w.len() as u32);
        let kfile_a_len =
            K32GetDeviceDriverFileNameA(driver, file_a.as_mut_ptr(), file_a.len() as u32);
        let kfile_w_len =
            K32GetDeviceDriverFileNameW(driver, file_w.as_mut_ptr(), file_w.len() as u32);
        assert_eq!(base_a_len, kbase_a_len);
        assert_eq!(base_w_len, kbase_w_len);
        assert_eq!(file_a_len, kfile_a_len);
        assert_eq!(file_w_len, kfile_w_len);
        if !driver.is_null() {
            assert!(base_a_len > 0);
            assert!(base_w_len > 0);
            assert!(file_a_len > 0);
            assert!(file_w_len > 0);
            assert!(ascii_len(&base_a) > 0);
            assert!(wide_len(&base_w) > 0);
        }

        PAGEFILE_VISITS.store(0, Ordering::Relaxed);
        assert_ne!(
            EnumPageFilesA(Some(pagefile_callback_a), ptr::null_mut()),
            0
        );
        assert_ne!(
            EnumPageFilesW(Some(pagefile_callback_w), ptr::null_mut()),
            0
        );
        assert_ne!(
            K32EnumPageFilesA(Some(pagefile_callback_a), ptr::null_mut()),
            0
        );
        assert_ne!(
            K32EnumPageFilesW(Some(pagefile_callback_w), ptr::null_mut()),
            0
        );

        let process = GetCurrentProcess();
        assert_ne!(InitializeProcessForWsWatch(process), 0);
        assert_ne!(K32InitializeProcessForWsWatch(process), 0);

        let mut holders: Vec<Vec<u8>> = Vec::new();
        let mut dirty_fresh = |holders: &mut Vec<Vec<u8>>| {
            let mut fresh = vec![0u8; 4096 * 4];
            for byte in fresh.iter_mut().step_by(997) {
                *byte = 0x5a;
            }
            std::hint::black_box(&fresh);
            holders.push(fresh);
        };

        let mut watch = vec![PSAPI_WS_WATCH_INFORMATION::default(); 64];
        dirty_fresh(&mut holders);
        assert_ne!(
            GetWsChanges(
                process,
                watch.as_mut_ptr(),
                std::mem::size_of_val(&*watch) as u32,
            ),
            0
        );
        dirty_fresh(&mut holders);
        assert_ne!(
            K32GetWsChanges(
                process,
                watch.as_mut_ptr(),
                std::mem::size_of_val(&*watch) as u32,
            ),
            0
        );

        let mut watch_ex = vec![PSAPI_WS_WATCH_INFORMATION_EX::default(); 64];
        dirty_fresh(&mut holders);
        let mut ex_bytes = std::mem::size_of_val(&*watch_ex) as u32;
        assert_ne!(
            GetWsChangesEx(process, watch_ex.as_mut_ptr(), &mut ex_bytes),
            0
        );
        dirty_fresh(&mut holders);
        let mut ex_bytes_k32 = std::mem::size_of_val(&*watch_ex) as u32;
        assert_ne!(
            K32GetWsChangesEx(process, watch_ex.as_mut_ptr(), &mut ex_bytes_k32),
            0
        );
        drop(holders);

        assert_ne!(EmptyWorkingSet(process), 0);
        assert_ne!(K32EmptyWorkingSet(process), 0);
    }
}
