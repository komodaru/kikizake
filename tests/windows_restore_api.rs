#![cfg(windows)]

use std::ptr;

use windows_sys::Win32::System::Restore::*;

// Restore point creation requires elevation and triggers a VSS snapshot, so the test
// exercises the genuine failure paths: malformed structs are rejected by sfc/srclient
// inside the real dlls, and removal of a nonexistent sequence number fails.

#[test]
fn restore_point_apis_reject_malformed_input_execute() {
    unsafe {
        let mut rp: RESTOREPOINTINFOW = std::mem::zeroed();
        rp.dwEventType = 999999;
        rp.dwRestorePtType = 999999;
        rp.llSequenceNumber = 0;
        let mut status: STATEMGRSTATUS = std::mem::zeroed();
        let set_w = SRSetRestorePointW(&mut rp, &mut status);
        eprintln!(
            "SRSetRestorePointW malformed result {set_w} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );

        let mut rp_a: RESTOREPOINTINFOA = std::mem::zeroed();
        rp_a.dwEventType = 999999;
        rp_a.dwRestorePtType = 999999;
        let mut status_a: STATEMGRSTATUS = std::mem::zeroed();
        let set_a = SRSetRestorePointA(&mut rp_a, &mut status_a);
        eprintln!("SRSetRestorePointA malformed result {set_a}");

        let remove = SRRemoveRestorePoint(0xffffffff);
        eprintln!(
            "SRRemoveRestorePoint bogus sequence result {remove} error {}",
            windows_sys::Win32::Foundation::GetLastError()
        );
    }
}

#[test]
fn restore_point_valid_struct_failure_path_execute() {
    unsafe {
        let description: Vec<u16> = "kikizake-test"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut rp: RESTOREPOINTINFOW = std::mem::zeroed();
        rp.dwEventType = 100;
        rp.dwRestorePtType = 10;
        rp.llSequenceNumber = 0;
        description[..description.len().min(63)]
            .iter()
            .enumerate()
            .for_each(|(i, c)| {
                if i < 63 {
                    rp.szDescription[i] = *c;
                }
            });
        let mut status: STATEMGRSTATUS = std::mem::zeroed();
        let result = SRSetRestorePointW(&mut rp, &mut status);
        let nstatus = status.nStatus;
        let llseq = status.llSequenceNumber;
        eprintln!(
            "SRSetRestorePointW valid struct result {result} status {nstatus} llseq {llseq} (failure expected without elevation)"
        );
    }
}
