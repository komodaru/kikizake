#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::Services::*;

fn wide_string(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn nul_terminated(text: &str) -> Vec<u8> {
    text.bytes().chain(std::iter::once(0)).collect()
}

const SC_MANAGER_ENUMERATE: u32 = 4;
const GENERIC_READ: u32 = 0x80000000;

#[test]
fn scm_enumeration_and_lock_status_execute() {
    unsafe {
        let scm = OpenSCManagerW(ptr::null(), ptr::null(), SC_MANAGER_ENUMERATE);
        assert!(
            !scm.is_null(),
            "OpenSCManagerW failed with {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut bytes_needed = 0u32;
        let mut services_returned = 0u32;
        let mut resume = 0u32;
        EnumServicesStatusW(
            scm,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            ptr::null_mut(),
            0,
            &mut bytes_needed,
            &mut services_returned,
            &mut resume,
        );
        assert!(bytes_needed > 0, "no services bytes needed reported");
        let mut buffer = vec![0u8; bytes_needed as usize + 65536];
        let enum_ok = EnumServicesStatusW(
            scm,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            buffer.as_mut_ptr().cast(),
            buffer.len() as u32,
            &mut bytes_needed,
            &mut services_returned,
            &mut resume,
        );
        assert_ne!(enum_ok, 0, "EnumServicesStatusW failed");
        assert!(
            services_returned > 20,
            "suspiciously few services: {services_returned}"
        );
        eprintln!("enumerated {services_returned} win32 services");

        let mut ex_needed = 0u32;
        let mut ex_returned = 0u32;
        let mut ex_resume = 0u32;
        EnumServicesStatusExW(
            scm,
            0,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            ptr::null_mut(),
            0,
            &mut ex_needed,
            &mut ex_returned,
            &mut ex_resume,
            ptr::null(),
        );
        assert!(ex_needed > 0);
        let mut ex_buffer = vec![0u8; ex_needed as usize + 65536];
        let ex_ok = EnumServicesStatusExW(
            scm,
            0,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            ex_buffer.as_mut_ptr(),
            ex_buffer.len() as u32,
            &mut ex_needed,
            &mut ex_returned,
            &mut ex_resume,
            ptr::null(),
        );
        assert_ne!(ex_ok, 0, "EnumServicesStatusExW failed");
        assert!(ex_returned > 20);

        let mut a_needed = 0u32;
        let mut a_returned = 0u32;
        let mut a_resume = 0u32;
        let mut a_buffer = vec![0u8; 262144];
        let a_ok = EnumServicesStatusA(
            scm,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            a_buffer.as_mut_ptr().cast(),
            a_buffer.len() as u32,
            &mut a_needed,
            &mut a_returned,
            &mut a_resume,
        );
        assert_ne!(a_ok, 0, "EnumServicesStatusA failed");
        assert!(a_returned > 20);

        let mut ax_needed = 0u32;
        let mut ax_returned = 0u32;
        let mut ax_resume = 0u32;
        let ax_ok = EnumServicesStatusExA(
            scm,
            0,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            a_buffer.as_mut_ptr(),
            a_buffer.len() as u32,
            &mut ax_needed,
            &mut ax_returned,
            &mut ax_resume,
            ptr::null(),
        );
        assert_ne!(ax_ok, 0, "EnumServicesStatusExA failed");

        let scm_a = OpenSCManagerA(ptr::null(), ptr::null(), SC_MANAGER_ENUMERATE);
        assert!(!scm_a.is_null(), "OpenSCManagerA failed");
        assert_ne!(CloseServiceHandle(scm_a), 0);

        let lock = LockServiceDatabase(scm);
        if !lock.is_null() {
            let mut lock_buf = vec![0u8; 1024];
            let mut lock_needed = 0u32;
            let lock_ok =
                QueryServiceLockStatusW(scm, lock_buf.as_mut_ptr().cast(), 1024, &mut lock_needed);
            eprintln!("QueryServiceLockStatusW result {lock_ok}");
            let lock_a_ok =
                QueryServiceLockStatusA(scm, lock_buf.as_mut_ptr().cast(), 1024, &mut lock_needed);
            eprintln!("QueryServiceLockStatusA result {lock_a_ok}");
            assert_ne!(UnlockServiceDatabase(lock), 0);
        } else {
            eprintln!(
                "LockServiceDatabase failed with {}",
                windows_sys::Win32::Foundation::GetLastError()
            );
        }

        assert_ne!(CloseServiceHandle(scm), 0);
    }
}

#[test]
fn service_query_and_display_name_execute() {
    unsafe {
        let scm = OpenSCManagerW(ptr::null(), ptr::null(), GENERIC_READ);
        assert!(!scm.is_null(), "OpenSCManagerW read failed");

        let eventlog = wide_string("EventLog");
        let service = OpenServiceW(
            scm,
            eventlog.as_ptr(),
            SERVICE_QUERY_CONFIG | SERVICE_QUERY_STATUS,
        );
        assert!(
            !service.is_null(),
            "OpenServiceW EventLog failed with {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut status: SERVICE_STATUS = std::mem::zeroed();
        assert_ne!(
            QueryServiceStatus(service, &mut status),
            0,
            "QueryServiceStatus failed"
        );
        assert_ne!(status.dwCurrentState, 0);

        let mut status_ex_buf = vec![0u8; 512];
        let mut status_ex_needed = 0u32;
        let status_ex_ok = QueryServiceStatusEx(
            service,
            SC_STATUS_PROCESS_INFO,
            status_ex_buf.as_mut_ptr(),
            512,
            &mut status_ex_needed,
        );
        assert_ne!(status_ex_ok, 0, "QueryServiceStatusEx failed");

        let mut config_needed = 0u32;
        QueryServiceConfigW(service, ptr::null_mut(), 0, &mut config_needed);
        assert!(config_needed > 0);
        let mut config_buf = vec![0u8; config_needed as usize + 16];
        let config_ok = QueryServiceConfigW(
            service,
            config_buf.as_mut_ptr().cast(),
            config_buf.len() as u32,
            &mut config_needed,
        );
        assert_ne!(config_ok, 0, "QueryServiceConfigW failed");

        let mut config_a_needed = 0u32;
        let mut config_a_buf = vec![0u8; 4096];
        let config_a_ok = QueryServiceConfigA(
            service,
            config_a_buf.as_mut_ptr().cast(),
            4096,
            &mut config_a_needed,
        );
        assert_ne!(config_a_ok, 0, "QueryServiceConfigA failed");

        let mut config2_needed = 0u32;
        let mut config2_buf = vec![0u8; 2048];
        let config2_ok = QueryServiceConfig2W(
            service,
            SERVICE_CONFIG_DESCRIPTION,
            config2_buf.as_mut_ptr(),
            2048,
            &mut config2_needed,
        );
        eprintln!("QueryServiceConfig2W description result {config2_ok}");
        let config2_a_ok = QueryServiceConfig2A(
            service,
            SERVICE_CONFIG_DESCRIPTION,
            config2_buf.as_mut_ptr(),
            2048,
            &mut config2_needed,
        );
        eprintln!("QueryServiceConfig2A description result {config2_a_ok}");

        let mut sec_buf = vec![0u8; 2048];
        let mut sec_needed = 0u32;
        let sec_ok = QueryServiceObjectSecurity(
            service,
            4,
            sec_buf.as_mut_ptr().cast(),
            2048,
            &mut sec_needed,
        );
        eprintln!("QueryServiceObjectSecurity result {sec_ok}");

        let mut display_len = 0u32;
        GetServiceDisplayNameW(scm, eventlog.as_ptr(), ptr::null_mut(), &mut display_len);
        assert!(display_len > 0, "no display name length for EventLog");
        let mut display_buf = vec![0u16; display_len as usize + 8];
        let mut display_len2 = display_len + 8;
        let display_ok = GetServiceDisplayNameW(
            scm,
            eventlog.as_ptr(),
            display_buf.as_mut_ptr(),
            &mut display_len2,
        );
        assert_ne!(display_ok, 0, "GetServiceDisplayNameW failed");
        let display_name_len = display_buf.iter().position(|c| *c == 0).unwrap_or(0);
        let display_name = String::from_utf16_lossy(&display_buf[..display_name_len]);
        assert!(!display_name.is_empty());
        eprintln!("EventLog display name: {display_name}");

        let mut display_a_buf = vec![0u8; 256];
        let mut display_a_len = 256u32;
        let eventlog_a = nul_terminated("EventLog");
        let display_a_ok = GetServiceDisplayNameA(
            scm,
            eventlog_a.as_ptr(),
            display_a_buf.as_mut_ptr(),
            &mut display_a_len,
        );
        eprintln!("GetServiceDisplayNameA result {display_a_ok}");

        let mut key_len = 0u32;
        GetServiceKeyNameW(scm, display_buf.as_ptr(), ptr::null_mut(), &mut key_len);
        if key_len > 0 {
            let mut key_buf = vec![0u16; key_len as usize + 8];
            let mut key_len2 = key_len + 8;
            let key_ok = GetServiceKeyNameW(
                scm,
                display_buf.as_ptr(),
                key_buf.as_mut_ptr(),
                &mut key_len2,
            );
            eprintln!("GetServiceKeyNameW result {key_ok}");
        } else {
            eprintln!(
                "GetServiceKeyNameW sizing failed with {}",
                windows_sys::Win32::Foundation::GetLastError()
            );
        }
        let mut key_a_buf = vec![0u8; 256];
        let mut key_a_len = 256u32;
        let key_a_ok = GetServiceKeyNameA(
            scm,
            display_a_buf.as_ptr(),
            key_a_buf.as_mut_ptr(),
            &mut key_a_len,
        );
        eprintln!("GetServiceKeyNameA result {key_a_ok}");

        assert_ne!(CloseServiceHandle(service), 0);

        let service_a = OpenServiceA(scm, eventlog_a.as_ptr(), SERVICE_QUERY_STATUS);
        assert!(!service_a.is_null(), "OpenServiceA failed");
        assert_ne!(CloseServiceHandle(service_a), 0);

        assert_ne!(CloseServiceHandle(scm), 0);
    }
}

#[test]
fn own_service_lifecycle_and_notifications_execute() {
    unsafe {
        let scm = OpenSCManagerW(
            ptr::null(),
            ptr::null(),
            0x0001 | 0x0002 | SC_MANAGER_ENUMERATE,
        );
        if scm.is_null() {
            eprintln!(
                "OpenSCManagerW create access denied (not elevated) - exercising failure paths"
            );
            let scm_query = OpenSCManagerW(ptr::null(), ptr::null(), GENERIC_READ);
            assert!(!scm_query.is_null(), "OpenSCManagerW read access must work");
            let svc_name_fail = wide_string("kikizake-should-not-exist");
            let binpath_fail = wide_string("C:\\kikizake-nonexistent.exe");
            let created_fail = CreateServiceW(
                scm_query,
                svc_name_fail.as_ptr(),
                svc_name_fail.as_ptr(),
                SERVICE_ALL_ACCESS,
                SERVICE_WIN32_OWN_PROCESS,
                SERVICE_DISABLED,
                SERVICE_ERROR_IGNORE,
                binpath_fail.as_ptr(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
            );
            assert!(
                created_fail.is_null(),
                "CreateServiceW without create access must fail"
            );
            let err = windows_sys::Win32::Foundation::GetLastError();
            assert_eq!(err, 5, "expected access denied, got {err}");

            let svc_a = nul_terminated("kikizake-should-not-exist");
            let binpath_a2 = nul_terminated("C:\\kikizake-nonexistent.exe");
            let created_fail_a = CreateServiceA(
                scm_query,
                svc_a.as_ptr(),
                svc_a.as_ptr(),
                SERVICE_ALL_ACCESS,
                SERVICE_WIN32_OWN_PROCESS,
                SERVICE_DISABLED,
                SERVICE_ERROR_IGNORE,
                binpath_a2.as_ptr(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
            );
            assert!(
                created_fail_a.is_null(),
                "CreateServiceA without create access must fail"
            );

            let eventlog_name = wide_string("EventLog");
            let bogus = OpenServiceW(
                scm_query,
                eventlog_name.as_ptr(),
                SERVICE_QUERY_STATUS | 0x00020000,
            );
            assert!(
                !bogus.is_null(),
                "OpenServiceW query-only for failure paths failed"
            );
            let change_ok = ChangeServiceConfigW(
                bogus,
                SERVICE_NO_CHANGE,
                SERVICE_NO_CHANGE,
                SERVICE_NO_CHANGE,
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
            );
            assert_eq!(change_ok, 0);
            eprintln!(
                "ChangeServiceConfigW invalid handle error {}",
                windows_sys::Win32::Foundation::GetLastError()
            );
            let change_a_ok = ChangeServiceConfigA(
                bogus,
                SERVICE_NO_CHANGE,
                SERVICE_NO_CHANGE,
                SERVICE_NO_CHANGE,
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
            );
            assert_eq!(change_a_ok, 0);
            let description = wide_string("x");
            let mut desc_struct = SERVICE_DESCRIPTIONW {
                lpDescription: description.as_ptr().cast_mut(),
            };
            let change2_ok = ChangeServiceConfig2W(
                bogus,
                SERVICE_CONFIG_DESCRIPTION,
                (&raw mut desc_struct).cast(),
            );
            assert_eq!(change2_ok, 0);
            let description_a = nul_terminated("x");
            let mut desc_struct_a = SERVICE_DESCRIPTIONA {
                lpDescription: description_a.as_ptr().cast_mut(),
            };
            let change2_a_ok = ChangeServiceConfig2A(
                bogus,
                SERVICE_CONFIG_DESCRIPTION,
                (&raw mut desc_struct_a).cast(),
            );
            assert_eq!(change2_a_ok, 0);
            let mut dep_buf = vec![0u8; 256];
            let mut dep_needed = 0u32;
            let mut dep_returned = 0u32;
            let dep_ok = EnumDependentServicesW(
                bogus,
                SERVICE_STATE_ALL,
                dep_buf.as_mut_ptr().cast(),
                256,
                &mut dep_needed,
                &mut dep_returned,
            );
            assert_eq!(dep_ok, 0);
            let dep_a_ok = EnumDependentServicesA(
                bogus,
                SERVICE_STATE_ALL,
                dep_buf.as_mut_ptr().cast(),
                256,
                &mut dep_needed,
                &mut dep_returned,
            );
            assert_eq!(dep_a_ok, 0);
            exercise_service_handles_outside_create_access(bogus);
            let delete_fail = DeleteService(bogus);
            assert_eq!(delete_fail, 0);
            assert_ne!(CloseServiceHandle(bogus), 0);
            assert_ne!(CloseServiceHandle(scm_query), 0);
            return;
        }
        eprintln!("running elevated service lifecycle");

        let svc_name = format!("kikizake-test-svc-{}", std::process::id());
        let svc_name_w = wide_string(&svc_name);
        let binpath = wide_string("C:\\kikizake-nonexistent-svc-binary.exe");
        let created = CreateServiceW(
            scm,
            svc_name_w.as_ptr(),
            svc_name_w.as_ptr(),
            SERVICE_ALL_ACCESS,
            SERVICE_WIN32_OWN_PROCESS,
            SERVICE_DISABLED,
            SERVICE_ERROR_IGNORE,
            binpath.as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
        );
        if created.is_null() {
            eprintln!(
                "CreateServiceW failed with {} - skipping lifecycle (may need elevation)",
                windows_sys::Win32::Foundation::GetLastError()
            );
            assert_ne!(CloseServiceHandle(scm), 0);
            return;
        }
        eprintln!("created test service {svc_name}");

        let change_ok = ChangeServiceConfigW(
            created,
            SERVICE_NO_CHANGE,
            SERVICE_DEMAND_START,
            SERVICE_NO_CHANGE,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
        );
        eprintln!("ChangeServiceConfigW result {change_ok}");

        let svc_a_name = nul_terminated(&svc_name);
        let change_a_ok = ChangeServiceConfigA(
            created,
            SERVICE_NO_CHANGE,
            SERVICE_NO_CHANGE,
            SERVICE_NO_CHANGE,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
        );
        eprintln!("ChangeServiceConfigA result {change_a_ok}");

        let description = wide_string("kikizake test service");
        let mut desc_struct = SERVICE_DESCRIPTIONW {
            lpDescription: description.as_ptr().cast_mut(),
        };
        let change2_ok = ChangeServiceConfig2W(
            created,
            SERVICE_CONFIG_DESCRIPTION,
            (&raw mut desc_struct).cast(),
        );
        eprintln!("ChangeServiceConfig2W result {change2_ok}");
        let description_a = nul_terminated("kikizake test service ansi");
        let mut desc_struct_a = SERVICE_DESCRIPTIONA {
            lpDescription: description_a.as_ptr().cast_mut(),
        };
        let change2_a_ok = ChangeServiceConfig2A(
            created,
            SERVICE_CONFIG_DESCRIPTION,
            (&raw mut desc_struct_a).cast(),
        );
        eprintln!("ChangeServiceConfig2A result {change2_a_ok}");

        let mut dep_buf = vec![0u8; 4096];
        let mut dep_needed = 0u32;
        let mut dep_returned = 0u32;
        let dep_ok = EnumDependentServicesW(
            created,
            SERVICE_STATE_ALL,
            dep_buf.as_mut_ptr().cast(),
            4096,
            &mut dep_needed,
            &mut dep_returned,
        );
        eprintln!("EnumDependentServicesW result {dep_ok} returned {dep_returned}");
        let dep_a_ok = EnumDependentServicesA(
            created,
            SERVICE_STATE_ALL,
            dep_buf.as_mut_ptr().cast(),
            4096,
            &mut dep_needed,
            &mut dep_returned,
        );
        eprintln!("EnumDependentServicesA result {dep_a_ok}");

        let mut dir_buf = vec![0u16; 512];
        let mut dir_len = 512u32;
        let dir_result =
            GetServiceDirectory(ptr::null_mut(), 0, dir_buf.as_mut_ptr(), 512, &mut dir_len);
        eprintln!("GetServiceDirectory null status handle result {dir_result}");
        let mut key_handle: *mut core::ffi::c_void = ptr::null_mut();
        let key_result =
            GetServiceRegistryStateKey(ptr::null_mut(), 0, 0, (&raw mut key_handle).cast());
        eprintln!("GetServiceRegistryStateKey null status handle result {key_result}");
        let mut shared_dir_buf = vec![0u16; 512];
        let mut shared_dir_len = 512u32;
        let shared_dir_result = GetSharedServiceDirectory(
            created,
            0,
            shared_dir_buf.as_mut_ptr(),
            512,
            &mut shared_dir_len,
        );
        eprintln!("GetSharedServiceDirectory result {shared_dir_result}");
        let mut shared_key: *mut core::ffi::c_void = ptr::null_mut();
        let shared_key_result =
            GetSharedServiceRegistryStateKey(created, 0, 0, (&raw mut shared_key).cast());
        eprintln!("GetSharedServiceRegistryStateKey result {shared_key_result}");
        if !shared_key.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(shared_key.cast());
        }

        let mut notify: SERVICE_NOTIFY_2W = std::mem::zeroed();
        notify.dwVersion = 2;
        let notify_result =
            NotifyServiceStatusChangeW(created, SERVICE_NOTIFY_STATUS_CHANGE, &notify);
        eprintln!("NotifyServiceStatusChangeW result {notify_result}");
        let notify_result_a = NotifyServiceStatusChangeA(
            created,
            SERVICE_NOTIFY_STATUS_CHANGE,
            (&raw const notify).cast(),
        );
        eprintln!("NotifyServiceStatusChangeA result {notify_result_a}");

        let mut status: SERVICE_STATUS = std::mem::zeroed();
        let control_ok = ControlService(created, SERVICE_CONTROL_STOP, &mut status);
        assert_eq!(
            control_ok, 0,
            "ControlService STOP of never-started service must fail"
        );
        eprintln!(
            "ControlService stop of non-running service error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut control_ex_buf: SERVICE_STATUS = std::mem::zeroed();
        let control_ex_ok = ControlServiceExW(
            created,
            SERVICE_CONTROL_STOP,
            0,
            (&raw mut control_ex_buf).cast(),
        );
        eprintln!("ControlServiceExW result {control_ex_ok}");
        let control_ex_a_ok = ControlServiceExA(
            created,
            SERVICE_CONTROL_STOP,
            0,
            (&raw mut control_ex_buf).cast(),
        );
        eprintln!("ControlServiceExA result {control_ex_a_ok}");

        let start_ok = StartServiceW(created, 0, ptr::null());
        assert_eq!(start_ok, 0, "StartServiceW of disabled service must fail");
        let start_a_ok = StartServiceA(created, 0, ptr::null());
        assert_eq!(start_a_ok, 0, "StartServiceA of disabled service must fail");

        let set_bits_ok = SetServiceBits(ptr::null_mut(), 0, 1, 0);
        assert_eq!(set_bits_ok, 0, "SetServiceBits with null handle must fail");

        let wait_ok = WaitServiceState(created, 0, 100, ptr::null_mut());
        eprintln!("WaitServiceState result {wait_ok}");

        let mut subscription: *mut core::ffi::c_void = ptr::null_mut();
        let sub_result = SubscribeServiceChangeNotifications(
            created,
            0,
            None,
            ptr::null(),
            (&raw mut subscription).cast(),
        );
        eprintln!("SubscribeServiceChangeNotifications result {sub_result}");
        if sub_result == 0 && !subscription.is_null() {
            UnsubscribeServiceChangeNotifications(subscription as isize);
            eprintln!("UnsubscribeServiceChangeNotifications executed");
        }

        let sec_buf = vec![0u8; 4];
        let set_sec_ok = SetServiceObjectSecurity(created, 4, sec_buf.as_ptr().cast_mut().cast());
        eprintln!(
            "SetServiceObjectSecurity invalid sd result {set_sec_ok} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let svc_name_a2 = nul_terminated(&format!("{}-a", svc_name));
        let binpath_a = nul_terminated("C:\\kikizake-nonexistent.exe");
        let created_a = CreateServiceA(
            scm,
            svc_name_a2.as_ptr(),
            svc_name_a2.as_ptr(),
            SERVICE_ALL_ACCESS,
            SERVICE_WIN32_OWN_PROCESS,
            SERVICE_DISABLED,
            SERVICE_ERROR_IGNORE,
            binpath_a.as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
        );
        if !created_a.is_null() {
            assert_ne!(DeleteService(created_a), 0);
            assert_ne!(CloseServiceHandle(created_a), 0);
        } else {
            eprintln!(
                "CreateServiceA failed with {}",
                windows_sys::Win32::Foundation::GetLastError()
            );
        }

        let delete_ok = DeleteService(created);
        assert_ne!(delete_ok, 0, "DeleteService failed");
        eprintln!("deleted test service");
        assert_ne!(CloseServiceHandle(created), 0);
        assert_ne!(CloseServiceHandle(scm), 0);
    }
}

#[test]
fn service_process_apis_fail_outside_service_context_execute() {
    if std::env::var("KIKIZAKE_SVC_CHILD").is_err() {
        let exe = std::env::current_exe().expect("current exe");
        let output = std::process::Command::new(exe)
            .args([
                "--exact",
                "service_process_apis_fail_outside_service_context_execute",
                "--test-threads=1",
                "--nocapture",
            ])
            .env("KIKIZAKE_SVC_CHILD", "1")
            .output()
            .expect("spawn child");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let combined = format!("{stdout}{stderr}");
        eprintln!("child output: {combined}");
        assert!(
            combined.contains("RegisterServiceCtrlHandlerW outside service result"),
            "child did not reach ctrl handler probe"
        );
        assert!(
            combined.contains("dispatcher probed")
                || combined.contains("StartServiceCtrlDispatcherW outside service must fail"),
            "child did not probe dispatcher"
        );
        assert!(
            combined.contains("invoking QueryServiceDynamicInformation"),
            "child did not reach dynamic information probe"
        );
        return;
    }
    unsafe {
        let svc_name = wide_string("kikizake-not-a-service");

        unsafe extern "system" fn ctrl_handler(control: u32) {
            let _ = control;
        }

        let handle_w = RegisterServiceCtrlHandlerW(svc_name.as_ptr(), Some(ctrl_handler));
        eprintln!(
            "RegisterServiceCtrlHandlerW outside service result null={} error {}",
            handle_w.is_null(),
            windows_sys::Win32::Foundation::GetLastError()
        );

        let svc_name_a = nul_terminated("kikizake-not-a-service");
        let handle_a = RegisterServiceCtrlHandlerA(svc_name_a.as_ptr(), Some(ctrl_handler));
        eprintln!(
            "RegisterServiceCtrlHandlerA result null={} error {}",
            handle_a.is_null(),
            windows_sys::Win32::Foundation::GetLastError()
        );

        unsafe extern "system" fn ctrl_handler_ex(
            control: u32,
            event_type: u32,
            event_data: *mut core::ffi::c_void,
            context: *mut core::ffi::c_void,
        ) -> u32 {
            let _ = (control, event_type, event_data, context);
            0
        }

        let handle_ex_w =
            RegisterServiceCtrlHandlerExW(svc_name.as_ptr(), Some(ctrl_handler_ex), ptr::null());
        eprintln!(
            "RegisterServiceCtrlHandlerExW result null={} error {}",
            handle_ex_w.is_null(),
            windows_sys::Win32::Foundation::GetLastError()
        );
        let handle_ex_a =
            RegisterServiceCtrlHandlerExA(svc_name_a.as_ptr(), Some(ctrl_handler_ex), ptr::null());
        eprintln!(
            "RegisterServiceCtrlHandlerExA result null={} error {}",
            handle_ex_a.is_null(),
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut status: SERVICE_STATUS = std::mem::zeroed();
        status.dwCurrentState = 4;
        let set_status_ok = SetServiceStatus(ptr::null_mut(), &status);
        assert_eq!(
            set_status_ok, 0,
            "SetServiceStatus with null handle must fail"
        );

        if !handle_w.is_null() {
            let set_status_real = SetServiceStatus(handle_w, &status);
            eprintln!("SetServiceStatus with registered handle result {set_status_real}");
        }

        let mut table: [SERVICE_TABLE_ENTRYW; 2] = std::mem::zeroed();
        table[0].lpServiceName = svc_name.as_ptr().cast_mut();
        table[0].lpServiceProc = Some(service_main);
        table[1].lpServiceName = ptr::null_mut();
        table[1].lpServiceProc = None;
        let dispatcher_ok = StartServiceCtrlDispatcherW(table.as_ptr());
        assert_eq!(
            dispatcher_ok, 0,
            "StartServiceCtrlDispatcherW outside service must fail"
        );
        assert_eq!(
            windows_sys::Win32::Foundation::GetLastError(),
            1063,
            "expected ERROR_FAILED_SERVICE_CONTROLLER_CONNECT"
        );
        eprintln!("dispatcher probed");

        let svc_name_a_mut = nul_terminated("kikizake-not-a-service");
        let mut table_a: [SERVICE_TABLE_ENTRYA; 2] = std::mem::zeroed();
        table_a[0].lpServiceName = svc_name_a_mut.as_ptr().cast_mut();
        table_a[0].lpServiceProc = Some(service_main_a);
        table_a[1].lpServiceName = ptr::null_mut();
        table_a[1].lpServiceProc = None;
        let dispatcher_a_ok = StartServiceCtrlDispatcherA(table_a.as_ptr());
        eprintln!("StartServiceCtrlDispatcherA result {dispatcher_a_ok}");

        eprintln!("invoking QueryServiceDynamicInformation with null status handle");
        let mut dyn_info: *mut core::ffi::c_void = ptr::null_mut();
        let dyn_ok = QueryServiceDynamicInformation(ptr::null_mut(), 0, &mut dyn_info);
        eprintln!(
            "QueryServiceDynamicInformation null handle result {dyn_ok} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let boot_ok = NotifyBootConfigStatus(0);
        eprintln!("NotifyBootConfigStatus result {boot_ok}");
    }
}

unsafe extern "system" fn service_main(argc: u32, argv: *mut windows_sys::core::PWSTR) {
    let _ = (argc, argv);
}

unsafe extern "system" fn service_main_a(argc: u32, argv: *mut windows_sys::core::PSTR) {
    let _ = (argc, argv);
}

fn exercise_service_handles_outside_create_access(bogus: *mut core::ffi::c_void) {
    unsafe {
        let mut dir_buf = vec![0u16; 512];
        let mut dir_len = 512u32;
        let dir_result =
            GetServiceDirectory(ptr::null_mut(), 0, dir_buf.as_mut_ptr(), 512, &mut dir_len);
        eprintln!("GetServiceDirectory null status handle result {dir_result}");
        let mut key_handle: *mut core::ffi::c_void = ptr::null_mut();
        let key_result =
            GetServiceRegistryStateKey(ptr::null_mut(), 0, 0, (&raw mut key_handle).cast());
        eprintln!("GetServiceRegistryStateKey null status handle result {key_result}");
        let mut shared_dir_buf = vec![0u16; 512];
        let mut shared_dir_len = 512u32;
        let shared_dir_result = GetSharedServiceDirectory(
            bogus,
            0,
            shared_dir_buf.as_mut_ptr(),
            512,
            &mut shared_dir_len,
        );
        eprintln!("GetSharedServiceDirectory result {shared_dir_result}");
        let mut shared_key: *mut core::ffi::c_void = ptr::null_mut();
        let shared_key_result =
            GetSharedServiceRegistryStateKey(bogus, 0, 0, (&raw mut shared_key).cast());
        eprintln!("GetSharedServiceRegistryStateKey result {shared_key_result}");
        if !shared_key.is_null() {
            windows_sys::Win32::System::Registry::RegCloseKey(shared_key.cast());
        }

        let mut notify: SERVICE_NOTIFY_2W = std::mem::zeroed();
        notify.dwVersion = 2;
        let notify_result =
            NotifyServiceStatusChangeW(bogus, SERVICE_NOTIFY_STATUS_CHANGE, &notify);
        eprintln!("NotifyServiceStatusChangeW result {notify_result}");
        let notify_result_a = NotifyServiceStatusChangeA(
            bogus,
            SERVICE_NOTIFY_STATUS_CHANGE,
            (&raw const notify).cast(),
        );
        eprintln!("NotifyServiceStatusChangeA result {notify_result_a}");

        let mut status: SERVICE_STATUS = std::mem::zeroed();
        let control_ok = ControlService(bogus, SERVICE_CONTROL_STOP, &mut status);
        assert_eq!(control_ok, 0);
        let mut control_ex_buf: SERVICE_STATUS = std::mem::zeroed();
        let control_ex_ok = ControlServiceExW(
            bogus,
            SERVICE_CONTROL_STOP,
            0,
            (&raw mut control_ex_buf).cast(),
        );
        eprintln!("ControlServiceExW result {control_ex_ok}");
        let control_ex_a_ok = ControlServiceExA(
            bogus,
            SERVICE_CONTROL_STOP,
            0,
            (&raw mut control_ex_buf).cast(),
        );
        eprintln!("ControlServiceExA result {control_ex_a_ok}");
        let start_ok = StartServiceW(bogus, 0, ptr::null());
        assert_eq!(start_ok, 0);
        let start_a_ok = StartServiceA(bogus, 0, ptr::null());
        assert_eq!(start_a_ok, 0);
        let set_bits_ok = SetServiceBits(ptr::null_mut(), 0, 1, 0);
        assert_eq!(set_bits_ok, 0);
        let wait_result = WaitServiceState(bogus, 0, 100, ptr::null_mut());
        eprintln!("WaitServiceState result {wait_result}");
        let mut subscription: *mut core::ffi::c_void = ptr::null_mut();
        let sub_result = SubscribeServiceChangeNotifications(
            bogus,
            0,
            None,
            ptr::null(),
            (&raw mut subscription).cast(),
        );
        eprintln!("SubscribeServiceChangeNotifications result {sub_result}");
        if sub_result == 0 && !subscription.is_null() {
            UnsubscribeServiceChangeNotifications(subscription as isize);
            eprintln!("UnsubscribeServiceChangeNotifications executed");
        }
        let mut sec_query_buf = vec![0u8; 2048];
        let mut sec_query_needed = 0u32;
        let sec_query_ok = QueryServiceObjectSecurity(
            bogus,
            4,
            sec_query_buf.as_mut_ptr().cast(),
            2048,
            &mut sec_query_needed,
        );
        if sec_query_ok != 0 {
            let set_sec_ok = SetServiceObjectSecurity(bogus, 4, sec_query_buf.as_mut_ptr().cast());
            eprintln!(
                "SetServiceObjectSecurity same-sd result {set_sec_ok} error {}",
                windows_sys::Win32::Foundation::GetLastError()
            );
        } else {
            eprintln!(
                "QueryServiceObjectSecurity failed {} - skipping SetServiceObjectSecurity",
                windows_sys::Win32::Foundation::GetLastError()
            );
        }
    }
}
