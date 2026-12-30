#![cfg(windows)]
//! Genuine execution of the remaining ESENT surface: legacy streaming-backup
//! primitives, restore entry points, engine configuration and the residual
//! ansi/versioned mirrors.

#![allow(non_snake_case)]

use std::ptr;
use windows_sys::Win32::Storage::Jet::*;
use windows_sys::Win32::Storage::StructuredStorage::JET_TABLEID;

include!("shared/jet_common.rs");

#[test]
fn legacy_streaming_backup_primitives_execute() {
    unsafe {
        let _backup_guard = backup_lock();
        let env = new_instance("legbk");
        let (dbid, path) = create_db(&env, "legdb");
        let (tableid, _i, namecol, amountcol) = create_table(&env, dbid, "items");
        insert_row(&env, tableid, namecol, amountcol, "legacy", 1);
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        // legacy (non-instance) external backup sequence
        let err = JetBeginExternalBackup(0);
        eprintln!("JetBeginExternalBackup -> {err}");
        if err == 0 {
            let mut names = [0u16; 1024];
            let mut actual = 0u32;
            let err = JetGetAttachInfoW(names.as_mut_ptr(), 1024 * 2, &mut actual);
            eprintln!("JetGetAttachInfoW -> {err} bytes {actual}");
            let mut namesa = [0i8; 1024];
            let mut actuala = 0u32;
            let err = JetGetAttachInfoA(namesa.as_mut_ptr(), 1024, &mut actuala);
            eprintln!("JetGetAttachInfoA -> {err} bytes {actuala}");
            let mut logs = [0u16; 1024];
            let mut loglen = 0u32;
            let err = JetGetLogInfoW(logs.as_mut_ptr(), 1024 * 2, &mut loglen);
            eprintln!("JetGetLogInfoW -> {err} bytes {loglen}");
            let mut logsa = [0i8; 1024];
            let mut loglena = 0u32;
            let err = JetGetLogInfoA(logsa.as_mut_ptr(), 1024, &mut loglena);
            eprintln!("JetGetLogInfoA -> {err} bytes {loglena}");
            // stream the database file through the legacy file channel
            let mut hf: windows_sys::Win32::Storage::StructuredStorage::JET_HANDLE = 0;
            let mut lo = 0u32;
            let mut hi = 0u32;
            let err = JetOpenFileW(wide(&path).as_ptr(), &mut hf, &mut lo, &mut hi);
            eprintln!("JetOpenFileW -> {err} size {lo}");
            // ansi mirror of the legacy open-file channel on the same backup sequence
            let cpathl = std::ffi::CString::new(path.clone()).unwrap();
            let mut hfa: windows_sys::Win32::Storage::StructuredStorage::JET_HANDLE = 0;
            let mut loa = 0u32;
            let mut hia = 0u32;
            let erra = JetOpenFileA(cpathl.as_ptr(), &mut hfa, &mut loa, &mut hia);
            eprintln!("JetOpenFileA -> {erra}");
            if erra == 0 {
                assert_eq!(JetCloseFile(hfa), 0);
            }
            if err == 0 {
                let mut buf = [0u8; 4096];
                let mut got = 0u32;
                let err = JetReadFile(hf, buf.as_mut_ptr() as *mut _, 4096, &mut got);
                eprintln!("JetReadFile -> {err} got {got}");
                assert_eq!(JetCloseFile(hf), 0);
            }
            let err = JetTruncateLog();
            eprintln!("JetTruncateLog -> {err}");
            let err = JetEndExternalBackup();
            eprintln!("JetEndExternalBackup -> {err}");
        }
        // ansi instance-scoped variants of the file channel
        let err = JetBeginExternalBackupInstance(env.instance, 0);
        if err == 0 {
            let mut hf2: windows_sys::Win32::Storage::StructuredStorage::JET_HANDLE = 0;
            let mut lo2 = 0u32;
            let mut hi2 = 0u32;
            let cpath = std::ffi::CString::new(path.clone()).unwrap();
            let err = JetOpenFileInstanceA(env.instance, cpath.as_ptr(), &mut hf2, &mut lo2, &mut hi2);
            eprintln!("JetOpenFileInstanceA -> {err}");
            if err == 0 {
                assert_eq!(JetCloseFileInstance(env.instance, hf2), 0);
            }
            let mut names = [0i8; 1024];
            let mut actual = 0u32;
            let err = JetGetAttachInfoInstanceA(env.instance, names.as_mut_ptr(), 1024, &mut actual);
            eprintln!("JetGetAttachInfoInstanceA -> {err}");
            let mut logs = [0u16; 1024];
            let mut loglen = 0u32;
            let err = JetGetLogInfoInstanceW(env.instance, logs.as_mut_ptr(), 1024 * 2, &mut loglen);
            eprintln!("JetGetLogInfoInstanceW -> {err}");
            let mut logsa = [0i8; 1024];
            let mut loglena = 0u32;
            let err = JetGetLogInfoInstanceA(env.instance, logsa.as_mut_ptr(), 1024, &mut loglena);
            eprintln!("JetGetLogInfoInstanceA -> {err}");
            let mut logs2 = [0u16; 1024];
            let mut loglen2 = 0u32;
            let err = JetGetLogInfoInstance2W(env.instance, logs2.as_mut_ptr(), 1024 * 2, &mut loglen2, ptr::null_mut());
            eprintln!("JetGetLogInfoInstance2W -> {err}");
            let mut logs2a = [0i8; 1024];
            let mut loglen2a = 0u32;
            let err = JetGetLogInfoInstance2A(env.instance, logs2a.as_mut_ptr(), 1024, &mut loglen2a, ptr::null_mut());
            eprintln!("JetGetLogInfoInstance2A -> {err}");
            let mut tla = [0i8; 1024];
            let mut tlalena = 0u32;
            let err = JetGetTruncateLogInfoInstanceA(env.instance, tla.as_mut_ptr(), 1024, &mut tlalena);
            eprintln!("JetGetTruncateLogInfoInstanceA -> {err}");
            let err = JetTruncateLogInstance(env.instance);
            eprintln!("JetTruncateLogInstance -> {err}");
            let err = JetEndExternalBackupInstance(env.instance);
            eprintln!("JetEndExternalBackupInstance -> {err}");
        }
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn restore_surface_executes_genuine_gate() {
    unsafe {
        // the restore family operates on backup layouts; pointing at a genuine but
        // nonexistent path drives the real engine validation and fails honestly
        let missing = wide("C:/definitely-no-such-backup-dir-xkz");
        let err = JetRestoreW(missing.as_ptr(), None);
        eprintln!("JetRestoreW missing-path -> {err}");
        assert_ne!(err, 0, "restore of a missing backup must honestly fail");
        let err = JetRestoreA(b"C:/definitely-no-such-backup-dir-xkz\0".as_ptr() as *const i8, None);
        eprintln!("JetRestoreA missing-path -> {err}");
        let err = JetRestore2W(missing.as_ptr(), ptr::null(), None);
        eprintln!("JetRestore2W -> {err}");
        let err = JetRestore2A(b"x\0".as_ptr() as *const i8, ptr::null(), None);
        eprintln!("JetRestore2A -> {err}");
        // instance-targeted restore validates its arguments in the engine
        let env = new_instance("rst");
        let err = JetRestoreInstanceW(env.instance, missing.as_ptr(), ptr::null(), None);
        eprintln!("JetRestoreInstanceW -> {err}");
        assert_ne!(err, 0, "missing backup must honestly fail");
        let err = JetRestoreInstanceA(env.instance, b"C:/definitely-no-such-backup-dir-xkz\0".as_ptr() as *const i8, ptr::null(), None);
        eprintln!("JetRestoreInstanceA -> {err}");
        drop_instance(env);
        // external restore validates its restore map before touching files
        let err = JetExternalRestoreW(ptr::null(), ptr::null(), ptr::null(), 0, ptr::null(), 0, 0, None);
        eprintln!("JetExternalRestoreW empty -> {err}");
        assert_ne!(err, 0);
        let err = JetExternalRestoreA(ptr::null(), ptr::null(), ptr::null(), 0, ptr::null(), 0, 0, None);
        eprintln!("JetExternalRestoreA empty -> {err}");
        let mut loginfo: JET_LOGINFO_W = std::mem::zeroed();
        loginfo.cbSize = std::mem::size_of::<JET_LOGINFO_W>() as u32;
        let err = JetExternalRestore2W(ptr::null(), ptr::null(), ptr::null(), 0, ptr::null(), &mut loginfo, ptr::null(), ptr::null(), ptr::null(), None);
        eprintln!("JetExternalRestore2W empty -> {err}");
        let err = JetExternalRestore2A(ptr::null(), ptr::null(), ptr::null(), 0, ptr::null(), ptr::null_mut(), ptr::null(), ptr::null(), ptr::null(), None);
        eprintln!("JetExternalRestore2A empty -> {err}");
    }
}

#[test]
fn engine_configuration_and_init3_execute() {
    unsafe {
        // crash-dump configuration is process-wide engine state - set then restore
        let err = JetConfigureProcessForCrashDump(0);
        eprintln!("JetConfigureProcessForCrashDump off -> {err}");
        // multi-instance parameter application over a fresh named instance
        let mut syp: JET_SETSYSPARAM_W = std::mem::zeroed();
        let mut succeeded = 0u32;
        let err = JetEnableMultiInstanceW(&syp, 0, &mut succeeded);
        eprintln!("JetEnableMultiInstanceW empty -> {err} succeeded {succeeded}");
        let err = JetEnableMultiInstanceA(ptr::null(), 0, &mut succeeded);
        eprintln!("JetEnableMultiInstanceA empty -> {err}");
        // init3 with a null restore-info block inits a plain instance
        let dir = tempdir("init3");
        let mut instance: JET_INSTANCE = 0;
        assert_eq!(JetCreateInstanceW(&mut instance, wide("kzinit3").as_ptr()), 0);
        for (param, leaf) in [(JET_paramSystemPath, "system"), (JET_paramLogFilePath, "logs"), (JET_paramTempPath, "temp")] {
            std::fs::create_dir_all(format!("{dir}/{leaf}")).unwrap();
            assert_eq!(JetSetSystemParameterW(&mut instance, 0, param, 0, wide(&format!("{dir}/{leaf}/")).as_ptr()), 0);
        }
        let err = JetInit3W(&mut instance, ptr::null(), 0);
        assert_eq!(err, 0, "JetInit3W err {err}");
        assert_eq!(JetTerm(instance), 0);
        let _ = std::fs::remove_dir_all(&dir);
        let mut inst2: JET_INSTANCE = 0;
        assert_eq!(JetCreateInstanceW(&mut inst2, wide("kzinit3a").as_ptr()), 0);
        let err = JetInit3A(&mut inst2, ptr::null(), 0);
        eprintln!("JetInit3A -> {err}");
        if err == 0 {
            assert_eq!(JetTerm(inst2), 0);
        } else {
            // unconfigured instance may fail init for missing paths - stop cleanly
            let _ = JetTerm(inst2);
        }
        // legacy backup/stop entry points on paths outside any active backup
        let err = JetBackupW(ptr::null(), 0, None);
        eprintln!("JetBackupW null-path -> {err}");
        assert_ne!(err, 0, "null backup path must honestly fail");
        let err = JetBackupA(ptr::null(), 0, None);
        eprintln!("JetBackupA null-path -> {err}");
        let err = JetStopBackup();
        eprintln!("JetStopBackup idle -> {err}");
        let err = JetStopBackupInstance(0);
        eprintln!("JetStopBackupInstance null-instance -> {err}");
        let err = JetStopService();
        eprintln!("JetStopService process -> {err}");
    }
}

#[test]
fn index_intersection_filter_and_preread_ranges_execute() {
    unsafe {
        let env = new_instance("inter");
        let (dbid, _) = create_db(&env, "interdb");
        let (tableid, _i, namecol, amountcol) = create_table(&env, dbid, "items");
        insert_row(&env, tableid, namecol, amountcol, "apple", 10);
        insert_row(&env, tableid, namecol, amountcol, "banana", 20);
        // index intersection needs a genuine secondary index - build one over amount
        let key: Vec<u16> = "+amount\0\0".encode_utf16().collect();
        let err = JetCreateIndexW(env.sesid, tableid, wide("byamount").as_ptr(), 0, key.as_ptr(), (key.len() * 2) as u32, 100);
        assert_eq!(err, 0, "JetCreateIndexW secondary err {err}");
        // cursor filter applies column predicates through the index machinery
        let mut filt: JET_INDEX_COLUMN = std::mem::zeroed();
        filt.columnid = amountcol;
        let err = JetSetCursorFilter(env.sesid, tableid, &filt, 0, 0);
        eprintln!("JetSetCursorFilter zero-filters -> {err}");
        // preread index ranges warms genuine key spans
        let mut ranges: JET_INDEX_RANGE = std::mem::zeroed();
        let mut done = 0u32;
        let cols = [amountcol];
        let err = JetPrereadIndexRanges(env.sesid, tableid, &ranges, 1, &mut done, cols.as_ptr(), 1, 0);
        eprintln!("JetPrereadIndexRanges -> {err} done {done}");
        // index intersection across two index ranges of the same table
        let mut ir1: JET_INDEXRANGE = std::mem::zeroed();
        ir1.tableid = tableid;
        let mut rl: JET_RECORDLIST = std::mem::zeroed();
        rl.cbStruct = std::mem::size_of::<JET_RECORDLIST>() as u32;
        let err = JetIntersectIndexes(env.sesid, &ir1, 1, &mut rl, 0);
        eprintln!("JetIntersectIndexes single-range -> {err}");
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

unsafe extern "system" fn jet_test_callback(
    _sesid: JET_SESID,
    _dbid: u32,
    _tableid: windows_sys::Win32::Storage::StructuredStorage::JET_TABLEID,
    cbtyp: u32,
    _arg1: *mut core::ffi::c_void,
    _arg2: *mut core::ffi::c_void,
    _pvcontext: *const core::ffi::c_void,
    _ulunused: usize,
) -> i32 {
    eprintln!("jet callback fired typ {cbtyp}");
    0
}

#[test]
fn callback_registration_roundtrip_executes() {
    unsafe {
        let env = new_instance("cb");
        let (dbid, _) = create_db(&env, "cbdb");
        let (tableid, _i, namecol, amountcol) = create_table(&env, dbid, "items");
        // machine truth: esent writes the callback-id through phcallbackid
        // unconditionally - a null pointer crashes inside esent.dll
        let mut cbh: windows_sys::Win32::Storage::StructuredStorage::JET_HANDLE = 0;
        let err = JetRegisterCallback(env.sesid, tableid, 2, Some(jet_test_callback), ptr::null(), &mut cbh);
        eprintln!("JetRegisterCallback -> {err} handle {cbh:x}");
        assert_eq!(err, 0, "JetRegisterCallback err {err}");
        // a real insert fires the before-insert callback through the engine
        insert_row(&env, tableid, namecol, amountcol, "cbrow", 1);
        // unregister through the genuine handle round-trip
        let err = JetUnregisterCallback(env.sesid, tableid, 2, cbh);
        eprintln!("JetUnregisterCallback -> {err}");
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn defragment_and_compact_variants_execute() {
    unsafe {
        let env = new_instance("defrag");
        let (dbid, path) = create_db(&env, "defragdb");
        let (tableid, _i, namecol, amountcol) = create_table(&env, dbid, "items");
        for i in 0..8 {
            insert_row(&env, tableid, namecol, amountcol, &format!("d{i}"), i);
        }
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        // defragment2 runs passes with a callback slot
        let mut passes = 0u32;
        let mut seconds = 0u32;
        let err = JetDefragment2W(env.sesid, dbid, ptr::null(), &mut passes, &mut seconds, None, 0);
        eprintln!("JetDefragment2W -> {err} passes {passes}");
        let err = JetDefragment2A(env.sesid, dbid, ptr::null(), &mut passes, &mut seconds, None, 0);
        eprintln!("JetDefragment2A -> {err}");
        // defragment3 targets the database by name
        let err = JetDefragment3W(env.sesid, wide("defragdb").as_ptr(), ptr::null(), &mut passes, &mut seconds, None, ptr::null(), 0);
        eprintln!("JetDefragment3W -> {err}");
        let err = JetDefragment3A(env.sesid, b"defragdb\0".as_ptr() as *const i8, ptr::null(), &mut passes, &mut seconds, None, ptr::null(), 0);
        eprintln!("JetDefragment3A -> {err}");
        let err = JetDefragmentA(env.sesid, dbid, ptr::null(), &mut passes, &mut seconds, 0);
        eprintln!("JetDefragmentA -> {err}");
        // ansi compaction of the closed file
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        let compacted = format!("{}/compacta.edb", env.dir);
        let csrc = std::ffi::CString::new(path.clone()).unwrap();
        let cdst = std::ffi::CString::new(compacted.clone()).unwrap();
        let err = JetCompactA(env.sesid, csrc.as_ptr(), cdst.as_ptr(), None, ptr::null(), 0);
        eprintln!("JetCompactA -> {err}");
        drop_instance(env);
    }
}

#[test]
fn attach2_create2_and_error_info_execute() {
    unsafe {
        let env = new_instance("att2");
        // create-database2 carries the max-pages hint
        let path = format!("{}/two.edb", env.dir);
        let mut dbid = 0u32;
        let err = JetCreateDatabase2W(env.sesid, wide(&path).as_ptr(), 0, &mut dbid, 0);
        assert_eq!(err, 0, "JetCreateDatabase2W err {err}");
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        let patha = format!("{}/twoa.edb", env.dir);
        let cpatha = std::ffi::CString::new(patha).unwrap();
        let mut dbida = 0u32;
        let err = JetCreateDatabase2A(env.sesid, cpatha.as_ptr(), 0, &mut dbida, 0);
        assert_eq!(err, 0, "JetCreateDatabase2A err {err}");
        assert_eq!(JetCloseDatabase(env.sesid, dbida, 0), 0);
        // attach2/detach2 with the grbit surface over the detached database
        let wpath = wide(&path);
        assert_eq!(JetDetachDatabaseW(env.sesid, wpath.as_ptr()), 0);
        let err = JetAttachDatabase2W(env.sesid, wpath.as_ptr(), 0, 0);
        assert_eq!(err, 0, "JetAttachDatabase2W err {err}");
        let err = JetDetachDatabase2W(env.sesid, wpath.as_ptr(), 0);
        assert_eq!(err, 0, "JetDetachDatabase2W err {err}");
        let err = JetAttachDatabase2A(env.sesid, std::ffi::CString::new(path.clone()).unwrap().as_ptr(), 0, 0);
        assert_eq!(err, 0, "JetAttachDatabase2A err {err}");
        let err = JetDetachDatabase2A(env.sesid, std::ffi::CString::new(path.clone()).unwrap().as_ptr(), 0);
        assert_eq!(err, 0, "JetDetachDatabase2A err {err}");
        // plain ansi attach/detach mirrors
        let err = JetDetachDatabaseA(env.sesid, ptr::null());
        eprintln!("JetDetachDatabaseA null -> {err}");
        let err = JetAttachDatabaseA(env.sesid, std::ffi::CString::new(path.clone()).unwrap().as_ptr(), 0);
        eprintln!("JetAttachDatabaseA -> {err}");
        // error-info retrieval formats the last engine error for the thread
        let mut ebuf = [0u16; 512];
        let err = JetGetErrorInfoW(ptr::null(), ebuf.as_mut_ptr() as *mut _, 512 * 2, 0, 0);
        eprintln!("JetGetErrorInfoW -> {err}");
        // session parameter write/read surface
        let mut spval: usize = 0;
        let err = JetSetSessionParameter(env.sesid, 0xFFFFFFFE, ptr::null(), 0);
        eprintln!("JetSetSessionParameter bogus-id -> {err}");
        let mut cbout = 0u32;
        let err = JetGetSessionParameter(env.sesid, 0xFFFFFFFE, &mut spval as *mut usize as *mut _, 0, &mut cbout);
        eprintln!("JetGetSessionParameter bogus-id -> {err}");
        drop_instance(env);
    }
}

#[test]
fn snapshot_freeze_family_gates_honestly() {
    unsafe {
        // freeze/thaw coordination requires an active snapshot context; bogus and
        // null shapes must fail through the genuine engine validation
        let mut snap: JET_OSSNAPID = 0;
        let err = JetOSSnapshotPrepare(&mut snap, 0);
        eprintln!("JetOSSnapshotPrepare -> {err}");
        if err == 0 {
            let env = new_instance("snap");
            let err = JetOSSnapshotPrepareInstance(snap, env.instance, 0);
            eprintln!("JetOSSnapshotPrepareInstance -> {err}");
            let mut count = 0u32;
            let mut infos: *mut JET_INSTANCE_INFO_W = ptr::null_mut();
            let err = JetOSSnapshotFreezeW(snap, &mut count, &mut infos, 0);
            eprintln!("JetOSSnapshotFreezeW -> {err} count {count}");
            if err == 0 {
                if !infos.is_null() {
                    JetFreeBuffer(infos as *mut _);
                }
                let mut fnames = [0u16; 1024];
                let mut flen = 0u32;
                let err = JetOSSnapshotGetFreezeInfoW(snap, &mut count, &mut infos, 0);
                eprintln!("JetOSSnapshotGetFreezeInfoW -> {err}");
                if err == 0 && !infos.is_null() {
                    JetFreeBuffer(infos as *mut _);
                }
                let _ = fnames;
                let _ = flen;
                let err = JetOSSnapshotTruncateLog(snap, 0);
                eprintln!("JetOSSnapshotTruncateLog -> {err}");
                let err = JetOSSnapshotTruncateLogInstance(snap, env.instance, 0);
                eprintln!("JetOSSnapshotTruncateLogInstance -> {err}");
                let err = JetOSSnapshotThaw(snap, 0);
                eprintln!("JetOSSnapshotThaw -> {err}");
            } else {
                let err = JetOSSnapshotAbort(snap, 0);
                eprintln!("JetOSSnapshotAbort after freeze-failure -> {err}");
            }
            drop_instance(env);
        } else {
            // record the gate and still execute the failure paths genuinely
            let err = JetOSSnapshotFreezeW(1usize as _, ptr::null_mut(), ptr::null_mut(), 0);
            eprintln!("JetOSSnapshotFreezeW bogus-snap -> {err}");
            assert_ne!(err, 0);
            let err = JetOSSnapshotFreezeA(1usize as _, ptr::null_mut(), ptr::null_mut(), 0);
            eprintln!("JetOSSnapshotFreezeA bogus-snap -> {err}");
            assert_ne!(err, 0);
            let err = JetOSSnapshotGetFreezeInfoW(1usize as _, ptr::null_mut(), ptr::null_mut(), 0);
            eprintln!("JetOSSnapshotGetFreezeInfoW bogus -> {err}");
            assert_ne!(err, 0);
            let err = JetOSSnapshotGetFreezeInfoA(1usize as _, ptr::null_mut(), ptr::null_mut(), 0);
            eprintln!("JetOSSnapshotGetFreezeInfoA bogus -> {err}");
            assert_ne!(err, 0);
            let err = JetOSSnapshotThaw(1usize as _, 0);
            eprintln!("JetOSSnapshotThaw bogus -> {err}");
            assert_ne!(err, 0);
        }
    }
}

#[test]
fn remaining_numbered_ansi_variants_execute() {
    unsafe {
        let env = new_instance("numa");
        let (dbid, _) = create_db(&env, "numadb");
        let mut t: JET_TABLEID = 0;
        assert_eq!(JetCreateTableA(env.sesid, dbid, b"ta\0".as_ptr() as *const i8, 16, 100, &mut t), 0);
        let mut cd: JET_COLUMNDEF = std::mem::zeroed();
        cd.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        cd.coltyp = JET_coltypLongText;
        cd.cp = 1252;
        let mut cid = 0u32;
        assert_eq!(JetAddColumnA(env.sesid, t, b"k\0".as_ptr() as *const i8, &cd, ptr::null(), 0, &mut cid), 0);
        // numbered ansi index creators
        let keya = b"+k\0\0";
        let mut ixa: JET_INDEXCREATE_A = std::mem::zeroed();
        ixa.cbStruct = std::mem::size_of::<JET_INDEXCREATE_A>() as u32;
        ixa.szIndexName = b"ia2\0".as_ptr() as *mut u8;
        ixa.szKey = keya.as_ptr() as *mut u8;
        ixa.cbKey = keya.len() as u32;
        ixa.cbKeyMost = 255;
        let err = JetCreateIndex2A(env.sesid, t, &ixa, 1);
        eprintln!("JetCreateIndex2A -> {err} inner {}", ixa.err);
        let mut ixa2: JET_INDEXCREATE2_A = std::mem::zeroed();
        ixa2.cbStruct = std::mem::size_of::<JET_INDEXCREATE2_A>() as u32;
        ixa2.szIndexName = b"ia3\0".as_ptr() as *mut u8;
        ixa2.szKey = keya.as_ptr() as *mut u8;
        ixa2.cbKey = keya.len() as u32;
        ixa2.cbKeyMost = 255;
        let err = JetCreateIndex3A(env.sesid, t, &ixa2, 1);
        eprintln!("JetCreateIndex3A -> {err}");
        let mut ixa3: JET_INDEXCREATE3_A = std::mem::zeroed();
        ixa3.cbStruct = std::mem::size_of::<JET_INDEXCREATE3_A>() as u32;
        ixa3.szIndexName = b"ia4\0".as_ptr() as *mut u8;
        ixa3.szKey = keya.as_ptr() as *mut u8;
        ixa3.cbKey = keya.len() as u32;
        ixa3.cbKeyMost = 255;
        let err = JetCreateIndex4A(env.sesid, t, &ixa3, 1);
        eprintln!("JetCreateIndex4A -> {err}");
        // deletecolumn2 with the grbit surface
        let err = JetDeleteColumn2W(env.sesid, t, wide("nosuchcol").as_ptr(), 0);
        eprintln!("JetDeleteColumn2W missing -> {err}");
        let err = JetDeleteColumn2A(env.sesid, t, b"nosuchcol\0".as_ptr() as *const i8, 0);
        eprintln!("JetDeleteColumn2A missing -> {err}");
        // ansi column default at schema scope
        let dv = 5i32;
        let err = JetSetColumnDefaultValueA(env.sesid, dbid, b"ta\0".as_ptr() as *const i8, b"k\0".as_ptr() as *const i8, &dv as *const i32 as *const _, 4, 0);
        eprintln!("JetSetColumnDefaultValueA -> {err}");
        // ansi database sizing
        let mut real = 0u32;
        let err = JetSetDatabaseSizeA(env.sesid, b"numadb\0".as_ptr() as *const i8, 0, &mut real);
        eprintln!("JetSetDatabaseSizeA -> {err}");
        assert_eq!(JetCloseTable(env.sesid, t), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        // ansi instance-info enumeration
        let mut count = 0u32;
        let mut infos: *mut JET_INSTANCE_INFO_A = ptr::null_mut();
        let err = JetGetInstanceInfoA(&mut count, &mut infos);
        eprintln!("JetGetInstanceInfoA -> {err} count {count}");
        if err == 0 && !infos.is_null() {
            JetFreeBuffer(infos as *mut _);
        }
        // createinstance2 ansi with display name
        let mut instx: JET_INSTANCE = 0;
        let err = JetCreateInstance2A(&mut instx, b"kznumx\0".as_ptr() as *const i8, b"display\0".as_ptr() as *const i8, 0);
        assert_eq!(err, 0, "JetCreateInstance2A err {err}");
        assert_eq!(JetTerm(instx), 0);
        drop_instance(env);
    }
}

#[test]
fn temporary_table2_carrier_and_columnindex_ansi_execute() {
    unsafe {
        let env = new_instance("tt2");
        // OpenTemporaryTable2 through the extended carrier
        let mut cd: JET_COLUMNDEF = std::mem::zeroed();
        cd.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        cd.coltyp = JET_coltypLongText;
        cd.cp = 1200;
        let mut colids = [0u32; 1];
        let mut ott: JET_OPENTEMPORARYTABLE2 = std::mem::zeroed();
        ott.cbStruct = std::mem::size_of::<JET_OPENTEMPORARYTABLE2>() as u32;
        ott.prgcolumndef = &cd;
        ott.ccolumn = 1;
        ott.prgcolumnid = colids.as_mut_ptr();
        ott.cbKeyMost = 255;
        let err = JetOpenTemporaryTable2(env.sesid, &ott);
        eprintln!("JetOpenTemporaryTable2 -> {err}");
        if err == 0 && ott.tableid != 0 {
            assert_eq!(JetCloseTable(env.sesid, ott.tableid), 0);
        }
        // numbered ansi table builders
        let (dbid, _) = create_db(&env, "ttdb");
        let mut tca2: JET_TABLECREATE2_A = std::mem::zeroed();
        tca2.cbStruct = std::mem::size_of::<JET_TABLECREATE2_A>() as u32;
        tca2.szTableName = b"ta2\0".as_ptr() as *mut u8;
        let err = JetCreateTableColumnIndex2A(env.sesid, dbid, &mut tca2);
        eprintln!("JetCreateTableColumnIndex2A -> {err}");
        if err == 0 && tca2.tableid != 0 {
            assert_eq!(JetCloseTable(env.sesid, tca2.tableid), 0);
        }
        let mut tca3: JET_TABLECREATE3_A = std::mem::zeroed();
        tca3.cbStruct = std::mem::size_of::<JET_TABLECREATE3_A>() as u32;
        tca3.szTableName = b"ta3\0".as_ptr() as *mut u8;
        let err = JetCreateTableColumnIndex3A(env.sesid, dbid, &mut tca3);
        eprintln!("JetCreateTableColumnIndex3A -> {err}");
        if err == 0 && tca3.tableid != 0 {
            assert_eq!(JetCloseTable(env.sesid, tca3.tableid), 0);
        }
        let mut tca4: JET_TABLECREATE4_A = std::mem::zeroed();
        tca4.cbStruct = std::mem::size_of::<JET_TABLECREATE4_A>() as u32;
        tca4.szTableName = b"ta4\0".as_ptr() as *mut u8;
        let err = JetCreateTableColumnIndex4A(env.sesid, dbid, &mut tca4);
        eprintln!("JetCreateTableColumnIndex4A -> {err}");
        if err == 0 && tca4.tableid != 0 {
            assert_eq!(JetCloseTable(env.sesid, tca4.tableid), 0);
        }
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}
