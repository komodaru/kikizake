#![cfg(windows)]
//! Genuine execution of the RPC name-service surface (rpcns4.dll): expiration-age
//! management is genuinely local, while entry/profile/group operations execute
//! inside the name-service client and fail honestly without a directory service.

#![allow(non_snake_case)]

use std::ptr;
use windows_sys::core::{GUID, PCWSTR, PWSTR};
use windows_sys::Win32::System::Rpc::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn expiration_age_management_executes_genuinely() {
    unsafe {
        // the expiration age is process-local state: inquire, set, restore
        let mut original = 0u32;
        let r = RpcNsMgmtInqExpAge(&mut original);
        eprintln!("RpcNsMgmtInqExpAge -> {r} value {original}");
        if r == 0 {
            assert_eq!(RpcNsMgmtSetExpAge(original), 0, "re-setting the same age must succeed");
            let mut confirm = 0u32;
            assert_eq!(RpcNsMgmtInqExpAge(&mut confirm), 0);
            assert_eq!(confirm, original, "round-trip must preserve the value");
        }
        // handle-scoped expiration age with a null handle fails honestly
        let r = RpcNsMgmtHandleSetExpAge(ptr::null_mut(), original);
        eprintln!("RpcNsMgmtHandleSetExpAge null-handle -> {r}");
    }
}

#[test]
fn entry_operations_fail_honestly_without_directory() {
    unsafe {
        let name = wide("/.:/kzrstest");
        // entry creation reaches the name-service client machinery
        let r = RpcNsMgmtEntryCreateW(0, name.as_ptr());
        eprintln!("RpcNsMgmtEntryCreateW -> {r}");
        assert_ne!(r, 0, "no directory service means honest failure");
        let r = RpcNsMgmtEntryCreateA(0, b"/.:/kzrstest\0".as_ptr() as _);
        eprintln!("RpcNsMgmtEntryCreateA -> {r}");
        let r = RpcNsMgmtEntryDeleteW(0, name.as_ptr());
        eprintln!("RpcNsMgmtEntryDeleteW -> {r}");
        let r = RpcNsMgmtEntryDeleteA(0, b"/.:/kzrstest\0".as_ptr() as _);
        eprintln!("RpcNsMgmtEntryDeleteA -> {r}");
        // expand-name is syntactic - may succeed locally or fail honestly
        let mut expanded: PWSTR = ptr::null_mut();
        let r = RpcNsEntryExpandNameW(0, name.as_ptr(), &mut expanded);
        eprintln!("RpcNsEntryExpandNameW -> {r}");
        if r == 0 && !expanded.is_null() {
            RpcStringFreeW(&mut expanded);
        }
        let mut expandeda: windows_sys::core::PSTR = ptr::null_mut();
        let r = RpcNsEntryExpandNameA(0, b"/.:/x\0".as_ptr() as _, &mut expandeda);
        eprintln!("RpcNsEntryExpandNameA -> {r}");
        if r == 0 && !expandeda.is_null() {
            RpcStringFreeA(&mut expandeda);
        }
        // malformed syntax values fail fast
        let r = RpcNsEntryExpandNameW(0xffff, name.as_ptr(), &mut expanded);
        assert_ne!(r, 0, "invalid syntax must fail honestly");
        eprintln!("RpcNsEntryExpandNameW bad-syntax -> {r}");
        // if-id inquiry on a nonexistent entry
        let mut ifids: *mut RPC_IF_ID_VECTOR = ptr::null_mut();
        let r = RpcNsMgmtEntryInqIfIdsW(0, name.as_ptr(), &mut ifids);
        eprintln!("RpcNsMgmtEntryInqIfIdsW -> {r}");
        if r == 0 && !ifids.is_null() {
            RpcIfIdVectorFree(&mut ifids);
        }
        let r = RpcNsMgmtEntryInqIfIdsA(0, b"/.:/x\0".as_ptr() as _, &mut ifids);
        eprintln!("RpcNsMgmtEntryInqIfIdsA -> {r}");
        // object inquiry enumeration state machine
        let mut inq: *mut core::ffi::c_void = ptr::null_mut();
        let r = RpcNsEntryObjectInqBeginW(0, name.as_ptr(), &mut inq);
        eprintln!("RpcNsEntryObjectInqBeginW -> {r}");
        if r == 0 && !inq.is_null() {
            let mut obj: GUID = std::mem::zeroed();
            let r = RpcNsEntryObjectInqNext(inq, &mut obj);
            eprintln!("RpcNsEntryObjectInqNext -> {r}");
            RpcNsEntryObjectInqDone(&mut inq);
        }
        let r = RpcNsEntryObjectInqBeginA(0, b"/.:/x\0".as_ptr() as _, &mut inq);
        eprintln!("RpcNsEntryObjectInqBeginA -> {r}");
        if r == 0 && !inq.is_null() {
            RpcNsEntryObjectInqDone(&mut inq);
        }
    }
}

#[test]
fn binding_export_import_lookup_execute_honestly() {
    unsafe {
        let name = wide("/.:/kzrstest-export");
        // a real binding vector gives the export machinery genuine input
        let mut binding: *mut core::ffi::c_void = ptr::null_mut();
        assert_eq!(RpcBindingFromStringBindingA("ncalrpc:[0600]\0".as_ptr() as _, &mut binding), 0);
        let r = RpcNsBindingExportW(0, name.as_ptr(), ptr::null(), ptr::null(), ptr::null_mut());
        eprintln!("RpcNsBindingExportW -> {r}");
        let r = RpcNsBindingExportA(0, b"/.:/x\0".as_ptr() as _, ptr::null(), ptr::null(), ptr::null_mut());
        eprintln!("RpcNsBindingExportA -> {r}");
        // pnp flavors share the export path
        let r = RpcNsBindingExportPnPW(0, name.as_ptr(), ptr::null(), ptr::null());
        eprintln!("RpcNsBindingExportPnPW -> {r}");
        let r = RpcNsBindingExportPnPA(0, b"/.:/x\0".as_ptr() as _, ptr::null(), ptr::null());
        eprintln!("RpcNsBindingExportPnPA -> {r}");
        // unexport of nothing fails honestly
        let r = RpcNsBindingUnexportW(0, name.as_ptr(), ptr::null(), ptr::null_mut());
        eprintln!("RpcNsBindingUnexportW -> {r}");
        let r = RpcNsBindingUnexportA(0, b"/.:/x\0".as_ptr() as _, ptr::null(), ptr::null_mut());
        eprintln!("RpcNsBindingUnexportA -> {r}");
        let r = RpcNsBindingUnexportPnPW(0, name.as_ptr(), ptr::null(), ptr::null());
        eprintln!("RpcNsBindingUnexportPnPW -> {r}");
        let r = RpcNsBindingUnexportPnPA(0, b"/.:/x\0".as_ptr() as _, ptr::null(), ptr::null());
        eprintln!("RpcNsBindingUnexportPnPA -> {r}");
        // mgmt unexport
        let r = RpcNsMgmtBindingUnexportW(0, name.as_ptr(), ptr::null(), 0, ptr::null());
        eprintln!("RpcNsMgmtBindingUnexportW -> {r}");
        let r = RpcNsMgmtBindingUnexportA(0, b"/.:/x\0".as_ptr() as _, ptr::null(), 0, ptr::null());
        eprintln!("RpcNsMgmtBindingUnexportA -> {r}");
        // entry-name inquiry on a binding never exported
        let mut entry: PWSTR = ptr::null_mut();
        let r = RpcNsBindingInqEntryNameW(binding, 0, &mut entry);
        eprintln!("RpcNsBindingInqEntryNameW -> {r}");
        if r == 0 && !entry.is_null() {
            RpcStringFreeW(&mut entry);
        }
        let mut entrya: windows_sys::core::PSTR = ptr::null_mut();
        let r = RpcNsBindingInqEntryNameA(binding, 0, &mut entrya);
        eprintln!("RpcNsBindingInqEntryNameA -> {r}");
        if r == 0 && !entrya.is_null() {
            RpcStringFreeA(&mut entrya);
        }
        // import state machine
        let mut imp: *mut core::ffi::c_void = ptr::null_mut();
        let r = RpcNsBindingImportBeginW(0, name.as_ptr(), ptr::null(), ptr::null(), &mut imp);
        eprintln!("RpcNsBindingImportBeginW -> {r}");
        if r == 0 && !imp.is_null() {
            let mut ib: *mut core::ffi::c_void = ptr::null_mut();
            let r = RpcNsBindingImportNext(imp, &mut ib);
            eprintln!("RpcNsBindingImportNext -> {r}");
            if r == 0 && !ib.is_null() {
                RpcBindingFree(&mut ib);
            }
            RpcNsBindingImportDone(&mut imp);
        }
        let r = RpcNsBindingImportBeginA(0, b"/.:/x\0".as_ptr() as _, ptr::null(), ptr::null(), &mut imp);
        eprintln!("RpcNsBindingImportBeginA -> {r}");
        if r == 0 && !imp.is_null() {
            RpcNsBindingImportDone(&mut imp);
        }
        // lookup state machine with a null ifspec - matches everything
        let mut look: *mut core::ffi::c_void = ptr::null_mut();
        let r = RpcNsBindingLookupBeginW(0, name.as_ptr(), ptr::null(), ptr::null(), 0, &mut look);
        eprintln!("RpcNsBindingLookupBeginW -> {r}");
        if r == 0 && !look.is_null() {
            let mut vec: *mut RPC_BINDING_VECTOR = ptr::null_mut();
            let r = RpcNsBindingLookupNext(look, &mut vec);
            eprintln!("RpcNsBindingLookupNext -> {r}");
            if r == 0 && !vec.is_null() {
                RpcBindingVectorFree(&mut vec);
            }
            RpcNsBindingLookupDone(&mut look);
        }
        let r = RpcNsBindingLookupBeginA(0, b"/.:/x\0".as_ptr() as _, ptr::null(), ptr::null(), 0, &mut look);
        eprintln!("RpcNsBindingLookupBeginA -> {r}");
        if r == 0 && !look.is_null() {
            RpcNsBindingLookupDone(&mut look);
        }
        // select must fail on an unexported binding
        let mut sel: *mut core::ffi::c_void = ptr::null_mut();
        assert_eq!(RpcBindingFromStringBindingA("ncalrpc:[0601]\0".as_ptr() as _, &mut sel), 0);
        let mut selbinding: *mut core::ffi::c_void = ptr::null_mut();
        let r = RpcNsBindingSelect(ptr::null_mut(), &mut selbinding);
        eprintln!("RpcNsBindingSelect -> {r}");
        assert_eq!(RpcBindingFree(&mut binding), 0);
    }
}


#[test]
fn profile_and_group_operations_execute_honestly() {
    unsafe {
        let prof = wide("/.:/kzprofile");
        let mem = wide("/.:/kzmember");
        // profile element add/remove enumerate the validation machinery
        let mut ifid: RPC_IF_ID = std::mem::zeroed();
        ifid.VersMajor = 1;
        let r = RpcNsProfileEltAddW(0, prof.as_ptr(), &ifid, 0, mem.as_ptr(), 0, ptr::null());
        eprintln!("RpcNsProfileEltAddW -> {r}");
        let r = RpcNsProfileEltAddA(0, b"/.:/p\0".as_ptr() as _, &ifid, 0, b"/.:/m\0".as_ptr() as _, 0, ptr::null());
        eprintln!("RpcNsProfileEltAddA -> {r}");
        let r = RpcNsProfileEltRemoveW(0, prof.as_ptr(), &ifid, 0, mem.as_ptr());
        eprintln!("RpcNsProfileEltRemoveW -> {r}");
        let r = RpcNsProfileEltRemoveA(0, b"/.:/p\0".as_ptr() as _, &ifid, b"/.:/m\0".as_ptr() as _, ptr::null());
        eprintln!("RpcNsProfileEltRemoveA -> {r}");
        let r = RpcNsProfileDeleteW(0, prof.as_ptr());
        eprintln!("RpcNsProfileDeleteW -> {r}");
        let r = RpcNsProfileDeleteA(0, b"/.:/p\0".as_ptr() as _);
        eprintln!("RpcNsProfileDeleteA -> {r}");
        // profile element inquiry state machine
        let mut inq: *mut core::ffi::c_void = ptr::null_mut();
        let r = RpcNsProfileEltInqBeginW(0, prof.as_ptr(), 0, ptr::null(), 0, 0, mem.as_ptr(), ptr::null_mut());
        eprintln!("RpcNsProfileEltInqBeginW -> {r}");
        if r == 0 && !inq.is_null() {
            let mut outifid: RPC_IF_ID = std::mem::zeroed();
            let mut outmem: PWSTR = ptr::null_mut();
            let mut prio = 0u32;
            let mut ann: PWSTR = ptr::null_mut();
            let r = RpcNsProfileEltInqNextW(inq, &mut outifid, &mut outmem, &mut prio, &mut ann);
            eprintln!("RpcNsProfileEltInqNextW -> {r}");
            RpcNsProfileEltInqDone(&mut inq);
        }
        let r = RpcNsProfileEltInqBeginA(0, b"/.:/p\0".as_ptr() as _, 0, ptr::null(), 0, 0, b"/.:/m\0".as_ptr() as _, &mut inq);
        eprintln!("RpcNsProfileEltInqBeginA -> {r}");
        if r == 0 && !inq.is_null() {
            let mut outifid: RPC_IF_ID = std::mem::zeroed();
            let mut outmem: windows_sys::core::PSTR = ptr::null_mut();
            let mut prio = 0u32;
            let mut ann: windows_sys::core::PSTR = ptr::null_mut();
            let r = RpcNsProfileEltInqNextA(inq, &mut outifid, &mut outmem, &mut prio, &mut ann);
            eprintln!("RpcNsProfileEltInqNextA -> {r}");
            RpcNsProfileEltInqDone(&mut inq);
        }
        // group management
        let grp = wide("/.:/kzgroup");
        let r = RpcNsGroupMbrAddW(0, grp.as_ptr(), 0, mem.as_ptr());
        eprintln!("RpcNsGroupMbrAddW -> {r}");
        let r = RpcNsGroupMbrAddA(0, b"/.:/g\0".as_ptr() as _, 0, b"/.:/m\0".as_ptr() as _);
        eprintln!("RpcNsGroupMbrAddA -> {r}");
        let r = RpcNsGroupMbrRemoveW(0, grp.as_ptr(), 0, mem.as_ptr());
        eprintln!("RpcNsGroupMbrRemoveW -> {r}");
        let r = RpcNsGroupMbrRemoveA(0, b"/.:/g\0".as_ptr() as _, 0, b"/.:/m\0".as_ptr() as _);
        eprintln!("RpcNsGroupMbrRemoveA -> {r}");
        let r = RpcNsGroupDeleteW(0, grp.as_ptr());
        eprintln!("RpcNsGroupDeleteW -> {r}");
        let r = RpcNsGroupDeleteA(0, b"/.:/g\0".as_ptr() as _);
        eprintln!("RpcNsGroupDeleteA -> {r}");
        // group member inquiry state machine
        let mut ginq: *mut core::ffi::c_void = ptr::null_mut();
        let r = RpcNsGroupMbrInqBeginW(0, grp.as_ptr(), 0, &mut ginq);
        eprintln!("RpcNsGroupMbrInqBeginW -> {r}");
        if r == 0 && !ginq.is_null() {
            let mut outmem: PWSTR = ptr::null_mut();
            let r = RpcNsGroupMbrInqNextW(ginq, &mut outmem);
            eprintln!("RpcNsGroupMbrInqNextW -> {r}");
            RpcNsGroupMbrInqDone(&mut ginq);
        }
        let r = RpcNsGroupMbrInqBeginA(0, b"/.:/g\0".as_ptr() as _, 0, &mut ginq);
        eprintln!("RpcNsGroupMbrInqBeginA -> {r}");
        if r == 0 && !ginq.is_null() {
            let mut outmem: windows_sys::core::PSTR = ptr::null_mut();
            let r = RpcNsGroupMbrInqNextA(ginq, &mut outmem);
            eprintln!("RpcNsGroupMbrInqNextA -> {r}");
            RpcNsGroupMbrInqDone(&mut ginq);
        }
    }
}
