#![cfg(windows)]

//! Genuine execution of the ESENT (Jet) native API surface. esent.dll is an os
//! component - every test creates real instances, databases, tables and rows in
//! per-test temporary directories and tears them down again.

#![allow(non_snake_case)]
#![allow(clippy::missing_safety_doc)]

use std::ptr;
use windows_sys::Win32::Storage::Jet::*;
use windows_sys::Win32::Storage::StructuredStorage::JET_TABLEID;

include!("shared/jet_common.rs");

#[test]
fn instance_lifecycle_and_parameters_execute() {
    unsafe {
        let env = new_instance("lc");
        let mut version = 0u32;
        let err = JetGetVersion(env.sesid, &mut version);
        assert_eq!(err, 0, "JetGetVersion err {err}");
        assert!(version >= 0x500, "esent version must be windows-era, got {version:x}");
        eprintln!("JetGetVersion -> {version:#x}");
        let mut outbuf = [0u16; 260];
        let err = JetGetSystemParameterW(env.instance, 0, JET_paramLogFilePath, ptr::null_mut(), outbuf.as_mut_ptr(), 260);
        assert_eq!(err, 0, "JetGetSystemParameterW err {err}");
        let got = String::from_utf16_lossy(&outbuf[..outbuf.iter().position(|&c| c == 0).unwrap_or(260)]);
        assert!(got.to_lowercase().contains("logs"), "log path must round-trip, got {got}");
        eprintln!("log path round-trip: {got}");
        let mut lparam: usize = 0;
        let err = JetGetSystemParameterW(env.instance, 0, JET_paramMaxSessions, &mut lparam as *mut usize as *mut _, ptr::null_mut(), 0);
        assert_eq!(err, 0);
        assert_eq!(lparam, 16, "max sessions must round-trip");
        let mut sesid2: JET_SESID = 0;
        let err = JetBeginSessionA(env.instance, &mut sesid2, ptr::null(), ptr::null());
        assert_eq!(err, 0, "JetBeginSessionA err {err}");
        assert_eq!(JetEndSession(sesid2, 0), 0);
        let mut dup: JET_SESID = 0;
        let err = JetDupSession(env.sesid, &mut dup);
        assert_eq!(err, 0, "JetDupSession err {err}");
        assert_eq!(JetEndSession(dup, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn database_attach_open_close_executes() {
    unsafe {
        let env = new_instance("db");
        let (dbid, path) = create_db(&env, "main");
        let mut buf = [0u8; 512];
        let err = JetGetDatabaseInfoW(env.sesid, dbid, buf.as_mut_ptr() as *mut _, 512, 1);
        eprintln!("JetGetDatabaseInfoW level1 -> {err}");
        let err = JetCloseDatabase(env.sesid, dbid, 0);
        assert_eq!(err, 0, "JetCloseDatabase err {err}");
        let wpath = wide(&path);
        let mut dbid2 = 0u32;
        let err = JetOpenDatabaseW(env.sesid, wpath.as_ptr(), ptr::null(), &mut dbid2, 0);
        assert_eq!(err, 0, "JetOpenDatabaseW err {err}");
        assert_ne!(dbid2, 0);
        let (dbid3, path3) = create_db(&env, "second");
        assert_eq!(JetCloseDatabase(env.sesid, dbid3, 0), 0);
        // machine truth: a created database stays attached even after close, and
        // re-attaching fails with 1007 - detach first for a genuine round trip
        let wpath3 = wide(&path3);
        let err = JetDetachDatabaseW(env.sesid, wpath3.as_ptr());
        assert_eq!(err, 0, "JetDetachDatabaseW err {err}");
        let err = JetAttachDatabaseW(env.sesid, wpath3.as_ptr(), 0);
        assert_eq!(err, 0, "JetAttachDatabaseW err {err}");
        assert_eq!(JetCloseDatabase(env.sesid, dbid2, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn table_crud_and_navigation_execute() {
    unsafe {
        let env = new_instance("crud");
        let (dbid, _path) = create_db(&env, "data");
        let (tableid, _idcol, namecol, amountcol) = create_table(&env, dbid, "items");
        let err = JetBeginTransaction(env.sesid);
        assert_eq!(err, 0, "JetBeginTransaction err {err}");
        insert_row(&env, tableid, namecol, amountcol, "apple", 10);
        insert_row(&env, tableid, namecol, amountcol, "banana", 20);
        insert_row(&env, tableid, namecol, amountcol, "cherry", 30);
        let err = JetCommitTransaction(env.sesid, 0);
        assert_eq!(err, 0, "JetCommitTransaction err {err}");
        let err = JetMove(env.sesid, tableid, -2147483648i32, 0);
        assert_eq!(err, 0, "JetMove first err {err}");
        let mut names = Vec::new();
        loop {
            let mut buf = [0u16; 64];
            let mut actual = 0u32;
            let err = JetRetrieveColumn(env.sesid, tableid, namecol, buf.as_mut_ptr() as *mut _, 128, &mut actual, 0, ptr::null_mut());
            assert!(err == 0, "JetRetrieveColumn err {err}");
            let len = (actual / 2) as usize;
            names.push(String::from_utf16_lossy(&buf[..len]));
            let err = JetMove(env.sesid, tableid, 1, 0);
            if err != 0 {
                assert_eq!(err, JET_errNoCurrentRecord, "end of table must be no-current-record");
                break;
            }
        }
        assert_eq!(names, ["apple", "banana", "cherry"], "index order must sort by name");
        // machine truth: scanning to end-of-table drops index currency - reposition first
        assert_eq!(JetMove(env.sesid, tableid, -2147483648i32, 0), 0);
        let wbanana = wide("banana");
        let err = JetMakeKey(env.sesid, tableid, wbanana.as_ptr() as *const core::ffi::c_void, ((wbanana.len() - 1) * 2) as u32, JET_bitNewKey);
        assert_eq!(err, 0, "JetMakeKey err {err}");
        let err = JetSeek(env.sesid, tableid, JET_bitSeekEQ);
        assert_eq!(err, 0, "JetSeek eq err {err}");
        let mut amount = 0i32;
        let mut actual = 0u32;
        let err = JetRetrieveColumn(env.sesid, tableid, amountcol, &mut amount as *mut i32 as *mut _, 4, &mut actual, 0, ptr::null_mut());
        assert_eq!(err, 0);
        assert_eq!(amount, 20, "seek must land on the banana row");
        let mut bm = [0u8; 64];
        let mut bmlen = 0u32;
        let err = JetGetBookmark(env.sesid, tableid, bm.as_mut_ptr() as *mut _, 64, &mut bmlen);
        assert_eq!(err, 0, "JetGetBookmark err {err}");
        assert!(bmlen > 0);
        let err = JetMove(env.sesid, tableid, -2147483648i32, 0);
        assert_eq!(err, 0);
        let err = JetGotoBookmark(env.sesid, tableid, bm.as_ptr() as *const _, bmlen);
        assert_eq!(err, 0, "JetGotoBookmark err {err}");
        let mut amount2 = 0i32;
        let err = JetRetrieveColumn(env.sesid, tableid, amountcol, &mut amount2 as *mut i32 as *mut _, 4, &mut actual, 0, ptr::null_mut());
        assert_eq!(err, 0);
        assert_eq!(amount2, 20, "bookmark must return to the same row");
        let mut keybuf = [0u8; 256];
        let mut keylen = 0u32;
        let err = JetRetrieveKey(env.sesid, tableid, keybuf.as_mut_ptr() as *mut _, 256, &mut keylen, 0);
        assert_eq!(err, 0, "JetRetrieveKey err {err}");
        assert!(keylen > 0);
        let mut dupcur: JET_TABLEID = 0;
        let err = JetDupCursor(env.sesid, tableid, &mut dupcur, 0);
        assert_eq!(err, 0, "JetDupCursor err {err}");
        assert_eq!(JetCloseTable(env.sesid, dupcur), 0);
        let err = JetBeginTransaction(env.sesid);
        assert_eq!(err, 0);
        let err = JetPrepareUpdate(env.sesid, tableid, JET_prepReplace);
        assert_eq!(err, 0, "JetPrepareUpdate replace err {err}");
        let newamount = 99i32;
        let err = JetSetColumn(env.sesid, tableid, amountcol, &newamount as *const i32 as *const _, 4, 0, ptr::null());
        assert_eq!(err, 0);
        let err = JetUpdate(env.sesid, tableid, ptr::null_mut(), 0, ptr::null_mut());
        assert_eq!(err, 0);
        let err = JetCommitTransaction(env.sesid, 0);
        assert_eq!(err, 0);
        let mut amount3 = 0i32;
        let err = JetRetrieveColumn(env.sesid, tableid, amountcol, &mut amount3 as *mut i32 as *mut _, 4, &mut actual, 0, ptr::null_mut());
        assert_eq!(err, 0);
        assert_eq!(amount3, 99, "replace update must persist");
        let err = JetBeginTransaction(env.sesid);
        assert_eq!(err, 0);
        let err = JetDelete(env.sesid, tableid);
        assert_eq!(err, 0, "JetDelete err {err}");
        let err = JetRollback(env.sesid, 0);
        assert_eq!(err, 0, "JetRollback err {err}");
        let err = JetMove(env.sesid, tableid, -2147483648i32, 0);
        assert_eq!(err, 0, "row must survive rollback");
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}
