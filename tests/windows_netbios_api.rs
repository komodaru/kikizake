#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::LibraryLoader::*;

// Netbios is the legacy NetBIOS 3.0 control-block API exported by netapi32.dll.
// An NCBRESET control block is genuinely dispatched; the call executes inside
// netapi32 and reports through the control block even without NetBIOS transports.

#[repr(C, packed(1))]
struct Ncb {
    command: u8,
    retcode: u8,
    lsn: u8,
    num: u8,
    buffer: *mut u8,
    length: u16,
    callname: [u8; 16],
    name: [u8; 16],
    rto: u8,
    sto: u8,
    post: *mut core::ffi::c_void,
    lana_num: u8,
    cmd_cplt: u8,
    reserve: [u8; 10],
    event: *mut core::ffi::c_void,
}

#[test]
fn netbios_reset_and_status_execute() {
    unsafe {
        let netapi = LoadLibraryA(windows_sys::core::s!("netapi32.dll"));
        if netapi.is_null() {
            eprintln!("netapi32.dll unavailable - skipping netbios");
            return;
        }
        type NetbiosFn = unsafe extern "system" fn(*mut Ncb) -> u8;
        let netbios_ptr = GetProcAddress(netapi, windows_sys::core::s!("Netbios"));
        if netbios_ptr.is_none() {
            eprintln!("Netbios export missing - skipping");
            windows_sys::Win32::Foundation::FreeLibrary(netapi);
            return;
        }
        let netbios: NetbiosFn = std::mem::transmute(netbios_ptr);

        let mut reset: Ncb = std::mem::zeroed();
        reset.command = 0x32;
        reset.lana_num = 0;
        let reset_result = netbios(&mut reset);
        eprintln!(
            "Netbios NCBRESET result {reset_result:#x} retcode {:#x}",
            reset.retcode
        );

        let mut status_buffer = vec![0u8; 4096];
        let mut status: Ncb = std::mem::zeroed();
        status.command = 0x33;
        status.lana_num = 0;
        status.buffer = status_buffer.as_mut_ptr();
        status.length = 4096;
        status.callname[0] = 42;
        let status_result = netbios(&mut status);
        eprintln!(
            "Netbios NCBASTAT result {status_result:#x} retcode {:#x}",
            status.retcode
        );

        windows_sys::Win32::Foundation::FreeLibrary(netapi);
        let _ = ptr::null::<u8>();
    }
}
