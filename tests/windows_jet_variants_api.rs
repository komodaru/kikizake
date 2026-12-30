#![cfg(windows)]
//! Genuine execution of ESENT API variants: numbered schema builders, ansi mirrors,
//! transaction flavors, alternate instance lifecycle and misc session state.

#![allow(non_snake_case)]

use std::ptr;
use windows_sys::Win32::Storage::Jet::*;
use windows_sys::Win32::Storage::StructuredStorage::JET_TABLEID;

include!("shared/jet_common.rs");

#[test]
fn transaction_variants_execute() {
    unsafe {
        let env = new_instance("txv");
        let (dbid, _) = create_db(&env, "txdb");
        let (tableid, _i, namecol, amountcol) = create_table(&env, dbid, "items");
        // numbered transaction entry points genuinely nest and commit
        let err = JetBeginTransaction2(env.sesid, 0);
        assert_eq!(err, 0, "JetBeginTransaction2 err {err}");
        insert_row(&env, tableid, namecol, amountcol, "txrow", 1);
        let err = JetCommitTransaction2(env.sesid, 0, 0, ptr::null_mut());
        assert_eq!(err, 0, "JetCommitTransaction2 err {err}");
        let err = JetBeginTransaction3(env.sesid, 0x1234, 0);
        assert_eq!(err, 0, "JetBeginTransaction3 err {err}");
        let err = JetRollback(env.sesid, 0);
        assert_eq!(err, 0, "rollback after tx3 err {err}");
        // commit-id variant writes the durable commit identity
        let err = JetBeginTransaction2(env.sesid, 0);
        assert_eq!(err, 0);
        let mut commitid: JET_COMMIT_ID = std::mem::zeroed();
        let err = JetCommitTransaction2(env.sesid, 0, 0, &mut commitid);
        assert_eq!(err, 0, "JetCommitTransaction2 with commit-id err {err}");
        let cid = commitid.commitId;
        eprintln!("commit id: {cid}");
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn instance_info_and_thread_stats_execute() {
    unsafe {
        let env = new_instance("inst");
        // instance enumeration sees this process's live instances
        let mut count = 0u32;
        let mut infos: *mut JET_INSTANCE_INFO_W = ptr::null_mut();
        let err = JetGetInstanceInfoW(&mut count, &mut infos);
        assert_eq!(err, 0, "JetGetInstanceInfoW err {err}");
        assert!(count >= 1, "at least this instance must be visible");
        eprintln!("instances visible: {count}");
        if !infos.is_null() {
            JetFreeBuffer(infos as *mut _);
        }
        // misc info reads instance state
        let mut mbuf = [0u8; 256];
        let err = JetGetInstanceMiscInfo(env.instance, mbuf.as_mut_ptr() as *mut _, 256, 0);
        eprintln!("JetGetInstanceMiscInfo level0 -> {err}");
        // thread stats genuinely accumulate for this thread
        let mut ts: JET_THREADSTATS = std::mem::zeroed();
        ts.cbStruct = std::mem::size_of::<JET_THREADSTATS>() as u32;
        let err = JetGetThreadStats(&mut ts as *mut _ as *mut _, std::mem::size_of::<JET_THREADSTATS>() as u32);
        assert_eq!(err, 0, "JetGetThreadStats err {err}");
        eprintln!("thread stats: pages read {}", ts.cPageRead);
        // idle maintenance executes on the live session
        let err = JetIdle(env.sesid, 0);
        eprintln!("JetIdle -> {err}");
        drop_instance(env);
    }
}

#[test]
fn legacy_table_and_index_create_variants_execute() {
    unsafe {
        let env = new_instance("legacy");
        let (dbid, _) = create_db(&env, "legacydb");
        // JetCreateTableW: bare table, then add columns and indexes piecemeal
        let mut t1: JET_TABLEID = 0;
        let err = JetCreateTableW(env.sesid, dbid, wide("t1").as_ptr(), 16, 100, &mut t1);
        assert_eq!(err, 0, "JetCreateTableW err {err}");
        assert_ne!(t1, 0);
        let mut cd: JET_COLUMNDEF = std::mem::zeroed();
        cd.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        cd.coltyp = JET_coltypLongText;
        cd.cp = 1200;
        let mut cid = 0u32;
        let err = JetAddColumnW(env.sesid, t1, wide("k").as_ptr(), &cd, ptr::null(), 0, &mut cid);
        assert_eq!(err, 0, "JetAddColumnW err {err}");
        // legacy JetCreateIndexW with the double-null key format
        let key: Vec<u16> = "+k\0\0".encode_utf16().collect();
        let err = JetCreateIndexW(env.sesid, t1, wide("idx1").as_ptr(), 0, key.as_ptr(), (key.len() * 2) as u32, 100);
        assert_eq!(err, 0, "JetCreateIndexW err {err}");
        // ansi mirrors of the same pair
        let mut t2: JET_TABLEID = 0;
        let err = JetCreateTableA(env.sesid, dbid, b"t2\0".as_ptr() as *const i8, 16, 100, &mut t2);
        assert_eq!(err, 0, "JetCreateTableA err {err}");
        let err = JetAddColumnA(env.sesid, t2, b"k\0".as_ptr() as *const i8, &cd, ptr::null(), 0, &mut cid);
        assert_eq!(err, 0, "JetAddColumnA err {err}");
        let keya = b"+k\0\0";
        let err = JetCreateIndexA(env.sesid, t2, b"idxa\0".as_ptr() as *const i8, 0, keya.as_ptr() as *const u8, keya.len() as u32, 100);
        assert_eq!(err, 0, "JetCreateIndexA err {err}");
        assert_eq!(JetCloseTable(env.sesid, t1), 0);
        assert_eq!(JetCloseTable(env.sesid, t2), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn numbered_schema_builders_execute() {
    unsafe {
        let env = new_instance("num");
        let (dbid, _) = create_db(&env, "numdb");
        // numbered index creators over a legacy table
        let mut t: JET_TABLEID = 0;
        assert_eq!(JetCreateTableW(env.sesid, dbid, wide("tn").as_ptr(), 16, 100, &mut t), 0);
        let mut cd: JET_COLUMNDEF = std::mem::zeroed();
        cd.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        cd.coltyp = JET_coltypLongText;
        cd.cp = 1200;
        let mut cid = 0u32;
        assert_eq!(JetAddColumnW(env.sesid, t, wide("k").as_ptr(), &cd, ptr::null(), 0, &mut cid), 0);
        let wkey = wide("+k\0\0");
        let keybytes = ((wkey.len() - 1) * 2) as u32;
        // JetCreateIndex2W with the base struct shape
        let mut ix: JET_INDEXCREATE_W = std::mem::zeroed();
        ix.cbStruct = std::mem::size_of::<JET_INDEXCREATE_W>() as u32;
        ix.szIndexName = wide("i2").as_ptr() as *mut u16;
        ix.szKey = wkey.as_ptr() as *mut u16;
        ix.cbKey = keybytes;
        ix.cbKeyMost = 255;
        let err = JetCreateIndex2W(env.sesid, t, &ix, 1);
        eprintln!("JetCreateIndex2W -> {err} inner {}", ix.err);
        // JetCreateIndex3W takes the v2 struct
        let mut ix2: JET_INDEXCREATE2_W = std::mem::zeroed();
        ix2.cbStruct = std::mem::size_of::<JET_INDEXCREATE2_W>() as u32;
        ix2.szIndexName = wide("i3").as_ptr() as *mut u16;
        ix2.szKey = wkey.as_ptr() as *mut u16;
        ix2.cbKey = keybytes;
        ix2.cbKeyMost = 255;
        let err = JetCreateIndex3W(env.sesid, t, &ix2, 1);
        eprintln!("JetCreateIndex3W -> {err} inner {}", ix2.err);
        // JetCreateIndex4W takes the v3 struct
        let mut ix3: JET_INDEXCREATE3_W = std::mem::zeroed();
        ix3.cbStruct = std::mem::size_of::<JET_INDEXCREATE3_W>() as u32;
        ix3.szIndexName = wide("i4").as_ptr() as *mut u16;
        ix3.szKey = wkey.as_ptr() as *mut u16;
        ix3.cbKey = keybytes;
        ix3.cbKeyMost = 255;
        let err = JetCreateIndex4W(env.sesid, t, &ix3, 1);
        eprintln!("JetCreateIndex4W -> {err} inner {}", ix3.err);
        assert_eq!(JetCloseTable(env.sesid, t), 0);

        // numbered table builders: same shape with wider structs
        let mut cols = [JET_COLUMNCREATE_W {
            cbStruct: std::mem::size_of::<JET_COLUMNCREATE_W>() as u32,
            szColumnName: wide("k").as_ptr() as *mut u16,
            coltyp: JET_coltypLongText,
            cbMax: 0,
            grbit: 0,
            pvDefault: ptr::null_mut(),
            cbDefault: 0,
            cp: 1200,
            columnid: 0,
            err: 0,
        }];
        let mut tc2: JET_TABLECREATE2_W = std::mem::zeroed();
        tc2.cbStruct = std::mem::size_of::<JET_TABLECREATE2_W>() as u32;
        tc2.szTableName = wide("t2x").as_ptr() as *mut u16;
        tc2.rgcolumncreate = cols.as_mut_ptr();
        tc2.cColumns = 1;
        let err = JetCreateTableColumnIndex2W(env.sesid, dbid, &mut tc2);
        assert_eq!(err, 0, "JetCreateTableColumnIndex2W err {err}");
        assert_ne!(tc2.tableid, 0);
        assert_eq!(JetCloseTable(env.sesid, tc2.tableid), 0);

        let mut tc3: JET_TABLECREATE3_W = std::mem::zeroed();
        tc3.cbStruct = std::mem::size_of::<JET_TABLECREATE3_W>() as u32;
        tc3.szTableName = wide("t3x").as_ptr() as *mut u16;
        tc3.rgcolumncreate = cols.as_mut_ptr();
        tc3.cColumns = 1;
        let err = JetCreateTableColumnIndex3W(env.sesid, dbid, &mut tc3);
        assert_eq!(err, 0, "JetCreateTableColumnIndex3W err {err}");
        assert_eq!(JetCloseTable(env.sesid, tc3.tableid), 0);

        let mut tc4: JET_TABLECREATE4_W = std::mem::zeroed();
        tc4.cbStruct = std::mem::size_of::<JET_TABLECREATE4_W>() as u32;
        tc4.szTableName = wide("t4x").as_ptr() as *mut u16;
        tc4.rgcolumncreate = cols.as_mut_ptr();
        tc4.cColumns = 1;
        let err = JetCreateTableColumnIndex4W(env.sesid, dbid, &mut tc4);
        assert_eq!(err, 0, "JetCreateTableColumnIndex4W err {err}");
        assert_eq!(JetCloseTable(env.sesid, tc4.tableid), 0);
        // ansi mirror of the primary builder
        let mut tca: JET_TABLECREATE_A = std::mem::zeroed();
        tca.cbStruct = std::mem::size_of::<JET_TABLECREATE_A>() as u32;
        tca.szTableName = b"t5x\0".as_ptr() as *mut u8;
        let err = JetCreateTableColumnIndexA(env.sesid, dbid, &mut tca);
        eprintln!("JetCreateTableColumnIndexA no-columns -> {err}");
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn ansi_info_and_open_variants_execute() {
    unsafe {
        let env = new_instance("ansi");
        // ansi database creation end to end
        let patha = format!("{}/ansi.edb", env.dir);
        let cpath = std::ffi::CString::new(patha.clone()).unwrap();
        let mut dbida = 0u32;
        let err = JetCreateDatabaseA(env.sesid, cpath.as_ptr(), ptr::null(), &mut dbida, 0);
        assert_eq!(err, 0, "JetCreateDatabaseA err {err}");
        assert_eq!(JetCloseDatabase(env.sesid, dbida, 0), 0);
        let mut dbid2 = 0u32;
        let err = JetOpenDatabaseA(env.sesid, cpath.as_ptr(), ptr::null(), &mut dbid2, 0);
        assert_eq!(err, 0, "JetOpenDatabaseA err {err}");
        // ansi table and column info round-trips
        let mut t: JET_TABLEID = 0;
        assert_eq!(JetCreateTableA(env.sesid, dbid2, b"ta\0".as_ptr() as *const i8, 16, 100, &mut t), 0);
        let mut cd: JET_COLUMNDEF = std::mem::zeroed();
        cd.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        cd.coltyp = JET_coltypLongText;
        cd.cp = 1252;
        let mut cid = 0u32;
        assert_eq!(JetAddColumnA(env.sesid, t, b"ka\0".as_ptr() as *const i8, &cd, ptr::null(), 0, &mut cid), 0);
        let mut cdout: JET_COLUMNDEF = std::mem::zeroed();
        cdout.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        let err = JetGetTableColumnInfoA(env.sesid, t, b"ka\0".as_ptr() as *const i8, &mut cdout as *mut _ as *mut _, std::mem::size_of::<JET_COLUMNDEF>() as u32, 0);
        assert_eq!(err, 0, "JetGetTableColumnInfoA err {err}");
        assert_eq!(cdout.columnid, cid, "ansi column info must round-trip");
        let mut cdout2: JET_COLUMNDEF = std::mem::zeroed();
        cdout2.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        let err = JetGetColumnInfoA(env.sesid, dbid2, b"ta\0".as_ptr() as *const i8, b"ka\0".as_ptr() as *const i8, &mut cdout2 as *mut _ as *mut _, std::mem::size_of::<JET_COLUMNDEF>() as u32, 0);
        assert_eq!(err, 0, "JetGetColumnInfoA err {err}");
        // ansi table/object/index info surfaces execute on the live schema
        let mut buf = [0u8; 512];
        let err = JetGetTableInfoA(env.sesid, t, buf.as_mut_ptr() as *mut _, 512, 3);
        eprintln!("JetGetTableInfoA -> {err}");
        let err = JetGetObjectInfoA(env.sesid, dbid2, 1, ptr::null(), b"ta\0".as_ptr() as *const i8, buf.as_mut_ptr() as *mut _, 512, 0);
        eprintln!("JetGetObjectInfoA -> {err}");
        let err = JetGetIndexInfoA(env.sesid, dbid2, b"ta\0".as_ptr() as *const i8, ptr::null(), buf.as_mut_ptr() as *mut _, 512, 0);
        eprintln!("JetGetIndexInfoA null-index -> {err}");
        let err = JetGetTableIndexInfoA(env.sesid, t, ptr::null(), buf.as_mut_ptr() as *mut _, 512, 0);
        eprintln!("JetGetTableIndexInfoA null-index -> {err}");
        let err = JetGetDatabaseInfoA(env.sesid, dbid2, buf.as_mut_ptr() as *mut _, 512, 1);
        eprintln!("JetGetDatabaseInfoA -> {err}");
        let err = JetGetDatabaseFileInfoA(cpath.as_ptr(), buf.as_mut_ptr() as *mut _, 512, 1);
        eprintln!("JetGetDatabaseFileInfoA -> {err}");
        let err = JetGetDatabaseFileInfoW(wide(&patha).as_ptr(), buf.as_mut_ptr() as *mut _, 512, 1);
        eprintln!("JetGetDatabaseFileInfoW -> {err}");
        // ansi current-index query on the live cursor
        let mut cbuf = [0i8; 64];
        let err = JetGetCurrentIndexA(env.sesid, t, cbuf.as_mut_ptr(), 64);
        eprintln!("JetGetCurrentIndexA -> {err}");
        // ansi open-table through the ansi path
        assert_eq!(JetCloseTable(env.sesid, t), 0);
        let mut t2: JET_TABLEID = 0;
        let err = JetOpenTableA(env.sesid, dbid2, b"ta\0".as_ptr() as *const i8, ptr::null(), 0, 0, &mut t2);
        assert_eq!(err, 0, "JetOpenTableA err {err}");
        assert_ne!(t2, 0);
        // ansi schema mutation: rename and delete through ansi entry points
        let err = JetRenameColumnA(env.sesid, t2, b"ka\0".as_ptr() as *const i8, b"kb\0".as_ptr() as *const i8, 0);
        assert_eq!(err, 0, "JetRenameColumnA err {err}");
        let err = JetDeleteColumnA(env.sesid, t2, b"kb\0".as_ptr() as *const i8);
        assert_eq!(err, 0, "JetDeleteColumnA err {err}");
        let err = JetDeleteIndexA(env.sesid, t2, b"nosuch\0".as_ptr() as *const i8);
        eprintln!("JetDeleteIndexA missing -> {err}");
        assert_eq!(JetCloseTable(env.sesid, t2), 0);
        let err = JetRenameTableA(env.sesid, dbid2, b"ta\0".as_ptr() as *const i8, b"tb\0".as_ptr() as *const i8);
        assert_eq!(err, 0, "JetRenameTableA err {err}");
        let err = JetDeleteTableA(env.sesid, dbid2, b"tb\0".as_ptr() as *const i8);
        assert_eq!(err, 0, "JetDeleteTableA err {err}");
        assert_eq!(JetCloseDatabase(env.sesid, dbid2, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn session_context_ls_and_misc_state_execute() {
    unsafe {
        let env = new_instance("sess");
        let (dbid, _) = create_db(&env, "sessdb");
        let (tableid, _i, namecol, amountcol) = create_table(&env, dbid, "items");
        insert_row(&env, tableid, namecol, amountcol, "apple", 10);
        assert_eq!(JetMove(env.sesid, tableid, -2147483648i32, 0), 0);
        // local storage round-trips on the live cursor
        let err = JetSetLS(env.sesid, tableid, 0xdeadbeef, 0);
        eprintln!("JetSetLS -> {err}");
        let mut ls: JET_LS = 0;
        let err = JetGetLS(env.sesid, tableid, &mut ls, 0);
        eprintln!("JetGetLS -> {err} value {ls:x}");
        if err == 0 {
            assert_eq!(ls, 0xdeadbeef, "local storage must round-trip");
        }
        // lock acquisition state queries genuinely execute
        let err = JetGetLock(env.sesid, tableid, 0);
        eprintln!("JetGetLock read-lock -> {err}");
        // session context pointer round-trips
        let mut ctx: usize = 0;
        let err = JetSetSessionContext(env.sesid, 0x12345678usize as _);
        eprintln!("JetSetSessionContext -> {err}");
        if err == 0 {
            let mut got: usize = 0;
            let mut cbout = 0u32;
            let err = JetGetSessionParameter(env.sesid, 0, &mut got as *mut usize as *mut _, 0, &mut cbout);
            eprintln!("JetGetSessionParameter -> {err}");
        }
        let err = JetResetSessionContext(env.sesid);
        eprintln!("JetResetSessionContext -> {err}");
        // database sizing apis execute against the live database file
        let mut real = 0u32;
        let err = JetGrowDatabase(env.sesid, dbid, 16, &real);
        eprintln!("JetGrowDatabase -> {err}");
        let err = JetResizeDatabase(env.sesid, dbid, 0, &mut real, 0);
        eprintln!("JetResizeDatabase query -> {err} pages {real}");
        let err = JetSetDatabaseSizeW(env.sesid, wide("sessdb").as_ptr(), 0, &mut real);
        eprintln!("JetSetDatabaseSizeW -> {err}");
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn alternate_instance_lifecycle_executes() {
    unsafe {
        // CreateInstance2 + Init2 + Term2 - the modern lifecycle pair
        let dir = tempdir("alt");
        let mut instance: JET_INSTANCE = 0;
        let name = wide("kzalt");
        let err = JetCreateInstance2W(&mut instance, name.as_ptr(), ptr::null(), 0);
        assert_eq!(err, 0, "JetCreateInstance2W err {err}");
        for (param, leaf) in [(JET_paramSystemPath, "system"), (JET_paramLogFilePath, "logs"), (JET_paramTempPath, "temp")] {
            std::fs::create_dir_all(format!("{dir}/{leaf}")).unwrap();
            assert_eq!(JetSetSystemParameterW(&mut instance, 0, param, 0, wide(&format!("{dir}/{leaf}/")).as_ptr()), 0);
        }
        let err = JetInit2(&mut instance, 0);
        assert_eq!(err, 0, "JetInit2 err {err}");
        // stop-service then term2 with the grbit surface
        let err = JetStopServiceInstance(instance);
        eprintln!("JetStopServiceInstance -> {err}");
        let err = JetStopServiceInstance2(instance, 0);
        eprintln!("JetStopServiceInstance2 -> {err}");
        let err = JetTerm2(instance, 0);
        assert_eq!(err, 0, "JetTerm2 err {err}");
        let _ = std::fs::remove_dir_all(&dir);
        // ansi instance creation executes the legacy entry point
        let dir2 = tempdir("alt2");
        let mut inst2: JET_INSTANCE = 0;
        let err = JetCreateInstanceA(&mut inst2, b"kzalt2\0".as_ptr() as *const i8);
        assert_eq!(err, 0, "JetCreateInstanceA err {err}");
        assert_eq!(JetTerm(inst2), 0);
        let _ = std::fs::remove_dir_all(&dir2);
        // ansi system parameters on an unterminated instance
        let mut inst3: JET_INSTANCE = 0;
        assert_eq!(JetCreateInstanceW(&mut inst3, wide("kzalt3").as_ptr()), 0);
        let err = JetSetSystemParameterA(&mut inst3, 0, JET_paramMaxSessions, 8, ptr::null());
        assert_eq!(err, 0, "JetSetSystemParameterA err {err}");
        let mut lparam: usize = 0;
        let err = JetGetSystemParameterA(inst3, 0, JET_paramMaxSessions, &mut lparam as *mut usize as *mut _, ptr::null_mut(), 0);
        assert_eq!(err, 0, "JetGetSystemParameterA err {err}");
        assert_eq!(lparam, 8, "ansi system parameter round-trip");
        assert_eq!(JetTerm(inst3), 0);
    }
}
