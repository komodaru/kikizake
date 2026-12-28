#![cfg(windows)]

mod native {
    pub mod dynamic;
}

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr;

use native::dynamic::Module;
use windows_sys::core::PCWSTR;

type CreateSecurityInfoObjectFn = unsafe extern "system" fn(
    PCWSTR,
    PCWSTR,
    u32,
    *mut *mut c_void,
    *const c_void,
    *const c_void,
    isize,
) -> i32;
type CreateSecurityInfoObjectExFn = unsafe extern "system" fn(
    PCWSTR,
    PCWSTR,
    PCWSTR,
    PCWSTR,
    PCWSTR,
    u32,
    *mut *mut c_void,
    *const c_void,
    *const c_void,
    isize,
) -> i32;
type CreateSecurityPageFn = CreateSecurityInfoObjectFn;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

unsafe fn release_unknown(object: *mut c_void) {
    unsafe {
        let vtable = *(object as *const *const *const c_void);
        let release: unsafe extern "system" fn(*mut c_void) -> u32 = transmute(*vtable.add(2));
        release(object);
    }
}

#[test]
fn directory_services_security_object_and_page_error_paths_execute() {
    let Some(module) = Module::load(b"dssec.dll\0") else {
        eprintln!("skip: dssec.dll is unavailable");
        return;
    };
    macro_rules! proc {
        ($name:literal, $ty:ty) => {
            match module.proc(concat!($name, "\0").as_bytes()) {
                Some(proc) => unsafe { transmute::<*mut c_void, $ty>(proc) },
                None => {
                    eprintln!(concat!("skip: ", $name, " is unavailable"));
                    return;
                }
            }
        };
    }
    let create_object: CreateSecurityInfoObjectFn =
        proc!("DSCreateISecurityInfoObject", CreateSecurityInfoObjectFn);
    let create_object_ex: CreateSecurityInfoObjectExFn = proc!(
        "DSCreateISecurityInfoObjectEx",
        CreateSecurityInfoObjectExFn
    );
    let create_page: CreateSecurityPageFn = proc!("DSCreateSecurityPage", CreateSecurityPageFn);

    // The security editor can open a UI for a valid object. Verify only that
    // the export is available rather than risking a dialog in automated tests.
    assert!(module.proc(b"DSEditSecurity\0").is_some());

    let empty = wide("");
    unsafe {
        let mut security_info = ptr::null_mut();
        let object_result = create_object(
            empty.as_ptr(),
            empty.as_ptr(),
            0,
            &raw mut security_info,
            ptr::null(),
            ptr::null(),
            0,
        );
        if object_result == 0 {
            assert!(!security_info.is_null());
            release_unknown(security_info);
        }

        let mut security_info_ex = ptr::null_mut();
        let object_ex_result = create_object_ex(
            empty.as_ptr(),
            empty.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            0,
            &raw mut security_info_ex,
            ptr::null(),
            ptr::null(),
            0,
        );
        if object_ex_result == 0 {
            assert!(!security_info_ex.is_null());
            release_unknown(security_info_ex);
        }

        let mut page = ptr::null_mut();
        let page_result = create_page(
            empty.as_ptr(),
            empty.as_ptr(),
            0,
            &raw mut page,
            ptr::null(),
            ptr::null(),
            0,
        );
        if page_result == 0 {
            assert!(!page.is_null());
            if let Some(comctl32) = Module::load(b"comctl32.dll\0") {
                if let Some(destroy) = comctl32.proc(b"DestroyPropertySheetPage\0") {
                    let destroy: unsafe extern "system" fn(*mut c_void) -> i32 = transmute(destroy);
                    destroy(page);
                }
            }
        }
    }
}
