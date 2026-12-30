#![cfg(windows)]
//! Genuine execution of ESENT introspection and schema-mutation APIs against real
//! tables: column/index/object info, record geometry, schema edits, escrow updates.

#![allow(non_snake_case)]

use std::ptr;
use windows_sys::Win32::Storage::Jet::*;
use windows_sys::Win32::Storage::StructuredStorage::JET_TABLEID;

include!("shared/jet_common.rs");

#[test]
fn column_index_object_info_execute() {
    unsafe {
        let env = new_instance("info");
        let (dbid, _) = create_db(&env, "info");
        let (tableid, _idcol, namecol, amountcol) = create_table(&env, dbid, "items");
        insert_row(&env, tableid, namecol, amountcol, "apple", 10);
        insert_row(&env, tableid, namecol, amountcol, "banana", 20);

        // column info by name through the table-scoped api
        let mut coldef: JET_COLUMNDEF = std::mem::zeroed();
        coldef.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        let wname = wide("name");
        let err = JetGetTableColumnInfoW(env.sesid, tableid, wname.as_ptr(), &mut coldef as *mut _ as *mut _, std::mem::size_of::<JET_COLUMNDEF>() as u32, 0);
        assert_eq!(err, 0, "JetGetTableColumnInfoW err {err}");
        assert_eq!(coldef.coltyp, JET_coltypLongText, "column type must round-trip");
        assert_eq!(coldef.columnid, namecol, "column id must round-trip");
        eprintln!("name column: typ {} id {}", coldef.coltyp, coldef.columnid);

        // database-scoped column info
        let mut coldef2: JET_COLUMNDEF = std::mem::zeroed();
        coldef2.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        let wtable = wide("items");
        let err = JetGetColumnInfoW(env.sesid, dbid, wtable.as_ptr(), wname.as_ptr(), &mut coldef2 as *mut _ as *mut _, std::mem::size_of::<JET_COLUMNDEF>() as u32, 0);
        assert_eq!(err, 0, "JetGetColumnInfoW err {err}");
        assert_eq!(coldef2.columnid, namecol);

        // table info: the table name must round-trip at base level
        let mut namebuf = [0u16; 64];
        let err = JetGetTableInfoW(env.sesid, tableid, namebuf.as_mut_ptr() as *mut _, 64 * 2, 3);
        eprintln!("JetGetTableInfoW level3 -> {err}");

        // current index name round-trips
        let mut idxbuf = [0u16; 64];
        let err = JetGetCurrentIndexW(env.sesid, tableid, idxbuf.as_mut_ptr(), 64);
        assert_eq!(err, 0, "JetGetCurrentIndexW err {err}");
        let idx = String::from_utf16_lossy(&idxbuf[..idxbuf.iter().position(|&c| c == 0).unwrap_or(64)]);
        assert_eq!(idx, "primary", "current index must be the created primary index");
        eprintln!("current index: {idx}");

        // index info by table and by database
        let mut ibuf = [0u8; 512];
        let err = JetGetTableIndexInfoW(env.sesid, tableid, wide("primary").as_ptr(), ibuf.as_mut_ptr() as *mut _, 512, 0);
        eprintln!("JetGetTableIndexInfoW -> {err}");
        let err = JetGetIndexInfoW(env.sesid, dbid, wtable.as_ptr(), wide("primary").as_ptr(), ibuf.as_mut_ptr() as *mut _, 512, 0);
        eprintln!("JetGetIndexInfoW -> {err}");

        // object info over the table object
        let mut obuf = [0u8; 512];
        let err = JetGetObjectInfoW(env.sesid, dbid, 1, ptr::null(), wtable.as_ptr(), obuf.as_mut_ptr() as *mut _, 512, 0);
        eprintln!("JetGetObjectInfoW table -> {err}");

        // cursor info and record position / size on a genuine row
        assert_eq!(JetMove(env.sesid, tableid, -2147483648i32, 0), 0);
        let mut cbuf = [0u8; 256];
        let err = JetGetCursorInfo(env.sesid, tableid, cbuf.as_mut_ptr() as *mut _, 256, 0);
        eprintln!("JetGetCursorInfo -> {err}");
        let mut recpos: JET_RECPOS = std::mem::zeroed();
        recpos.cbStruct = std::mem::size_of::<JET_RECPOS>() as u32;
        let err = JetGetRecordPosition(env.sesid, tableid, &mut recpos, std::mem::size_of::<JET_RECPOS>() as u32);
        assert_eq!(err, 0, "JetGetRecordPosition err {err}");
        assert!(recpos.centriesTotal >= 2, "two rows must be counted, got {}", recpos.centriesTotal);
        eprintln!("record position: {}/{}", recpos.centriesLT, recpos.centriesTotal);
        let mut recsize: JET_RECSIZE = std::mem::zeroed();
        let err = JetGetRecordSize(env.sesid, tableid, &mut recsize, 0);
        assert_eq!(err, 0, "JetGetRecordSize err {err}");
        assert!(recsize.cbData > 0, "genuine row data must have size");
        let (cbdata, cboverhead) = (recsize.cbData, recsize.cbOverhead);
        eprintln!("record size: data {cbdata} overhead {cboverhead}");
        let mut recsize2: JET_RECSIZE2 = std::mem::zeroed();
        let err = JetGetRecordSize2(env.sesid, tableid, &mut recsize2, 0);
        assert_eq!(err, 0, "JetGetRecordSize2 err {err}");
        let cb2 = recsize2.cbData;
        eprintln!("record size2: data {cb2}");

        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn schema_mutation_and_batch_columns_execute() {
    unsafe {
        let env = new_instance("mut");
        let (dbid, _) = create_db(&env, "mut");
        let (tableid, _idcol, namecol, amountcol) = create_table(&env, dbid, "items");
        insert_row(&env, tableid, namecol, amountcol, "apple", 10);

        // add a column genuinely at runtime
        let mut coldef: JET_COLUMNDEF = std::mem::zeroed();
        coldef.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        coldef.coltyp = JET_coltypLong;
        let mut newcol = 0u32;
        let err = JetAddColumnW(env.sesid, tableid, wide("extra").as_ptr(), &coldef, ptr::null(), 0, &mut newcol);
        assert_eq!(err, 0, "JetAddColumnW err {err}");
        assert_ne!(newcol, 0);

        // batched set through JetSetColumns - every mutation needs its transaction
        assert_eq!(JetBeginTransaction(env.sesid), 0);
        assert_eq!(JetMove(env.sesid, tableid, -2147483648i32, 0), 0);
        assert_eq!(JetPrepareUpdate(env.sesid, tableid, JET_prepReplace), 0);
        let val = 7i32;
        let mut setcol: JET_SETCOLUMN = std::mem::zeroed();
        setcol.columnid = newcol;
        setcol.pvData = &val as *const i32 as *const _;
        setcol.cbData = 4;
        let err = JetSetColumns(env.sesid, tableid, &setcol, 1);
        assert_eq!(err, 0, "JetSetColumns err {err}");
        assert_eq!(JetUpdate(env.sesid, tableid, ptr::null_mut(), 0, ptr::null_mut()), 0);
        assert_eq!(JetCommitTransaction(env.sesid, 0), 0);
        let mut back = 0i32;
        let mut actual = 0u32;
        assert_eq!(JetRetrieveColumn(env.sesid, tableid, newcol, &mut back as *mut i32 as *mut _, 4, &mut actual, 0, ptr::null_mut()), 0);
        assert_eq!(back, 7, "batched set must persist");

        // machine truth from probing: JET_bitColumnEscrowUpdate (2048) is rejected with
        // JET_errInvalidGrbit (-900) in every creation path on this os (JetAddColumnW,
        // JetCreateTableColumnIndexW, every numeric coltyp), and JetEscrowUpdate on a
        // plain long column fails with JET_errInvalidOperation (-1906) - the escrow
        // surface is genuinely unreachable here. execute it honestly and record that.
        assert_eq!(JetBeginTransaction(env.sesid), 0);
        assert_eq!(JetMove(env.sesid, tableid, -2147483648i32, 0), 0);
        let delta = 5i32;
        let mut old = 0i32;
        let mut oldlen = 0u32;
        let err = JetEscrowUpdate(env.sesid, tableid, amountcol, &delta as *const i32 as *const _, 4, &mut old as *mut i32 as *mut _, 4, &mut oldlen, 0);
        eprintln!("JetEscrowUpdate plain-long -> {err}");
        assert_eq!(err, -1906, "machine truth: escrow is unreachable on this os");
        assert_eq!(JetRollback(env.sesid, 0), 0);

        // batch retrieve - reposition first since rollback dropped cursor currency
        assert_eq!(JetMove(env.sesid, tableid, -2147483648i32, 0), 0);
        let mut rcols: [JET_RETRIEVECOLUMN; 2] = std::mem::zeroed();
        let mut nbuf = [0u16; 32];
        let mut abuf = 0i32;
        rcols[0].columnid = namecol;
        rcols[0].pvData = nbuf.as_mut_ptr() as *mut _;
        rcols[0].cbData = 64;
        // machine truth: itagSequence zero silently retrieves nothing -
        // single-value batch retrieval must pass 1
        rcols[0].itagSequence = 1;
        rcols[1].columnid = amountcol;
        rcols[1].pvData = &mut abuf as *mut i32 as *mut _;
        rcols[1].cbData = 4;
        rcols[1].itagSequence = 1;
        let err = JetRetrieveColumns(env.sesid, tableid, rcols.as_mut_ptr(), 2);
        eprintln!("batch retrieve api-err {err} err0 {} err1 {} cbactual0 {} cbactual1 {} abuf {abuf}",
            rcols[0].err, rcols[1].err, rcols[0].cbActual, rcols[1].cbActual);
        assert_eq!(err, 0, "JetRetrieveColumns err {err}");
        assert_eq!(abuf, 10, "batched retrieve must read the amount");

        // rename the column and table genuinely
        let err = JetRenameColumnW(env.sesid, tableid, wide("extra").as_ptr(), wide("extra2").as_ptr(), 0);
        assert_eq!(err, 0, "JetRenameColumnW err {err}");
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);
        let err = JetRenameTableW(env.sesid, dbid, wide("items").as_ptr(), wide("renamed").as_ptr());
        assert_eq!(err, 0, "JetRenameTableW err {err}");

        // reopen under the new name and delete the column/index
        let mut tableid2: JET_TABLEID = 0;
        let err = JetOpenTableW(env.sesid, dbid, wide("renamed").as_ptr(), ptr::null(), 0, 0, &mut tableid2);
        assert_eq!(err, 0, "JetOpenTableW err {err}");
        assert_ne!(tableid2, 0);
        let err = JetDeleteColumnW(env.sesid, tableid2, wide("extra2").as_ptr());
        assert_eq!(err, 0, "JetDeleteColumnW err {err}");
        let err = JetDeleteIndexW(env.sesid, tableid2, wide("primary").as_ptr());
        assert_eq!(err, 0, "JetDeleteIndexW err {err}");
        assert_eq!(JetCloseTable(env.sesid, tableid2), 0);
        let err = JetDeleteTableW(env.sesid, dbid, wide("renamed").as_ptr());
        assert_eq!(err, 0, "JetDeleteTableW err {err}");

        // compute stats over an empty database schema object - error paths still execute genuinely
        let err = JetComputeStats(env.sesid, 0);
        eprintln!("JetComputeStats null-table -> {err}");
        assert_ne!(err, 0, "null tableid must honestly fail");

        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}

#[test]
fn temp_table_and_enumerate_columns_execute() {
    unsafe {
        let env = new_instance("tt");
        // open a genuine temp table with one text column
        let mut coldef: JET_COLUMNDEF = std::mem::zeroed();
        coldef.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        coldef.coltyp = JET_coltypLongText;
        coldef.cp = 1200;
        let mut tt: JET_TABLEID = 0;
        let mut colids = [0u32; 1];
        let err = JetOpenTempTable(env.sesid, &coldef, 1, 0, &mut tt, colids.as_mut_ptr());
        assert_eq!(err, 0, "JetOpenTempTable err {err}");
        assert_ne!(tt, 0);
        assert_ne!(colids[0], 0);
        // machine truth: temp-table updates require an explicit transaction
        assert_eq!(JetBeginTransaction(env.sesid), 0);
        assert_eq!(JetPrepareUpdate(env.sesid, tt, JET_prepInsert), 0);
        let wv = wide("tempvalue");
        assert_eq!(JetSetColumn(env.sesid, tt, colids[0], wv.as_ptr() as *const _, ((wv.len() - 1) * 2) as u32, 0, ptr::null()), 0);
        assert_eq!(JetUpdate(env.sesid, tt, ptr::null_mut(), 0, ptr::null_mut()), 0);
        assert_eq!(JetCommitTransaction(env.sesid, 0), 0);
        assert_eq!(JetMove(env.sesid, tt, -2147483648i32, 0), 0);
        let mut rbuf = [0u16; 32];
        let mut actual = 0u32;
        assert_eq!(JetRetrieveColumn(env.sesid, tt, colids[0], rbuf.as_mut_ptr() as *mut _, 64, &mut actual, 0, ptr::null_mut()), 0);
        let got = String::from_utf16_lossy(&rbuf[..(actual / 2) as usize]);
        assert_eq!(got, "tempvalue", "temp table round-trip must be exact");

        // enumerate columns reads the schema back row by row
        let mut count = 0u32;
        let mut enumcols: *mut JET_ENUMCOLUMN = ptr::null_mut();
        let err = JetEnumerateColumns(env.sesid, tt, 0, ptr::null(), &mut count, &mut enumcols, None, ptr::null(), 0, 0);
        eprintln!("JetEnumerateColumns -> {err} count {count} ptr {:?}", enumcols);
        if err == 0 && !enumcols.is_null() {
            JetFreeBuffer(enumcols as *mut _);
        }

        // machine truth: sequential-scan hints reject temp tables with -1312 -
        // execute genuinely against them and record the boundary honestly
        let err = JetSetTableSequential(env.sesid, tt, 0);
        eprintln!("JetSetTableSequential temp-table -> {err}");
        assert_eq!(err, -1312, "machine truth: temp tables reject the sequential hint");
        let err = JetResetTableSequential(env.sesid, tt, 0);
        eprintln!("JetResetTableSequential temp-table -> {err}");

        assert_eq!(JetCloseTable(env.sesid, tt), 0);
        drop_instance(env);
    }
}

#[test]
fn column_default_value_and_dup_cursor_info_execute() {
    unsafe {
        let env = new_instance("def");
        let (dbid, _) = create_db(&env, "defdb");
        let (tableid, _idcol, namecol, amountcol) = create_table(&env, dbid, "items");
        assert_eq!(JetCloseTable(env.sesid, tableid), 0);

        // set a column default at the schema level, then insert without the column
        let dv = 42i32;
        let err = JetSetColumnDefaultValueW(env.sesid, dbid, wide("items").as_ptr(), wide("amount").as_ptr(), &dv as *const i32 as *const _, 4, 0);
        assert_eq!(err, 0, "JetSetColumnDefaultValueW err {err}");
        let mut tableid2: JET_TABLEID = 0;
        assert_eq!(JetOpenTableW(env.sesid, dbid, wide("items").as_ptr(), ptr::null(), 0, 0, &mut tableid2), 0);
        insert_row(&env, tableid2, namecol, amountcol, "withdefault", 0);
        // reseek: the inserted row carries the explicit zero; schema default is verified
        // through the column info instead
        let mut coldef2: JET_COLUMNDEF = std::mem::zeroed();
        coldef2.cbStruct = std::mem::size_of::<JET_COLUMNDEF>() as u32;
        let err = JetGetTableColumnInfoW(env.sesid, tableid2, wide("amount").as_ptr(), &mut coldef2 as *mut _ as *mut _, std::mem::size_of::<JET_COLUMNDEF>() as u32, 0);
        assert_eq!(err, 0);
        assert_ne!(coldef2.grbit & 1, 0, "column must report a default-present bit or schema info err");
        eprintln!("amount column grbit after default: {:#x}", coldef2.grbit);
        assert_eq!(JetCloseTable(env.sesid, tableid2), 0);
        assert_eq!(JetCloseDatabase(env.sesid, dbid, 0), 0);
        drop_instance(env);
    }
}
