#![cfg(windows)]
//! Genuine execution of ESENT index-positioning APIs: index selection variants,
//! key ranges, record counts, position seeks and secondary-index bookmarks.

#![allow(non_snake_case)]

use std::ptr;
use windows_sys::Win32::Storage::Jet::*;
use windows_sys::Win32::Storage::StructuredStorage::JET_TABLEID;

include!("shared/jet_common.rs");

unsafe fn populated(env: &Instance, tag: &str) -> (u32, JET_TABLEID, u32, u32) {
    let (dbid, _) = create_db(env, tag);
    let (tableid, _idcol, namecol, amountcol) = create_table(env, dbid, "items");
    insert_row(env, tableid, namecol, amountcol, "apple", 10);
    insert_row(env, tableid, namecol, amountcol, "banana", 20);
    insert_row(env, tableid, namecol, amountcol, "cherry", 30);
    insert_row(env, tableid, namecol, amountcol, "date", 40);
    (dbid, tableid, namecol, amountcol)
}

#[test]
fn index_selection_variants_execute() {
    unsafe {
        let env = new_instance("isel");
        let (dbid, tableid, _n, _a) = populated(&env, "iseldb");
        // every numbered selection variant targets the same genuine index
        let err = JetSetCurrentIndexW(env.sesid, tableid, wide("primary").as_ptr());
        assert_eq!(err, 0, "JetSetCurrentIndexW err {err}");
        let err = JetSetCurrentIndex2W(env.sesid, tableid, wide("primary").as_ptr(), 0);
        assert_eq!(err, 0, "JetSetCurrentIndex2W err {err}");
        let err = JetSetCurrentIndex3W(env.sesid, tableid, wide("primary").as_ptr(), 0, 1);
        assert_eq!(err, 0, "JetSetCurrentIndex3W err {err}");
        let err = JetSetCurrentIndex4W(env.sesid, tableid, wide("primary").as_ptr(), ptr::null(), 0, 1);
        assert_eq!(err, 0, "JetSetCurrentIndex4W err {err}");
        // ansi variants on the same cursor
        let err = JetSetCurrentIndexA(env.sesid, tableid, b"primary\0".as_ptr() as *const i8);
        assert_eq!(err, 0, "JetSetCurrentIndexA err {err}");
        let err = JetSetCurrentIndex2A(env.sesid, tableid, b"primary\0".as_ptr() as *const i8, 0);
        assert_eq!(err, 0, "JetSetCurrentIndex2A err {err}");
        let err = JetSetCurrentIndex3A(env.sesid, tableid, b"primary\0".as_ptr() as *const i8, 0, 1);
        assert_eq!(err, 0, "JetSetCurrentIndex3A err {err}");
        let err = JetSetCurrentIndex4A(env.sesid, tableid, b"primary\0".as_ptr() as *const i8, ptr::null(), 0, 1);
        assert_eq!(err, 0, "JetSetCurrentIndex4A err {err}");
        // null resets to physical order - the cursor still navigates
        let err = JetSetCurrentIndexW(env.sesid, tableid, ptr::null());
        eprintln!("JetSetCurrentIndexW null-reset -> {err}");
        assert_eq!(JetSetCurrentIndexW(env.sesid, tableid, wide("primary").as_ptr()), 0);
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn index_range_and_record_count_execute() {
    unsafe {
        let env = new_instance("irange");
        let (dbid, tableid, namecol, _a) = populated(&env, "irangedb");
        // count records in the whole index range
        let mut count = 0u32;
        let err = JetIndexRecordCount(env.sesid, tableid, &mut count, 0);
        assert_eq!(err, 0, "JetIndexRecordCount err {err}");
        assert_eq!(count, 4, "four rows must count, got {count}");
        eprintln!("index record count: {count}");
        // limit the range to banana..cherry inclusive through key range flags
        let wbanana = wide("banana");
        assert_eq!(JetMakeKey(env.sesid, tableid, wbanana.as_ptr() as *const _, ((wbanana.len() - 1) * 2) as u32, JET_bitNewKey), 0);
        assert_eq!(JetSeek(env.sesid, tableid, JET_bitSeekGE), 0);
        let err = JetSetIndexRange(env.sesid, tableid, JET_bitRangeInclusive);
        eprintln!("JetSetIndexRange inclusive -> {err}");
        // position-based navigation: capture position of first row then goto it
        assert_eq!(JetMove(env.sesid, tableid, -2147483648i32, 0), 0);
        let mut pos: JET_RECPOS = std::mem::zeroed();
        pos.cbStruct = std::mem::size_of::<JET_RECPOS>() as u32;
        assert_eq!(JetGetRecordPosition(env.sesid, tableid, &mut pos, std::mem::size_of::<JET_RECPOS>() as u32), 0);
        eprintln!("first row position: lt {} total {}", pos.centriesLT, pos.centriesTotal);
        // move away and goto the captured position
        assert_eq!(JetMove(env.sesid, tableid, 1, 0), 0);
        let err = JetGotoPosition(env.sesid, tableid, &pos);
        assert_eq!(err, 0, "JetGotoPosition err {err}");
        let mut buf = [0u16; 32];
        let mut actual = 0u32;
        assert_eq!(JetRetrieveColumn(env.sesid, tableid, namecol, buf.as_mut_ptr() as *mut _, 64, &mut actual, 0, ptr::null_mut()), 0);
        let got = String::from_utf16_lossy(&buf[..(actual / 2) as usize]);
        assert_eq!(got, "apple", "position goto must land on the first row");
        eprintln!("goto position landed on: {got}");
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn secondary_bookmark_and_preread_execute() {
    unsafe {
        let env = new_instance("secbm");
        let (dbid, tableid, namecol, amountcol) = populated(&env, "secdb");
        // capture a secondary-index bookmark pair on a genuine row
        let wcherry = wide("cherry");
        assert_eq!(JetMakeKey(env.sesid, tableid, wcherry.as_ptr() as *const _, ((wcherry.len() - 1) * 2) as u32, JET_bitNewKey), 0);
        assert_eq!(JetSeek(env.sesid, tableid, JET_bitSeekEQ), 0);
        let mut seckey = [0u8; 256];
        let mut seckeylen = 0u32;
        let mut primbm = [0u8; 64];
        let mut primlen = 0u32;
        let err = JetGetSecondaryIndexBookmark(
            env.sesid,
            tableid,
            seckey.as_mut_ptr() as *mut _,
            256,
            &mut seckeylen,
            primbm.as_mut_ptr() as *mut _,
            64,
            &mut primlen,
            0,
        );
        assert_eq!(err, 0, "JetGetSecondaryIndexBookmark err {err}");
        assert!(seckeylen > 0 && primlen > 0);
        // navigate away then return through the bookmark pair
        assert_eq!(JetMove(env.sesid, tableid, -2147483648i32, 0), 0);
        let err = JetGotoSecondaryIndexBookmark(env.sesid, tableid, seckey.as_ptr() as *const _, seckeylen, primbm.as_ptr() as *const _, primlen, 0);
        assert_eq!(err, 0, "JetGotoSecondaryIndexBookmark err {err}");
        let mut amount = 0i32;
        let mut actual = 0u32;
        assert_eq!(JetRetrieveColumn(env.sesid, tableid, amountcol, &mut amount as *mut i32 as *mut _, 4, &mut actual, 0, ptr::null_mut()), 0);
        assert_eq!(amount, 30, "secondary bookmark must land back on cherry");
        eprintln!("secondary bookmark round-trip landed on amount {amount}");
        // preread keys for the genuine index key
        let keyptr: *const core::ffi::c_void = seckey.as_ptr() as *const _;
        let keylen = seckeylen;
        let mut preread = 0i32;
        let err = JetPrereadKeys(env.sesid, tableid, &keyptr, &keylen, 1, &mut preread, 0);
        eprintln!("JetPrereadKeys -> {err} preread {preread}");
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn temp_table_open_variants_execute() {
    unsafe {
        let env = new_instance("ttvar");
        // structured temporary-table open through the OPENTEMPORARYTABLE carrier
        let mut cd: JET_COLUMNDEF = std::mem::zeroed();
        cd.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        cd.coltyp = JET_coltypLongText;
        cd.cp = 1200;
        let mut colids = [0u32; 1];
        let mut ott: JET_OPENTEMPORARYTABLE = std::mem::zeroed();
        ott.cbStruct = std::mem::size_of::<JET_OPENTEMPORARYTABLE>() as u32;
        ott.prgcolumndef = &cd;
        ott.ccolumn = 1;
        ott.prgcolumnid = colids.as_mut_ptr();
        ott.cbKeyMost = 255;
        ott.cbVarSegMac = 128;
        let err = JetOpenTemporaryTable(env.sesid, &ott);
        eprintln!("JetOpenTemporaryTable -> {err}");
        if err == 0 && ott.tableid != 0 {
            assert_eq!(JetCloseTable(env.sesid, ott.tableid), 0);
        }
        // numbered variants with lcid and unicode-index parameters
        let mut tt2: JET_TABLEID = 0;
        let err = JetOpenTempTable2(env.sesid, &cd, 1, 0x409, 0, &mut tt2, colids.as_mut_ptr());
        eprintln!("JetOpenTempTable2 -> {err}");
        if err == 0 && tt2 != 0 {
            assert_eq!(JetCloseTable(env.sesid, tt2), 0);
        }
        let mut tt3: JET_TABLEID = 0;
        let err = JetOpenTempTable3(env.sesid, &cd, 1, ptr::null(), 0, &mut tt3, colids.as_mut_ptr());
        eprintln!("JetOpenTempTable3 -> {err}");
        if err == 0 && tt3 != 0 {
            assert_eq!(JetCloseTable(env.sesid, tt3), 0);
        }
        drop_instance(env);
    }
}

#[test]
fn update2_bookmark_writeback_executes() {
    unsafe {
        let env = new_instance("upd2");
        let (dbid, _) = create_db(&env, "upd2db");
        let (tableid, _i, namecol, amountcol) = create_table(&env, dbid, "items");
        // update2 writes the inserted row's bookmark back into the caller buffer
        assert_eq!(JetBeginTransaction(env.sesid), 0);
        assert_eq!(JetPrepareUpdate(env.sesid, tableid, JET_prepInsert), 0);
        let wv = wide("bookmarkrow");
        assert_eq!(JetSetColumn(env.sesid, tableid, namecol, wv.as_ptr() as *const _, ((wv.len() - 1) * 2) as u32, 0, ptr::null()), 0);
        let mut bm = [0u8; 64];
        let mut bmlen = 0u32;
        let err = JetUpdate2(env.sesid, tableid, bm.as_mut_ptr() as *mut _, 64, &mut bmlen, 0);
        assert_eq!(err, 0, "JetUpdate2 err {err}");
        assert!(bmlen > 0, "update2 must write back a bookmark");
        assert_eq!(JetCommitTransaction(env.sesid, 0), 0);
        eprintln!("update2 bookmark length {bmlen}");
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}
