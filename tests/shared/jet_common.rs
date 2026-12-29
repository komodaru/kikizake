pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn tempdir(tag: &str) -> String {
    let mut d = std::env::temp_dir();
    d.push(format!("kzjet-{tag}-{}", std::process::id()));
    let p = d.to_string_lossy().into_owned();
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

struct Instance {
    instance: JET_INSTANCE,
    sesid: JET_SESID,
    dir: String,
}

/// genuinely create a configured esent instance with isolated paths and a session
pub unsafe fn new_instance(tag: &str) -> Instance {
    let dir = tempdir(tag);
    let mut instance: JET_INSTANCE = 0;
    let name = wide(&format!("kz{tag}{}", std::process::id()));
    let err = JetCreateInstanceW(&mut instance, name.as_ptr());
    assert_eq!(err, 0, "JetCreateInstanceW err {err}");
    assert_ne!(instance, 0);
    for (param, leaf) in [
        (JET_paramSystemPath, "system"),
        (JET_paramLogFilePath, "logs"),
        (JET_paramTempPath, "temp"),
    ] {
        // machine truth: esent requires the parameter directories to exist beforehand -
        // a missing leaf fails JetInit with JET_errFileNotFound (-1023)
        std::fs::create_dir_all(format!("{dir}/{leaf}")).unwrap();
        let path = wide(&format!("{dir}/{leaf}/"));
        let err = JetSetSystemParameterW(&mut instance, 0, param, 0, path.as_ptr());
        assert_eq!(err, 0, "JetSetSystemParameterW param {param} err {err}");
    }
    let err = JetSetSystemParameterW(&mut instance, 0, JET_paramMaxSessions, 16, ptr::null());
    assert_eq!(err, 0);
    let err = JetInit(&mut instance);
    assert_eq!(err, 0, "JetInit err {err}");
    let mut sesid: JET_SESID = 0;
    let err = JetBeginSessionW(instance, &mut sesid, ptr::null(), ptr::null());
    assert_eq!(err, 0, "JetBeginSessionW err {err}");
    Instance { instance, sesid, dir }
}

pub unsafe fn drop_instance(env: Instance) {
    let err = JetEndSession(env.sesid, 0);
    assert_eq!(err, 0, "JetEndSession err {err}");
    let err = JetTerm(env.instance);
    assert!(err == 0, "JetTerm err {err}");
    let _ = std::fs::remove_dir_all(&env.dir);
}

pub unsafe fn create_db(env: &Instance, leaf: &str) -> (u32, String) {
    let path = format!("{}/{leaf}.edb", env.dir);
    let wpath = wide(&path);
    let mut dbid = 0u32;
    let err = JetCreateDatabaseW(env.sesid, wpath.as_ptr(), ptr::null(), &mut dbid, 0);
    assert_eq!(err, 0, "JetCreateDatabaseW err {err}");
    assert_ne!(dbid, 0);
    (dbid, path)
}

/// build a genuine one-table schema: autoinc long id + longtext name + long amount,
/// with a primary index over the key text column
pub unsafe fn create_table(env: &Instance, dbid: u32, table: &str) -> (JET_TABLEID, u32, u32, u32) {
    let wtable = wide(table);
    let wid = wide("id");
    let wname = wide("name");
    let wamount = wide("amount");
    let mut cols = [
        JET_COLUMNCREATE_W {
            cbStruct: std::mem::size_of::<JET_COLUMNCREATE_W>() as u32,
            szColumnName: wid.as_ptr() as *mut u16,
            coltyp: JET_coltypLong,
            cbMax: 0,
            grbit: JET_bitColumnAutoincrement,
            pvDefault: ptr::null_mut(),
            cbDefault: 0,
            cp: 0,
            columnid: 0,
            err: 0,
        },
        JET_COLUMNCREATE_W {
            cbStruct: std::mem::size_of::<JET_COLUMNCREATE_W>() as u32,
            szColumnName: wname.as_ptr() as *mut u16,
            coltyp: JET_coltypLongText,
            cbMax: 0,
            grbit: 0,
            pvDefault: ptr::null_mut(),
            cbDefault: 0,
            cp: 1200,
            columnid: 0,
            err: 0,
        },
        JET_COLUMNCREATE_W {
            cbStruct: std::mem::size_of::<JET_COLUMNCREATE_W>() as u32,
            szColumnName: wamount.as_ptr() as *mut u16,
            coltyp: JET_coltypLong,
            cbMax: 0,
            grbit: 0,
            pvDefault: ptr::null_mut(),
            cbDefault: 0,
            cp: 0,
            columnid: 0,
            err: 0,
        },
    ];
    let widx = wide("primary");
    let wkey = wide("+name\0\0");
    let mut index = JET_INDEXCREATE_W {
        cbStruct: std::mem::size_of::<JET_INDEXCREATE_W>() as u32,
        szIndexName: widx.as_ptr() as *mut u16,
        szKey: wkey.as_ptr() as *mut u16,
        // machine truth: cbKey counts bytes through the embedded double-null only -
        // including the outer terminator fails with JET_errIndexInvalidDef (-1406)
        cbKey: ((wkey.len() - 1) * 2) as u32,
        grbit: 0,
        ulDensity: 0,
        Anonymous1: std::mem::zeroed(),
        Anonymous2: std::mem::zeroed(),
        rgconditionalcolumn: ptr::null_mut(),
        cConditionalColumn: 0,
        err: 0,
        cbKeyMost: 255,
    };
    let mut tableid: JET_TABLEID = 0;
    let mut tc = JET_TABLECREATE_W {
        cbStruct: std::mem::size_of::<JET_TABLECREATE_W>() as u32,
        szTableName: wtable.as_ptr() as *mut u16,
        szTemplateTableName: ptr::null_mut(),
        ulPages: 0,
        ulDensity: 0,
        rgcolumncreate: cols.as_mut_ptr(),
        cColumns: 3,
        rgindexcreate: &mut index,
        cIndexes: 1,
        grbit: 0,
        tableid: 0,
        cCreated: 0,
    };
    let err = JetCreateTableColumnIndexW(env.sesid, dbid, &mut tc);
    assert_eq!(err, 0, "JetCreateTableColumnIndexW err {err}");
    assert_ne!(tc.tableid, 0, "schema creation must leave an open table");
    assert!(cols.iter().all(|c| c.err == 0), "column errors {:?}", cols.iter().map(|c| c.err).collect::<Vec<_>>());
    assert!(index.err == 0, "index err {}", index.err);
    tableid = tc.tableid;
    // machine truth: a fresh table cursor has no current index - key operations fail
    // with JET_errNoCurrentIndex (-1515) until the index is explicitly selected
    let wprimary = wide("primary");
    let err = JetSetCurrentIndexW(env.sesid, tableid, wprimary.as_ptr());
    assert_eq!(err, 0, "JetSetCurrentIndexW err {err}");
    (tableid, cols[0].columnid, cols[1].columnid, cols[2].columnid)
}

pub unsafe fn insert_row(env: &Instance, tableid: JET_TABLEID, namecol: u32, amountcol: u32, name: &str, amount: i32) {
    // machine truth: esent rejects updates outside a transaction with
    // JET_errNotInTransaction (-1054) - callers may nest this inside an outer tx
    assert_eq!(JetBeginTransaction(env.sesid), 0);
    let err = JetPrepareUpdate(env.sesid, tableid, JET_prepInsert);
    assert_eq!(err, 0, "JetPrepareUpdate err {err}");
    let wname = wide(name);
    let err = JetSetColumn(
        env.sesid,
        tableid,
        namecol,
        wname.as_ptr() as *const core::ffi::c_void,
        ((wname.len() - 1) * 2) as u32,
        0,
        ptr::null(),
    );
    assert_eq!(err, 0, "JetSetColumn text err {err}");
    let err = JetSetColumn(
        env.sesid,
        tableid,
        amountcol,
        &amount as *const i32 as *const core::ffi::c_void,
        4,
        0,
        ptr::null(),
    );
    assert_eq!(err, 0, "JetSetColumn long err {err}");
    let err = JetUpdate(env.sesid, tableid, ptr::null_mut(), 0, ptr::null_mut());
    assert_eq!(err, 0, "JetUpdate err {err}");
    assert_eq!(JetCommitTransaction(env.sesid, 0), 0);
}


/// esent backup sequences are process-wide singletons - parallel tests in the same
/// binary must serialize their backup operations through this shared lock
pub fn backup_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
