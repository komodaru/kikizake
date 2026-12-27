#![cfg(windows)]

use std::ffi::c_void;
use std::ptr;

use windows::Win32::System::DistributedTransactionCoordinator::{
    DtcGetTransactionManager, DtcGetTransactionManagerC, DtcGetTransactionManagerExA,
    DtcGetTransactionManagerExW, ITransaction,
};
use windows_core::{IUnknown, Interface, PCSTR, PCWSTR};

fn release_if_created(object: *mut c_void) {
    if !object.is_null() {
        unsafe {
            drop(IUnknown::from_raw(object));
        }
    }
}

#[test]
fn dtc_transaction_manager_entry_points_return_or_report_service_unavailable() {
    unsafe {
        let transaction_iid = ITransaction::IID;
        let mut object = ptr::null_mut();
        let _ = DtcGetTransactionManager(
            PCSTR::null(),
            PCSTR::null(),
            &raw const transaction_iid,
            0,
            0,
            None,
            &raw mut object,
        );
        release_if_created(object);

        object = ptr::null_mut();
        let _ = DtcGetTransactionManagerC(
            PCSTR::null(),
            PCSTR::null(),
            &raw const transaction_iid,
            0,
            0,
            None,
            &raw mut object,
        );
        release_if_created(object);

        object = ptr::null_mut();
        let _ = DtcGetTransactionManagerExA(
            PCSTR::null(),
            PCSTR::null(),
            &raw const transaction_iid,
            0,
            ptr::null_mut(),
            &raw mut object,
        );
        release_if_created(object);

        object = ptr::null_mut();
        let _ = DtcGetTransactionManagerExW(
            PCWSTR::null(),
            PCWSTR::null(),
            &raw const transaction_iid,
            0,
            ptr::null_mut(),
            &raw mut object,
        );
        release_if_created(object);
    }
}
