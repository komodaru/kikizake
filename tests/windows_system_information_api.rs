#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, SYSTEMTIME};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LookupPrivilegeValueW, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
    TOKEN_QUERY,
};
use windows_sys::Win32::System::Threading::OpenProcessToken;
use windows_sys::Win32::Foundation::FreeLibrary;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::SystemInformation::*;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

fn ascii_len(buffer: &[u8]) -> usize {
    buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len())
}

fn wide_len(buffer: &[u16]) -> usize {
    buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len())
}

fn wide_text(buffer: &[u16]) -> String {
    String::from_utf16_lossy(&buffer[..wide_len(buffer)])
}

fn ascii_text(buffer: &[u8]) -> String {
    String::from_utf8_lossy(&buffer[..ascii_len(buffer)]).into_owned()
}

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn lookup_time_privilege() -> u64 {
    unsafe {
        let mut luid = windows_sys::Win32::Foundation::LUID::default();
        let name = wide_string("SeSystemtimePrivilege");
        assert_ne!(
            LookupPrivilegeValueW(ptr::null(), name.as_ptr(), &mut luid),
            0
        );
        ((luid.HighPart as u64) << 32) | luid.LowPart as u64
    }
}

unsafe fn disable_time_privilege() {
    unsafe {
        let mut token: HANDLE = ptr::null_mut();
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        ) == 0
        {
            return;
        }
        let luid = lookup_time_privilege();
        let privileges = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [windows_sys::Win32::Security::LUID_AND_ATTRIBUTES {
                Luid: windows_sys::Win32::Foundation::LUID {
                    LowPart: luid as u32,
                    HighPart: (luid >> 32) as u32 as i32,
                },
                Attributes: 0,
            }],
        };
        AdjustTokenPrivileges(token, 0, &privileges, 0, ptr::null_mut(), ptr::null_mut());
        CloseHandle(token);
    }
}

#[test]
fn system_info_version_time_and_memory_queries_execute() {
    unsafe {
        let mut info = SYSTEM_INFO::default();
        GetSystemInfo(&mut info);
        assert!(info.dwPageSize >= 4096);
        assert!(info.dwNumberOfProcessors > 0);
        let mut native = SYSTEM_INFO::default();
        GetNativeSystemInfo(&mut native);
        assert!(native.dwPageSize >= info.dwPageSize || native.dwPageSize >= 4096);

        let mut utc = SYSTEMTIME::default();
        let mut local = SYSTEMTIME::default();
        GetSystemTime(&mut utc);
        GetLocalTime(&mut local);
        assert!(utc.wYear >= 2024 && utc.wMonth >= 1 && utc.wMonth <= 12);
        assert!(local.wYear >= 2024);

        let mut filetime = windows_sys::Win32::Foundation::FILETIME::default();
        GetSystemTimeAsFileTime(&mut filetime);
        assert!(filetime.dwHighDateTime > 0);
        let mut precise = windows_sys::Win32::Foundation::FILETIME::default();
        GetSystemTimePreciseAsFileTime(&mut precise);
        assert!(precise.dwHighDateTime > 0);

        let tick32 = GetTickCount();
        let tick64 = GetTickCount64();
        assert!(tick64 >= tick32 as u64);

        let version = GetVersion();
        assert!(version & 0xff >= 6);

        let mut exw = OSVERSIONINFOEXW::default();
        exw.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOEXW>() as u32;
        assert_ne!(GetVersionExW((&raw mut exw).cast()), 0);
        assert_eq!(exw.dwMajorVersion, version & 0xff);
        assert_eq!(exw.dwMinorVersion, (version >> 8) & 0xff);
        assert!(exw.dwBuildNumber > 0);
        let mut exa = OSVERSIONINFOEXA::default();
        exa.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOEXA>() as u32;
        assert_ne!(GetVersionExA((&raw mut exa).cast()), 0);
        assert_eq!(exa.dwMajorVersion, exw.dwMajorVersion);
        assert_eq!(exa.dwBuildNumber, exw.dwBuildNumber);

        let mut memory = MEMORYSTATUS::default();
        memory.dwLength = std::mem::size_of::<MEMORYSTATUS>() as u32;
        GlobalMemoryStatus(&mut memory);
        assert!(memory.dwTotalPhys > 0);
        let mut memory_ex = MEMORYSTATUSEX::default();
        memory_ex.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        assert_ne!(GlobalMemoryStatusEx(&mut memory_ex), 0);
        assert!(memory_ex.ullTotalPhys >= memory.dwTotalPhys as u64 / 2);

        let mut product = 0u32;
        assert_ne!(GetProductInfo(10, 0, 0, 0, &mut product), 0);
        assert!(product != 0);
        let mut rtl_product = 0u32;
        assert!(RtlGetProductInfo(10, 0, 0, 0, &mut rtl_product));
        assert_eq!(rtl_product, product);

        let mut firmware = FirmwareTypeUnknown;
        assert_ne!(GetFirmwareType(&mut firmware), 0);
        assert!(firmware == FirmwareTypeBios || firmware == FirmwareTypeUefi);

        let mut installed_memory = 0u64;
        assert_ne!(GetPhysicallyInstalledSystemMemory(&mut installed_memory), 0);
        assert!(installed_memory >= 1024 * 1024);

        let dep = GetSystemDEPPolicy();
        assert!(dep <= DEPTotalPolicyCount);

        let mut adjustment = 0u32;
        let mut increment = 0u32;
        let mut disabled = 0;
        assert_ne!(
            GetSystemTimeAdjustment(&mut adjustment, &mut increment, &mut disabled),
            0
        );
        let mut precise_adjustment = 0u64;
        let mut precise_increment = 0u64;
        let mut precise_disabled = 0;
        assert_ne!(
            GetSystemTimeAdjustmentPrecise(
                &mut precise_adjustment,
                &mut precise_increment,
                &mut precise_disabled,
            ),
            0
        );

        let _ = IsUserCetAvailableInEnvironment(USER_CET_ENVIRONMENT_SGX2_ENCLAVE);
        let _ = IsUserCetAvailableInEnvironment(USER_CET_ENVIRONMENT_VBS_BASIC_ENCLAVE);

        let mut machine_supported = 0;
        let hr = IsWow64GuestMachineSupported(IMAGE_FILE_MACHINE_I386, &mut machine_supported);
        assert!(hr >= 0);
        assert_ne!(machine_supported, 0);

        let deployment = RtlOsDeploymentState(0);
        assert!(deployment >= 0);

        let mut uap = 0u64;
        let mut family = 0u32;
        let mut form = 0u32;
        RtlGetDeviceFamilyInfoEnum(&mut uap, &mut family, &mut form);
        assert_ne!(uap, 0);
        assert_ne!(family, 0);

        let mut family_size = 0u32;
        let mut form_size = 0u32;
        let status = RtlConvertDeviceFamilyInfoToString(
            &mut family_size,
            &mut form_size,
            ptr::null_mut(),
            ptr::null_mut(),
        );
        assert_ne!(status, 0);
        assert!(family_size > 0 && form_size > 0);
        let mut family_buffer = vec![0u16; family_size as usize];
        let mut form_buffer = vec![0u16; form_size as usize];
        let status = RtlConvertDeviceFamilyInfoToString(
            &mut family_size,
            &mut form_size,
            family_buffer.as_mut_ptr(),
            form_buffer.as_mut_ptr(),
        );
        assert_eq!(status, 0);
        assert!(wide_len(&family_buffer) > 0);
        assert!(wide_len(&form_buffer) > 0);
    }
}

const VER_GREATER_EQUAL_COND: u8 = 3;

#[test]
fn version_condition_masks_and_dynamic_ntdll_queries_execute() {
    unsafe {
        let mut mask = VerSetConditionMask(0, VER_MAJORVERSION, VER_GREATER_EQUAL_COND);
        mask = VerSetConditionMask(mask, VER_MINORVERSION, VER_GREATER_EQUAL_COND);
        let mut exw = OSVERSIONINFOEXW::default();
        exw.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOEXW>() as u32;
        exw.dwMajorVersion = 6;
        exw.dwMinorVersion = 0;
        assert_ne!(
            VerifyVersionInfoW(&mut exw, VER_MAJORVERSION | VER_MINORVERSION, mask),
            0
        );
        let mut exa = OSVERSIONINFOEXA::default();
        exa.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOEXA>() as u32;
        exa.dwMajorVersion = 6;
        exa.dwMinorVersion = 0;
        assert_ne!(
            VerifyVersionInfoA(&mut exa, VER_MAJORVERSION | VER_MINORVERSION, mask),
            0
        );
        assert_eq!(
            RtlSwitchedVVI(&exw, VER_MAJORVERSION | VER_MINORVERSION, mask),
            0
        );

        let mut too_new = OSVERSIONINFOEXW::default();
        too_new.dwOSVersionInfoSize = std::mem::size_of::<OSVERSIONINFOEXW>() as u32;
        too_new.dwMajorVersion = 99;
        assert_eq!(
            VerifyVersionInfoW(&mut too_new, VER_MAJORVERSION | VER_MINORVERSION, mask),
            0
        );
        assert_ne!(
            RtlSwitchedVVI(&too_new, VER_MAJORVERSION | VER_MINORVERSION, mask),
            0
        );

        let ntdll_name = wide_string("ntdll.dll");
        let ntdll = LoadLibraryW(ntdll_name.as_ptr());
        assert!(!ntdll.is_null());
        let name = b"RtlGetSystemGlobalData\0";
        let global_data = GetProcAddress(ntdll, name.as_ptr());
        assert!(global_data.is_some());
        let global_data: unsafe extern "system" fn(u32, *mut core::ffi::c_void, u32) -> u32 =
            std::mem::transmute(global_data.unwrap());
        let mut seed = 0u64;
        assert_eq!(global_data(1, (&raw mut seed).cast(), 8), 0);
        let mut value32 = 0u32;
        assert_eq!(global_data(6, (&raw mut value32).cast(), 4), 0);
        let mut small = 0u64;
        assert_ne!(global_data(1, (&raw mut small).cast(), 4), 0);

        let kernel32_name = wide_string("kernel32.dll");
        let kernel32 = LoadLibraryW(kernel32_name.as_ptr());
        assert!(!kernel32.is_null());
        let attestation_name = b"GetRuntimeAttestationReport\0";
        if let Some(report) = GetProcAddress(kernel32, attestation_name.as_ptr()) {
            let report: unsafe extern "system" fn(
                u32,
                *mut core::ffi::c_void,
                *mut u32,
                u32,
                *mut u64,
                *mut core::ffi::c_void,
                u32,
                *mut u32,
            ) -> u32 = std::mem::transmute(report);
            let mut size = 0u32;
            let mut additional = 0u64;
            let mut written = 0u32;
            let _ = report(
                0,
                ptr::null_mut(),
                &mut size,
                0,
                &mut additional,
                ptr::null_mut(),
                0,
                &mut written,
            );
        }
        let kernelbase_name = wide_string("kernelbase.dll");
        let kernelbase = LoadLibraryW(kernelbase_name.as_ptr());
        assert!(!kernelbase.is_null());
        let leap_name = b"GetSystemLeapSecondInformation\0";
        let leap = GetProcAddress(kernelbase, leap_name.as_ptr());
        assert!(leap.is_some());
        let leap: unsafe extern "system" fn(*mut i32, *mut u32) -> i32 =
            std::mem::transmute(leap.unwrap());
        let mut leap_enabled = 0;
        let mut leap_flags = 0u32;
        assert_ne!(leap(&mut leap_enabled, &mut leap_flags), 0);

        assert_ne!(FreeLibrary(kernelbase), 0);
        assert_ne!(FreeLibrary(kernel32), 0);
        assert_ne!(FreeLibrary(ntdll), 0);
    }
}

#[test]
fn directories_computer_names_firmware_and_processor_topology_execute() {
    unsafe {
        let mut sysdir_a = [0u8; 260];
        let mut sysdir_w = [0u16; 260];
        assert!(GetSystemDirectoryA(sysdir_a.as_mut_ptr(), sysdir_a.len() as u32) > 0);
        assert!(GetSystemDirectoryW(sysdir_w.as_mut_ptr(), sysdir_w.len() as u32) > 0);
        assert!(
            ascii_text(&sysdir_a)
                .to_ascii_lowercase()
                .ends_with("system32")
        );
        assert!(
            wide_text(&sysdir_w)
                .to_ascii_lowercase()
                .ends_with("system32")
        );

        let mut windir_a = [0u8; 260];
        let mut windir_w = [0u16; 260];
        assert!(GetWindowsDirectoryA(windir_a.as_mut_ptr(), windir_a.len() as u32) > 0);
        assert!(GetWindowsDirectoryW(windir_w.as_mut_ptr(), windir_w.len() as u32) > 0);
        assert!(
            ascii_text(&windir_a)
                .to_ascii_lowercase()
                .ends_with("windows")
        );
        assert!(
            wide_text(&windir_w)
                .to_ascii_lowercase()
                .ends_with("windows")
        );

        let mut syswin_a = [0u8; 260];
        let mut syswin_w = [0u16; 260];
        assert!(GetSystemWindowsDirectoryA(syswin_a.as_mut_ptr(), syswin_a.len() as u32) > 0);
        assert!(GetSystemWindowsDirectoryW(syswin_w.as_mut_ptr(), syswin_w.len() as u32) > 0);

        let mut wow_a = [0u8; 260];
        let mut wow_w = [0u16; 260];
        assert!(GetSystemWow64DirectoryA(wow_a.as_mut_ptr(), wow_a.len() as u32) > 0);
        assert!(GetSystemWow64DirectoryW(wow_w.as_mut_ptr(), wow_w.len() as u32) > 0);
        assert!(
            ascii_text(&wow_a)
                .to_ascii_lowercase()
                .ends_with("syswow64")
        );

        let mut wow2_a = [0u8; 260];
        let mut wow2_w = [0u16; 260];
        assert!(
            GetSystemWow64Directory2A(
                wow2_a.as_mut_ptr(),
                wow2_a.len() as u32,
                IMAGE_FILE_MACHINE_I386
            ) > 0
        );
        assert!(
            GetSystemWow64Directory2W(
                wow2_w.as_mut_ptr(),
                wow2_w.len() as u32,
                IMAGE_FILE_MACHINE_I386
            ) > 0
        );
        let mut wow2_amd64 = [0u16; 260];
        let _ = GetSystemWow64Directory2W(
            wow2_amd64.as_mut_ptr(),
            wow2_amd64.len() as u32,
            IMAGE_FILE_MACHINE_AMD64,
        );

        for nametype in [
            ComputerNameNetBIOS,
            ComputerNameDnsHostname,
            ComputerNameDnsFullyQualified,
            ComputerNamePhysicalNetBIOS,
            ComputerNamePhysicalDnsHostname,
            ComputerNamePhysicalDnsFullyQualified,
        ] {
            let mut size = 256u32;
            let mut name_w = [0u16; 256];
            assert_ne!(
                GetComputerNameExW(nametype, name_w.as_mut_ptr(), &mut size),
                0
            );
            assert!(wide_len(&name_w) > 0);
            let mut size_a = 256u32;
            let mut name_a = [0u8; 256];
            assert_ne!(
                GetComputerNameExA(nametype, name_a.as_mut_ptr(), &mut size_a),
                0
            );
            assert!(ascii_len(&name_a) > 0);
        }

        let mut host = [0u16; 256];
        let mut host_size = 256u32;
        assert_ne!(
            GetComputerNameExW(ComputerNameDnsHostname, host.as_mut_ptr(), &mut host_size),
            0
        );
        let mut converted = [0u16; 256];
        let mut converted_size = 256u32;
        assert_ne!(
            DnsHostnameToComputerNameExW(
                host.as_ptr(),
                converted.as_mut_ptr(),
                &mut converted_size
            ),
            0
        );
        assert!(wide_len(&converted) > 0);

        let mut firmware_tables = [0u32; 16];
        let table_bytes = EnumSystemFirmwareTables(
            RSMB,
            firmware_tables.as_mut_ptr().cast(),
            std::mem::size_of_val(&firmware_tables) as u32,
        );
        assert!(table_bytes >= 4);
        let table_id = firmware_tables[0];
        let table_size = GetSystemFirmwareTable(RSMB, table_id, ptr::null_mut(), 0);
        assert!(table_size > 0);
        let mut table_data = vec![0u8; table_size as usize];
        let read = GetSystemFirmwareTable(RSMB, table_id, table_data.as_mut_ptr(), table_size);
        assert_eq!(read, table_size);
        assert!(table_data.iter().any(|&byte| byte != 0));

        let mut length = 0u32;
        assert_eq!(
            GetLogicalProcessorInformation(ptr::null_mut(), &mut length),
            0
        );
        assert!(length > 0);
        assert_eq!(GetLastError(), 122);
        let entries = length as usize / std::mem::size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>();
        let mut processors = vec![SYSTEM_LOGICAL_PROCESSOR_INFORMATION::default(); entries];
        assert_ne!(
            GetLogicalProcessorInformation(processors.as_mut_ptr(), &mut length),
            0
        );
        assert!(entries > 0);
        assert!(
            processors
                .iter()
                .any(|entry| entry.Relationship == 0 || entry.Relationship == 3)
        );

        let mut ex_length = 0u32;
        assert_eq!(
            GetLogicalProcessorInformationEx(0, ptr::null_mut(), &mut ex_length),
            0
        );
        assert!(ex_length > 0);
        let mut ex_buffer = vec![0u8; ex_length as usize];
        assert_ne!(
            GetLogicalProcessorInformationEx(0, ex_buffer.as_mut_ptr().cast(), &mut ex_length),
            0
        );

        let mut cycles = vec![SYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION::default(); 256];
        let mut cycle_length = std::mem::size_of_val(&*cycles) as u32;
        assert_ne!(
            GetProcessorSystemCycleTime(0, cycles.as_mut_ptr(), &mut cycle_length),
            0
        );
        let cycle_count =
            cycle_length as usize / std::mem::size_of::<SYSTEM_PROCESSOR_CYCLE_TIME_INFORMATION>();
        assert!(cycle_count > 0);
        assert!(
            cycles[..cycle_count.min(256)]
                .iter()
                .any(|entry| entry.CycleTime > 0)
        );

        let mut cpu_length = 0u32;
        assert_eq!(
            GetSystemCpuSetInformation(ptr::null_mut(), 0, &mut cpu_length, GetCurrentProcess(), 0),
            0
        );
        assert!(cpu_length > 0);
        let mut cpu_buffer = vec![0u8; cpu_length as usize];
        assert_ne!(
            GetSystemCpuSetInformation(
                cpu_buffer.as_mut_ptr().cast(),
                cpu_length,
                &mut cpu_length,
                GetCurrentProcess(),
                0
            ),
            0
        );

        let mut manufacturing = 0;
        let _ = GetOsManufacturingMode(&mut manufacturing);
        let mut safeboot = 0u32;
        let _ = GetOsSafeBootMode(&mut safeboot);
        let _developer_state = GetDeveloperDriveEnablementState();
        let mut display_size = 0.0f64;
        let _ = GetIntegratedDisplaySize(&mut display_size);
    }
}

#[test]
fn machine_and_time_setters_fail_closed_or_restore_noop_values_execute() {
    unsafe {
        disable_time_privilege();

        let mut now = SYSTEMTIME::default();
        GetSystemTime(&mut now);
        let system_time_result = SetSystemTime(&now);
        if system_time_result == 0 {
            let error = GetLastError();
            assert!(
                error == 1314 || error == 5,
                "unexpected SetSystemTime error {error}"
            );
        }
        let mut local_now = SYSTEMTIME::default();
        GetLocalTime(&mut local_now);
        let local_time_result = SetLocalTime(&local_now);
        if local_time_result == 0 {
            let error = GetLastError();
            assert!(
                error == 1314 || error == 5,
                "unexpected SetLocalTime error {error}"
            );
        }

        let mut adjustment = 0u32;
        let mut increment = 0u32;
        let mut disabled = 0;
        assert_ne!(
            GetSystemTimeAdjustment(&mut adjustment, &mut increment, &mut disabled),
            0
        );
        let adjust_result = SetSystemTimeAdjustment(adjustment, disabled);
        if adjust_result == 0 {
            let error = GetLastError();
            assert!(
                error == 1314 || error == 5,
                "unexpected SetSystemTimeAdjustment error {error}"
            );
        }

        let mut precise_adjustment = 0u64;
        let mut precise_increment = 0u64;
        let mut precise_disabled = 0;
        assert_ne!(
            GetSystemTimeAdjustmentPrecise(
                &mut precise_adjustment,
                &mut precise_increment,
                &mut precise_disabled,
            ),
            0
        );
        let precise_result =
            SetSystemTimeAdjustmentPrecise(precise_adjustment, precise_disabled);
        if precise_result == 0 {
            let error = GetLastError();
            assert!(
                error == 1314 || error == 5,
                "unexpected SetSystemTimeAdjustmentPrecise error {error}"
            );
        }

        let long_name_text = "X".repeat(300);
        let long_name = wide_string(&long_name_text);
        assert_eq!(SetComputerNameW(long_name.as_ptr()), 0);
        assert_eq!(GetLastError(), 87);
        let long_name_a = vec![b'X'; 301];
        let mut long_name_terminated = long_name_a.clone();
        *long_name_terminated.last_mut().unwrap() = 0;
        assert_eq!(SetComputerNameA(long_name_terminated.as_ptr()), 0);
        assert_eq!(GetLastError(), 87);

        let mut invalid_type = 999i32;
        assert_eq!(SetComputerNameExW(invalid_type, long_name.as_ptr()), 0);
        assert_eq!(GetLastError(), 87);
        assert_eq!(
            SetComputerNameExA(invalid_type, long_name_terminated.as_ptr()),
            0
        );
        assert_eq!(GetLastError(), 87);
        invalid_type = 999i32;
        assert_eq!(SetComputerNameEx2W(invalid_type, 0, long_name.as_ptr()), 0);
        assert_eq!(GetLastError(), 87);

        let valid_type_long = wide_string(&"Y".repeat(300));
        assert_eq!(
            SetComputerNameExW(ComputerNamePhysicalDnsHostname, valid_type_long.as_ptr()),
            0
        );
        assert_eq!(GetLastError(), 87);
        assert_eq!(
            SetComputerNameEx2W(ComputerNamePhysicalDnsHostname, 0, valid_type_long.as_ptr()),
            0
        );
        assert_eq!(GetLastError(), 87);

        let mut verify = SYSTEMTIME::default();
        GetSystemTime(&mut verify);
        assert!(verify.wYear >= 2024 && verify.wYear <= 2100);
    }
}
