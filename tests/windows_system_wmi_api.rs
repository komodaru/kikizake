#![cfg(windows)]

use std::mem::transmute;

use windows::Win32::System::Wmi::{MI_Application, MI_Application_InitializeV1, MI_Result};

type MiApplicationClose = unsafe extern "system" fn(*mut MI_Application) -> MI_Result;

#[test]
fn mi_application_initialize_v1_opens_and_closes() {
    unsafe {
        let mut application = MI_Application::default();
        let result = MI_Application_InitializeV1(0, None, None, &raw mut application);
        if result.0 != 0 {
            assert!(application.ft.is_null());
            return;
        }
        assert!(!application.ft.is_null());
        let close = (*application.ft).Close;
        assert_ne!(close, 0);
        let close: MiApplicationClose = transmute(close);
        assert_eq!(close(&raw mut application).0, 0);
    }
}
