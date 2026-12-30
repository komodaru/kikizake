#![cfg(windows)]
//! Genuine execution of ESENT backup and maintenance APIs: streaming external
//! backup over a live instance, one-shot instance backup, compaction and the
//! snapshot coordinate surface - all inside per-test temporary instances.

#![allow(non_snake_case)]

use std::ptr;
use windows_sys::Win32::Storage::Jet::*;
use windows_sys::Win32::Storage::StructuredStorage::JET_TABLEID;

include!("shared/jet_common.rs");

#[test]
fn streaming_external_backup_executes() {
    unsafe {
        let env = new_instance("bkup");
        let (dbid, path) = create_db(&env, "backupdb");
        // populate one row so the database is non-trivial
        let (tableid, _i, namecol, amountcol) = create_table(&env, dbid, "items");
        insert_row(&env, tableid, namecol, amountcol, "backup", 1);
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);

        // begin the external backup sequence on this instance
        let err = JetBeginExternalBackupInstance(env.instance, 0);
        assert_eq!(err, 0, "JetBeginExternalBackupInstance err {err}");
        // enumerate the attached databases through the backup info surface
        let mut names = [0u16; 1024];
        let mut actual = 0u32;
        let err = JetGetAttachInfoInstanceW(env.instance, names.as_mut_ptr(), 1024 * 2, &mut actual);
        eprintln!("JetGetAttachInfoInstanceW -> {err} bytes {actual}");
        // machine truth candidate: the backup channel validates the file identity
        // against the attach table - use the canonical name the engine reports
        let nul = names.iter().position(|&c| c == 0).unwrap_or(1024);
        let canonical = String::from_utf16_lossy(&names[..nul]);
        eprintln!("canonical attached name: {canonical}");
        let _ = &path;
        let wpath = wide(&canonical);
        let mut hf: windows_sys::Win32::Storage::StructuredStorage::JET_HANDLE = 0;
        let mut sizelo = 0u32;
        let mut sizehi = 0u32;
        let err = JetOpenFileInstanceW(env.instance, wpath.as_ptr(), &mut hf, &mut sizelo, &mut sizehi);
        assert_eq!(err, 0, "JetOpenFileInstanceW err {err}");
        // machine truth: backup file handles are small integers starting at zero
        assert!(sizelo > 0, "backup file size must be nonzero");
        eprintln!("backup stream file size: {sizelo} (hi {sizehi})");
        // machine truth: the backup channel uses direct I/O - the read buffer must be
        // page-aligned or the call fails with InvalidParameter (-1003)
        let mut total = 0u64;
        let raw = windows_sys::Win32::System::Memory::VirtualAlloc(
            ptr::null_mut(), 65536,
            windows_sys::Win32::System::Memory::MEM_COMMIT | windows_sys::Win32::System::Memory::MEM_RESERVE,
            windows_sys::Win32::System::Memory::PAGE_READWRITE,
        );
        assert!(!raw.is_null(), "VirtualAlloc must succeed");
        loop {
            let mut got = 0u32;
            let err = JetReadFileInstance(env.instance, hf, raw as *mut _, 65536, &mut got);
            assert_eq!(err, 0, "JetReadFileInstance err {err}");
            total += got as u64;
            if got == 0 {
                break;
            }
        }
        windows_sys::Win32::System::Memory::VirtualFree(raw, 0, windows_sys::Win32::System::Memory::MEM_RELEASE);
        assert!(total >= sizelo as u64, "streamed bytes must cover the file, got {total}");
        eprintln!("streamed {total} bytes through the backup channel");
        let err = JetCloseFileInstance(env.instance, hf);
        assert_eq!(err, 0, "JetCloseFileInstance err {err}");
        // now the log enumeration is legal - the database files are fully streamed
        let mut logs = [0u16; 1024];
        let mut loglen = 0u32;
        let err = JetGetLogInfoInstanceW(env.instance, logs.as_mut_ptr(), 1024 * 2, &mut loglen);
        eprintln!("JetGetLogInfoInstanceW -> {err} bytes {loglen}");
        // truncate-log info enumerates what could be dropped
        let mut tlogs = [0u16; 1024];
        let mut tlen = 0u32;
        let err = JetGetTruncateLogInfoInstanceW(env.instance, tlogs.as_mut_ptr(), 1024 * 2, &mut tlen);
        eprintln!("JetGetTruncateLogInfoInstanceW -> {err} bytes {tlen}");
        // machine truth: the 2-variant REQUIRES an explicit end-mode bit - grbit zero
        // is InvalidParameter here; bit 1 (EndNormal) completes the sequence genuinely
        let err = JetEndExternalBackupInstance2(env.instance, 1);
        assert_eq!(err, 0, "JetEndExternalBackupInstance2 err {err}");
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn one_shot_backup_and_compact_execute() {
    unsafe {
        let _backup_guard = backup_lock();
        let env = new_instance("1shot");
        let (dbid, path) = create_db(&env, "maindb");
        let (tableid, _i, namecol, amountcol) = create_table(&env, dbid, "items");
        for i in 0..20 {
            insert_row(&env, tableid, namecol, amountcol, &format!("row{i:02}"), i);
        }
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        // one-shot instance backup into a fresh directory
        let bdir = format!("{}/backupout", env.dir);
        std::fs::create_dir_all(&bdir).unwrap();
        let err = JetBackupInstanceW(env.instance, wide(&bdir).as_ptr(), 0, None);
        eprintln!("JetBackupInstanceW -> {err}");
        if err == 0 {
            let backed = std::path::Path::new(&bdir).join("maindb.edb").exists()
                || std::fs::read_dir(&bdir).map(|mut d| d.next().is_some()).unwrap_or(false);
            assert!(backed, "backup must produce output in {bdir}");
            eprintln!("backup output present in {bdir}");
        }
        // ansi mirror on the same instance
        let bdir2 = format!("{}/backupout2", env.dir);
        std::fs::create_dir_all(&bdir2).unwrap();
        let cbd2 = std::ffi::CString::new(bdir2.clone()).unwrap();
        let err = JetBackupInstanceA(env.instance, cbd2.as_ptr(), 0, None);
        eprintln!("JetBackupInstanceA -> {err}");
        // compact the closed database file into a new copy - offline compaction
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        let compacted = format!("{}/compacted.edb", env.dir);
        let err = JetCompactW(env.sesid, wide(&path).as_ptr(), wide(&compacted).as_ptr(), None, ptr::null(), 0);
        eprintln!("JetCompactW -> {err}");
        if err == 0 {
            let orig = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            let comp = std::fs::metadata(&compacted).map(|m| m.len()).unwrap_or(0);
            eprintln!("compact: {orig} -> {comp} bytes");
            assert!(comp > 0, "compacted database must exist");
        }
        // online defragmentation pass executes against the open instance
        let mut dbid2 = 0u32;
        assert_eq!(JetOpenDatabaseW(env.sesid, wide(&path).as_ptr(), ptr::null(), &mut dbid2, 0), 0);
        let mut passes = 0u32;
        let mut seconds = 0u32;
        let err = JetDefragmentW(env.sesid, dbid2, ptr::null(), &mut passes, &mut seconds, 0);
        eprintln!("JetDefragmentW -> {err} passes {passes}");
        assert_eq!(JetCloseDatabase(env.sesid, dbid2, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn snapshot_surface_gates_honestly() {
    unsafe {
        // snapshot coordination needs vss integration; on a plain user process the
        // prepare call gates with a genuine error - execute it and record the boundary
        let mut snap: JET_OSSNAPID = 0;
        let err = JetOSSnapshotPrepare(&mut snap, 0);
        eprintln!("JetOSSnapshotPrepare -> {err}");
        if err == 0 {
            let err = JetOSSnapshotEnd(snap, 0);
            eprintln!("JetOSSnapshotEnd -> {err}");
        }
        // abort/end/thaw on a bogus snapshot id must fail without crashing
        let err = JetOSSnapshotAbort(1usize as _, 0);
        eprintln!("JetOSSnapshotAbort bogus -> {err}");
        assert_ne!(err, 0, "bogus snapshot must honestly fail");
    }
}
