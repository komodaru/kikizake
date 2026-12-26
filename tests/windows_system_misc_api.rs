#![cfg(windows)]

use std::mem::{size_of, transmute};
use std::ptr;

use windows_sys::Win32::Foundation::FreeLibrary;
use windows_sys::Win32::NetworkManagement::NetBios::{Netbios, LANA_ENUM, NCB, NCBENUM};
use windows_sys::Win32::System::ApplicationVerifier::{
    AvrfResourceHeapAllocation, VerifierEnumerateResource,
    AVRF_ENUM_RESOURCES_FLAGS_DONT_RESOLVE_TRACES,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Mapi::MAPIFreeBuffer;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

type RtlGetImageFileMachinesFn =
    unsafe extern "system" fn(windows_sys::core::PCWSTR, *mut u32) -> u32;

unsafe extern "system" fn count_heap_resource(
    _resource: *mut core::ffi::c_void,
    context: *mut core::ffi::c_void,
    _enumeration_level: *mut u32,
) -> u32 {
    unsafe {
        *(context as *mut usize) += 1;
    }
    0
}

#[test]
fn netbios_lana_enumeration_executes() {
    unsafe {
        let mut adapters = LANA_ENUM::default();
        let mut control = NCB::default();
        control.ncb_command = NCBENUM as u8;
        control.ncb_buffer = &raw mut adapters as *mut u8;
        control.ncb_length = size_of::<LANA_ENUM>() as u16;
        assert_eq!(Netbios(&raw mut control), 0);
        assert_eq!(control.ncb_retcode, 0);
        if adapters.length > 0 {
            assert!(adapters.lana[..adapters.length as usize]
                .iter()
                .any(|lana| *lana != 0xff));
        }
    }
}

#[test]
fn application_verifier_heap_enumeration_visits_current_process() {
    unsafe {
        let mut count = 0usize;
        assert_eq!(
            VerifierEnumerateResource(
                GetCurrentProcess(),
                AVRF_ENUM_RESOURCES_FLAGS_DONT_RESOLVE_TRACES,
                AvrfResourceHeapAllocation as u32,
                Some(count_heap_resource),
                &raw mut count as *mut core::ffi::c_void,
            ),
            0
        );
        assert!(count > 0);
    }
}

#[test]
fn mapi_free_buffer_accepts_null() {
    unsafe {
        assert_eq!(MAPIFreeBuffer(ptr::null_mut()), 0);
    }
}

#[test]
fn rtl_image_file_machines_identifies_the_current_executable() {
    unsafe {
        let ntdll_name = wide("ntdll.dll");
        let ntdll = LoadLibraryW(ntdll_name.as_ptr());
        assert!(!ntdll.is_null());
        let symbol = b"RtlGetImageFileMachines\0";
        let Some(address) = GetProcAddress(ntdll, symbol.as_ptr()) else {
            assert_ne!(FreeLibrary(ntdll), 0);
            eprintln!("skip: RtlGetImageFileMachines unavailable");
            return;
        };
        let query_machines: RtlGetImageFileMachinesFn = transmute(address);

        let mut image = [0u16; 1024];
        let image_len = GetModuleFileNameW(ptr::null_mut(), image.as_mut_ptr(), image.len() as u32);
        assert!(image_len > 0);
        assert!((image_len as usize) < image.len());
        let mut machines = 0u32;
        assert_eq!(query_machines(image.as_ptr(), &raw mut machines), 0);
        assert_ne!(machines, 0);
        #[cfg(target_arch = "x86")]
        assert_ne!(machines & 0x1, 0);
        #[cfg(target_arch = "x86_64")]
        assert_ne!(machines & 0x2, 0);
        assert_ne!(FreeLibrary(ntdll), 0);
    }
}
