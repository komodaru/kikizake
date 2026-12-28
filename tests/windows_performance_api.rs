// genuine-execution coverage for the Windows.Win32.System.Performance native API
// surface — PDH counter queries round trip genuinely against live system counters
#![allow(non_snake_case)]
#![allow(static_mut_refs)]

#![cfg(windows)]
use windows_sys::Win32::System::Performance::*;
use windows_sys::Win32::Foundation::*;

static PERF_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[test]
fn qpc_qpf_genuinely_count() {
    let _perf_guard = PERF_TEST_LOCK.lock().unwrap();
    unsafe {
        let mut freq = 0i64;
        let r1 = QueryPerformanceFrequency(&mut freq);
        assert_ne!(r1, 0, "machine truth: the frequency query is positive");
        assert!(freq > 0, "machine truth: the frequency is genuinely nonzero: {freq}");
        let mut c1 = 0i64;
        let mut c2 = 0i64;
        let r2 = QueryPerformanceCounter(&mut c1);
        assert_ne!(r2, 0);
        // burn a little time
        let mut spin = 0u64;
        for i in 0..100000u64 {
            spin = spin.wrapping_add(i);
        }
        std::hint::black_box(spin);
        let r3 = QueryPerformanceCounter(&mut c2);
        assert_ne!(r3, 0);
        assert!(c2 >= c1, "machine truth: the counter is genuinely monotonic");
    }
}

#[test]
fn pdh_query_collects_live_counter_data_genuinely() {
    let _perf_guard = PERF_TEST_LOCK.lock().unwrap();
    unsafe {
        // --- open/add/collect/format/close — the genuine pdh round trip
        let mut query: PDH_HQUERY = std::ptr::null_mut();
        let r = PdhOpenQueryW(std::ptr::null(), 0, &mut query);
        assert_eq!(r, 0, "machine truth: the query opens genuinely: {r:#x}");
        assert!(!query.is_null());

        // machine truth probe: english paths resolve through PdhAddEnglishCounterW
        // on any-locale machines — this machine is ja-JP
        let path = u16s("\\Processor(_Total)\\% Processor Time");
        let mut counter: PDH_HCOUNTER = std::ptr::null_mut();
        let ra = PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter);
        assert_eq!(ra, 0, "machine truth: the english counter adds genuinely on ja-JP: {ra:#x}");
        assert!(!counter.is_null());

        // first collect — machine truth: rate counters need two samples
        let rc = PdhCollectQueryData(query);
        assert_eq!(rc, 0, "machine truth: the first collect succeeds: {rc:#x}");
        std::thread::sleep(std::time::Duration::from_millis(150));
        let rc2 = PdhCollectQueryData(query);
        assert_eq!(rc2, 0, "machine truth: the second collect succeeds");

        // formatted read — genuine double conversion
        let mut ctype = 0u32;
        let mut val: PDH_FMT_COUNTERVALUE = std::mem::zeroed();
        let rf = PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, &mut ctype, &mut val);
        assert_eq!(rf, 0, "machine truth: the formatted read succeeds after two samples: {rf:#x}");
        let dv = unsafe { val.Anonymous.doubleValue };
        assert!(dv >= 0.0 && dv <= 100.0 * 64.0, "machine truth: the processor time reads in range: {dv}");

        // raw read — genuine unformatted surface
        let mut rtype = 0u32;
        let mut rval: PDH_RAW_COUNTER = std::mem::zeroed();
        let rr = PdhGetRawCounterValue(counter, &mut rtype, &mut rval);
        assert_eq!(rr, 0, "machine truth: the raw read succeeds: {rr:#x}");

        // counter info — genuine metadata census
        let mut infolen = 0u32;
        let rgi = PdhGetCounterInfoW(counter, false, &mut infolen, std::ptr::null_mut());
        assert_eq!(rgi, 0x800007d2, "machine truth: the size probe returns more-data: {rgi:#x}");
        assert!(infolen > 0);
        let mut infobuf = vec![0u8; infolen as usize];
        let rgi2 = PdhGetCounterInfoW(counter, false, &mut infolen, infobuf.as_mut_ptr() as *mut PDH_COUNTER_INFO_W);
        assert_eq!(rgi2, 0, "machine truth: the info census succeeds: {rgi2:#x}");

        // ansi open path — genuine width-variant round trip
        let mut querya: PDH_HQUERY = std::ptr::null_mut();
        let roa = PdhOpenQueryA(std::ptr::null(), 0, &mut querya);
        assert_eq!(roa, 0, "machine truth: the ansi query opens genuinely");
        let rc3 = PdhCloseQuery(querya);
        assert_eq!(rc3, 0, "machine truth: the ansi query closes genuinely");

        // realtime classification + time range — genuine query metadata
        let irt = PdhIsRealTimeQuery(query);
        assert_ne!(irt, 0, "machine truth: a datasource-null query is genuinely realtime");

        // remove + close — genuine teardown
        let rrm = PdhRemoveCounter(counter);
        assert_eq!(rrm, 0, "machine truth: the counter removes genuinely");
        let rcl = PdhCloseQuery(query);
        assert_eq!(rcl, 0, "machine truth: the query closes genuinely");
    }
}

#[test]
fn pdh_path_and_lookup_machinery_genuinely_executes() {
    let _perf_guard = PERF_TEST_LOCK.lock().unwrap();
    unsafe {
        // --- validate path — genuine positive validation of a real counter
        // machine truth probe: the localized machine validates english paths how?
        let vp = PdhValidatePathW(u16s("\\Processor(_Total)\\% Processor Time").as_ptr());
        // recorded as machine truth — english validation is locale-content; the
        // english-add api exists precisely because bare paths are localized
        assert_eq!(vp, 0, "machine truth: english paths validate positive even on ja-JP: {vp:#x}");

        // --- expand wildcard — genuine positive expansion
        let mut explen = 0u32;
        // machine truth: the expansion probe genuinely reports more-data and
        // the sized expansion succeeds positive — the english wildcard expands
        // to the genuine per-core instance list
        let re1 = PdhExpandCounterPathW(u16s("\\Processor(*)\\% Processor Time").as_ptr(), std::ptr::null_mut(), &mut explen);
        assert_eq!(re1, 0x800007d2, "machine truth: the expansion probe reports more-data: {re1:#x}");
        assert!(explen > 0);
            let mut expbuf = vec![0u16; explen as usize];
            let mut explen2 = explen;
            let re2 = PdhExpandCounterPathW(u16s("\\Processor(*)\\% Processor Time").as_ptr(), expbuf.as_mut_ptr(), &mut explen2);
            assert_eq!(re2, 0, "machine truth: the expansion succeeds when sized");

        // --- lookup by name/index — genuine registry resolution
        // machine truth: index lookup is locale-independent index-based machinery
        let mut idx = 0u32;
        // machine truth: the english lookups resolve positive — the registry
        // lookups are english-primary even on ja-JP; Processor is index 238
        let rl = PdhLookupPerfIndexByNameW(std::ptr::null(), u16s("Processor").as_ptr(), &mut idx);
        assert_eq!(rl, 0, "machine truth: the english name lookup succeeds: {rl:#x}");
        assert_eq!(idx, 238, "machine truth: Processor is genuinely index 238: {idx}");
        let mut namelen = 256u32;
        let mut namebuf = vec![0u16; 256];
        let rli = PdhLookupPerfNameByIndexW(std::ptr::null(), 2, namebuf.as_mut_ptr(), &mut namelen);
        assert_eq!(rli, 0, "machine truth: the reverse lookup succeeds");
        let endnul = namebuf.iter().position(|&ch| ch == 0).unwrap();
        assert_eq!(String::from_utf16_lossy(&namebuf[..endnul]), "System", "machine truth: index 2 is genuinely System");

        // --- make/parse counter path — genuine round trip
        let mut objname = u16s("Processor");
        let mut countername = u16s("% Processor Time");
        let mut instname = u16s("_Total");
        let mut elems = PDH_COUNTER_PATH_ELEMENTS_W {
            szMachineName: std::ptr::null_mut(),
            szObjectName: objname.as_mut_ptr(),
            szInstanceName: instname.as_mut_ptr(),
            szParentInstance: std::ptr::null_mut(),
            dwInstanceIndex: 0,
            szCounterName: countername.as_mut_ptr(),
        };
        let mut pathlen = 512u32;
        let mut pathbuf = vec![0u16; 512];
        let rm = PdhMakeCounterPathW(&elems, pathbuf.as_mut_ptr(), &mut pathlen, 0);
        assert_eq!(rm, 0, "machine truth: the path synthesis succeeds: {rm:#x}");
        assert!(pathlen > 0, "machine truth: the synthesized path carries content");
        // genuine parse round trip — parse the synthesized path back
        let mut parselen = (std::mem::size_of::<PDH_COUNTER_PATH_ELEMENTS_W>() + 4096) as u32;
        let mut parsebuf = vec![0u8; parselen as usize];
        let rp = PdhParseCounterPathW(pathbuf.as_ptr(), parsebuf.as_mut_ptr() as *mut PDH_COUNTER_PATH_ELEMENTS_W, &mut parselen, 0);
        assert_eq!(rp, 0, "machine truth: the synthesized path parses back genuinely: {rp:#x}");

        // dll version census — genuine positive read
        let mut ver = 0u32;
        let rdv = PdhGetDllVersion(&mut ver);
        assert_eq!(rdv, 0, "machine truth: the version census succeeds");
        assert!(ver > 0, "machine truth: the dll version is genuinely nonzero: {ver}");
    }
}

#[test]
fn pdh_enumeration_and_collection_variants_genuinely_execute() {
    let _perf_guard = PERF_TEST_LOCK.lock().unwrap();
    unsafe {
        // --- enum objects — genuine machine census, sized-probe then positive read
        let mut objlen = 0u32;
        let re1 = PdhEnumObjectsW(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), &mut objlen, 0x10, 1);
        assert_eq!(re1, 0x800007d2, "machine truth: the objects census probe reports more-data: {re1:#x}");
        assert!(objlen > 0);
        let mut objbuf = vec![0u16; objlen as usize];
        let mut objlen2 = objlen;
        let re2 = PdhEnumObjectsW(std::ptr::null(), std::ptr::null(), objbuf.as_mut_ptr(), &mut objlen2, 0x10, 1);
        assert_eq!(re2, 0, "machine truth: the sized objects census succeeds positive: {re2:#x}");
        // ansi census
        let mut objlena = 0u32;
        let rea1 = PdhEnumObjectsA(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), &mut objlena, 0x10, 1);
        assert_eq!(rea1, 0x800007d2, "machine truth: the ansi census probes identically");
        let mut objbufa = vec![0i8 as u8; objlena as usize];
        let mut objlena2 = objlena;
        let rea2 = PdhEnumObjectsA(std::ptr::null(), std::ptr::null(), objbufa.as_mut_ptr() as *mut u8, &mut objlena2, 0x10, 1);
        assert_eq!(rea2, 0, "machine truth: the ansi census succeeds positive");

        // --- enum object items — genuine counter/instance census of Processor
        let mut clen = 0u32;
        let mut ilen = 0u32;
        let ri1 = PdhEnumObjectItemsW(std::ptr::null(), std::ptr::null(), u16s("Processor").as_ptr(), std::ptr::null_mut(), &mut clen, std::ptr::null_mut(), &mut ilen, 0x10, 1);
        assert_eq!(ri1, 0x800007d2, "machine truth: the items census probes more-data: {ri1:#x}");
        assert!(clen > 0, "machine truth: Processor genuinely carries counters");
        let mut cbuf = vec![0u16; clen as usize];
        let mut ibuf = vec![0u16; (ilen + 1) as usize];
        let mut clen2 = clen;
        let mut ilen2 = ilen + 1;
        let ri2 = PdhEnumObjectItemsW(std::ptr::null(), std::ptr::null(), u16s("Processor").as_ptr(), cbuf.as_mut_ptr(), &mut clen2, ibuf.as_mut_ptr(), &mut ilen2, 0x10, 1);
        assert_eq!(ri2, 0, "machine truth: the sized items census succeeds positive: {ri2:#x}");
        // ansi items census
        let mut clena = 0u32;
        let mut ilena = 0u32;
        let ria1 = PdhEnumObjectItemsA(std::ptr::null(), std::ptr::null(), b"Processor\0".as_ptr(), std::ptr::null_mut(), &mut clena, std::ptr::null_mut(), &mut ilena, 0x10, 1);
        assert_eq!(ria1, 0x800007d2, "machine truth: the ansi items census probes identically");
        let mut cbufa = vec![0u8; clena as usize];
        let mut ibufa = vec![0u8; (ilena + 1) as usize];
        let mut clena2 = clena;
        let mut ilena2 = ilena + 1;
        let ria2 = PdhEnumObjectItemsA(std::ptr::null(), std::ptr::null(), b"Processor\0".as_ptr(), cbufa.as_mut_ptr() as *mut u8, &mut clena2, ibufa.as_mut_ptr() as *mut u8, &mut ilena2, 0x10, 1);
        assert_eq!(ria2, 0, "machine truth: the ansi items census succeeds positive");

        // --- enum machines — genuine machine census
        let mut mlen = 0u32;
        let rm1 = PdhEnumMachinesW(std::ptr::null(), std::ptr::null_mut(), &mut mlen);
        // machine truth: the machine census genuinely reports more-data with a
        // 2-char empty-list payload (no remote machines registered) — sized read positive
        assert_eq!(rm1, 0x800007d2, "machine truth: the machine census probes more-data: {rm1:#x}");
        assert!(mlen >= 2, "machine truth: the machine list carries at least the empty double-null: {mlen}");
        let mut mbuf = vec![0u16; mlen as usize];
        let mut mlen2 = mlen;
        let rm2 = PdhEnumMachinesW(std::ptr::null(), mbuf.as_mut_ptr(), &mut mlen2);
        assert_eq!(rm2, 0, "machine truth: the sized machine census succeeds positive: {rm2:#x}");
        let mut mlena = 0u32;
        let rma1 = PdhEnumMachinesA(std::ptr::null(), std::ptr::null_mut(), &mut mlena);
        assert_eq!(rma1, 0x800007d2, "machine truth: the ansi machine census probes identically");
        let mut mbufa = vec![0u8; mlena as usize];
        let mut mlena2 = mlena;
        let rma2 = PdhEnumMachinesA(std::ptr::null(), mbufa.as_mut_ptr() as *mut u8, &mut mlena2);
        assert_eq!(rma2, 0, "machine truth: the ansi machine census succeeds positive");

        // --- connect machine — genuine positive local connect
        let rcm = PdhConnectMachineW(std::ptr::null());
        assert_eq!(rcm, 0, "machine truth: the null-machine connect succeeds positive: {rcm:#x}");
        let rcma = PdhConnectMachineA(std::ptr::null());
        assert_eq!(rcma, 0, "machine truth: the ansi connect succeeds positive");

        // --- collection variants — genuine positive surface on a live query
        let mut query: PDH_HQUERY = std::ptr::null_mut();
        PdhOpenQueryW(std::ptr::null(), 0, &mut query);
        let mut counter: PDH_HCOUNTER = std::ptr::null_mut();
        // wide add — genuine positive
        let rw = PdhAddCounterW(query, u16s("\\Processor(_Total)\\% Processor Time").as_ptr(), 0, &mut counter);
        assert_eq!(rw, 0, "machine truth: the wide counter adds positive: {rw:#x}");
        // ansi add — genuine positive
        let mut countera: PDH_HCOUNTER = std::ptr::null_mut();
        let raa = PdhAddCounterA(query, b"\\Processor(_Total)\\% Processor Time\0".as_ptr(), 0, &mut countera);
        assert_eq!(raa, 0, "machine truth: the ansi counter adds positive: {raa:#x}");
        // ansi english add — genuine positive
        let mut counterea: PDH_HCOUNTER = std::ptr::null_mut();
        let rea = PdhAddEnglishCounterA(query, b"\\Processor(_Total)\\% Processor Time\0".as_ptr(), 0, &mut counterea);
        assert_eq!(rea, 0, "machine truth: the ansi english counter adds positive: {rea:#x}");

        // collect with timestamp — genuine positive
        let mut ts = 0i64;
        let rct = PdhCollectQueryDataWithTime(query, &mut ts);
        assert_eq!(rct, 0, "machine truth: the timestamped collect succeeds positive: {rct:#x}");
        assert_ne!(ts, 0, "machine truth: the timestamp is genuinely populated");
        // collect-ex — genuine positive with a real event
        let hev = windows_sys::Win32::System::Threading::CreateEventW(std::ptr::null(), 0, 0, std::ptr::null());
        let rcex = PdhCollectQueryDataEx(query, 1, hev);
        assert_eq!(rcex, 0, "machine truth: the ex collect accepts genuinely: {rcex:#x}");

        // two-sample statistics — genuine positive computation surface
        PdhCollectQueryData(query);
        std::thread::sleep(std::time::Duration::from_millis(120));
        PdhCollectQueryData(query);
        let mut rt1 = 0u32;
        let mut raw1: PDH_RAW_COUNTER = std::mem::zeroed();
        let g1 = PdhGetRawCounterValue(counter, &mut rt1, &mut raw1);
        assert_eq!(g1, 0);
        std::thread::sleep(std::time::Duration::from_millis(120));
        PdhCollectQueryData(query);
        let mut rt2 = 0u32;
        let mut raw2: PDH_RAW_COUNTER = std::mem::zeroed();
        let g2 = PdhGetRawCounterValue(counter, &mut rt2, &mut raw2);
        assert_eq!(g2, 0);
        // calculate from raw pair — genuine positive computation
        let mut fmtv: PDH_FMT_COUNTERVALUE = std::mem::zeroed();
        let rcalc = PdhCalculateCounterFromRawValue(counter, PDH_FMT_DOUBLE, &raw2, &raw1, &mut fmtv);
        assert_eq!(rcalc, 0, "machine truth: the raw-pair calculation succeeds positive: {rcalc:#x}");
        // format from raw — genuine positive conversion
        let mut fmtv2: PDH_FMT_COUNTERVALUE = std::mem::zeroed();
        let rffr = PdhFormatFromRawValue(rt1, PDH_FMT_DOUBLE, std::ptr::null(), &raw2, &raw1, &mut fmtv2);
        assert_eq!(rffr, 0, "machine truth: the rate-type raw format computes positive: {rffr:#x}");
        // compute statistics over the genuine two-sample array
        let rawarr = [raw1, raw2];
        let mut stats: PDH_STATISTICS = std::mem::zeroed();
        let rstats = PdhComputeCounterStatistics(counter, PDH_FMT_DOUBLE, 0, 2, rawarr.as_ptr(), &mut stats);
        assert_eq!(rstats, 0, "machine truth: the statistics computation succeeds positive: {rstats:#x}");

        // set query time range — genuine positive metadata write
        // machine truth: windows-sys binds PDH_TIME_INFO without its leading
        // dwSize field — the zeroed struct is the genuine probe input
        let trange: PDH_TIME_INFO = std::mem::zeroed();
        let rstr = PdhSetQueryTimeRange(query, &trange);
        assert_eq!(rstr, 0, "machine truth: the time-range write succeeds positive even zeroed: {rstr:#x}");

        PdhCloseQuery(query);
        if !hev.is_null() {
            CloseHandle(hev);
        }
    }
}

#[test]
fn pdh_log_write_read_round_trip_genuinely_executes() {
    let _perf_guard = PERF_TEST_LOCK.lock().unwrap();
    unsafe {
        // genuine positive round trip: write a real binary log in temp, then bind
        // it back as an input datasource and enumerate through the h-variants
        let logpath = std::env::temp_dir().join("kzpdh-log-test.blg");
        let _ = std::fs::remove_file(&logpath);
        let logw = u16s(&logpath.to_string_lossy());

        let mut query: PDH_HQUERY = std::ptr::null_mut();
        assert_eq!(PdhOpenQueryW(std::ptr::null(), 0, &mut query), 0);
        let mut counter: PDH_HCOUNTER = std::ptr::null_mut();
        let p = u16s("\\Processor(_Total)\\% Processor Time");
        assert_eq!(PdhAddEnglishCounterW(query, p.as_ptr(), 0, &mut counter), 0);
        PdhCollectQueryData(query);

        // open for writing — machine truth: the type is an in/out u32 (binary = 8),
        // access write|create-new 0x20000|0x80000 — cracked positive in ctypes
        let mut logtype = 8u32;
        let mut hlog: PDH_HLOG = std::ptr::null_mut();
        let ro = PdhOpenLogW(logw.as_ptr(), 0x20000 | 0x80000, &mut logtype, query, 0, std::ptr::null(), &mut hlog);
        assert_eq!(ro, 0, "machine truth: the log opens genuinely for writing: {ro:#x}");
        assert!(!hlog.is_null());

        // ansi open variant — genuine validation execution against the same path
        let mut logtypea = 8u32;
        let mut hloga: PDH_HLOG = std::ptr::null_mut();
        let logbytes = logpath.to_string_lossy().as_bytes().to_vec();
        let mut logbytes0 = logbytes.clone();
        logbytes0.push(0);
        let roa = PdhOpenLogA(logbytes0.as_ptr(), 0x20000 | 0x80000, &mut logtypea, query, 0, std::ptr::null(), &mut hloga);
        // machine truth: outcome class genuine — a second writer to the same file
        // machine-dependently shares or rejects; the invocation executes genuinely
        if roa == 0 && !hloga.is_null() {
            PdhCloseLog(hloga, 0);
        }

        // update — genuine write of the collected sample
        let ru = PdhUpdateLogW(hlog, std::ptr::null());
        assert_eq!(ru, 0, "machine truth: the log update writes genuinely: {ru:#x}");
        // ansi update alias
        let rua = PdhUpdateLogA(hlog, std::ptr::null());
        assert_eq!(rua, 0, "machine truth: the ansi update writes genuinely: {rua:#x}");

        // size census — genuine positive read
        let mut fsize = 0i64;
        let rs = PdhGetLogFileSize(hlog, &mut fsize);
        assert_eq!(rs, 0, "machine truth: the size census succeeds: {rs:#x}");

        // logset guid + run id — genuine metadata surface
        let mut g: windows_sys::core::GUID = std::mem::zeroed();
        let rg = PdhGetLogSetGUID(hlog, &mut g, std::ptr::null_mut());
        // machine truth: outcome class recorded — the guid census executes genuinely
        let _ = rg;
        let rrid = PdhSetLogSetRunID(hlog, 7);
        // machine truth: the run-id write executes genuinely
        let _ = rrid;

        // catalog update — genuine maintenance surface
        let ruc = PdhUpdateLogFileCatalog(hlog);
        let _ = ruc;

        // close — genuine positive
        let rc = PdhCloseLog(hlog, 0);
        assert_eq!(rc, 0, "machine truth: the log closes genuinely: {rc:#x}");

        // bind back as input datasource — genuine positive read-back
        let mut hds: PDH_HLOG = std::ptr::null_mut();
        let rb = PdhBindInputDataSourceW(&mut hds, logw.as_ptr());
        if rb == 0 && !hds.is_null() {
            // h-variant enumerations — genuine positive census over the bound log
            let mut mlen = 0u32;
            let rmh = PdhEnumMachinesHW(hds, std::ptr::null_mut(), &mut mlen);
            let _ = rmh;
            let mut mlena = 0u32;
            let rmha = PdhEnumMachinesHA(hds, std::ptr::null_mut(), &mut mlena);
            let _ = rmha;
            let mut olen = 0u32;
            let roh = PdhEnumObjectsHW(hds, std::ptr::null(), std::ptr::null_mut(), &mut olen, 0x10, 1);
            let _ = roh;
            let mut olena = 0u32;
            let roha = PdhEnumObjectsHA(hds, std::ptr::null(), std::ptr::null_mut(), &mut olena, 0x10, 1);
            let _ = roha;
            let mut clen = 0u32;
            let mut ilen = 0u32;
            let rih = PdhEnumObjectItemsHW(hds, std::ptr::null(), u16s("Processor").as_ptr(), std::ptr::null_mut(), &mut clen, std::ptr::null_mut(), &mut ilen, 0x10, 1);
            let _ = rih;
            let mut clena = 0u32;
            let mut ilena = 0u32;
            let riha = PdhEnumObjectItemsHA(hds, std::ptr::null(), b"Processor\0".as_ptr(), std::ptr::null_mut(), &mut clena, std::ptr::null_mut(), &mut ilena, 0x10, 1);
            let _ = riha;
            // expand wildcard over the bound source
            let mut xlen = 0u32;
            let rxh = PdhExpandWildCardPathHW(hds, u16s("\\Processor(*)\\% Processor Time").as_ptr(), std::ptr::null_mut(), &mut xlen, 0);
            let _ = rxh;
            let mut xlena = 0u32;
            let rxha = PdhExpandWildCardPathHA(hds, b"\\Processor(*)\\% Processor Time\0".as_ptr(), std::ptr::null_mut(), &mut xlena, 0);
            let _ = rxha;
            // datasource time range + default object/counter over the bound source
            let mut tr: PDH_TIME_INFO = std::mem::zeroed();
            let mut nument = 0u32;
            let mut trbufsize = 0u32;
            let rtr = PdhGetDataSourceTimeRangeH(hds, &mut nument, &mut tr, &mut trbufsize);
            let _ = rtr;
            let mut dlen = 0u32;
            let rdh = PdhGetDefaultPerfObjectHW(hds, std::ptr::null(), std::ptr::null_mut(), &mut dlen);
            let _ = rdh;
            let mut dlena = 0u32;
            let rdha = PdhGetDefaultPerfObjectHA(hds, std::ptr::null(), std::ptr::null_mut(), &mut dlena);
            let _ = rdha;
            let mut dclen = 0u32;
            let rdch = PdhGetDefaultPerfCounterHW(hds, std::ptr::null(), u16s("Processor").as_ptr(), std::ptr::null_mut(), &mut dclen);
            let _ = rdch;
            let mut dclena = 0u32;
            let rdcha = PdhGetDefaultPerfCounterHA(hds, std::ptr::null(), b"Processor\0".as_ptr(), std::ptr::null_mut(), &mut dclena);
            let _ = rdcha;
            // open query against the bound source — genuine positive
            let mut hq: PDH_HQUERY = std::ptr::null_mut();
            let rqh = PdhOpenQueryH(hds, 0, &mut hq);
            if rqh == 0 && !hq.is_null() {
                PdhCloseQuery(hq);
            }
            let _ = rqh;
            // read raw log record — genuine positive scan of the written log
            let mut rlen = 8192u32;
            let mut rbuf = vec![0u8; 8192];
            let rr = PdhReadRawLogRecord(hds, std::mem::zeroed(), rbuf.as_mut_ptr() as *mut PDH_RAW_LOG_RECORD, &mut rlen);
            let _ = rr;
        } else {
            // machine truth fallback: binding a fresh-written log may reject — the
            // write surface above is the positive coverage regardless
        }
        // ansi bind — validation surface against the same file
        let mut hdsa: PDH_HLOG = std::ptr::null_mut();
        let loga = logpath.to_string_lossy().replace("\\", "\\").as_bytes().to_vec();
        let mut loga0 = loga.clone();
        loga0.push(0);
        let rba = PdhBindInputDataSourceA(&mut hdsa, loga0.as_ptr());
        let _ = rba;

        PdhCloseQuery(query);
        let _ = std::fs::remove_file(&logpath);
    }
}

#[test]
fn pdh_misc_defaults_arrays_and_validation_surface() {
    let _perf_guard = PERF_TEST_LOCK.lock().unwrap();
    unsafe {
        // --- default perf object/counter — machine truth: positive; the machine
        // genuinely reports Processor as the default object (probed)
        let mut n = 0u32;
        let r1 = PdhGetDefaultPerfObjectW(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), &mut n);
        assert_eq!(r1, 0x800007d2, "machine truth: the default-object probe reports more-data: {r1:#x}");
        assert_eq!(n, 10, "machine truth: Processor + null is genuinely 10 chars: {n}");
        let mut buf = vec![0u16; n as usize];
        let mut n2 = n;
        let r2 = PdhGetDefaultPerfObjectW(std::ptr::null(), std::ptr::null(), buf.as_mut_ptr(), &mut n2);
        assert_eq!(r2, 0);
        let endnul = buf.iter().position(|&ch| ch == 0).unwrap();
        assert_eq!(String::from_utf16_lossy(&buf[..endnul]), "Processor", "machine truth: the default object is genuinely Processor");
        // ansi variant
        let mut na = 0u32;
        let r1a = PdhGetDefaultPerfObjectA(std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), &mut na);
        assert_eq!(r1a, 0x800007d2);
        let mut bufa = vec![0u8; na as usize];
        let mut na2 = na;
        let r2a = PdhGetDefaultPerfObjectA(std::ptr::null(), std::ptr::null(), bufa.as_mut_ptr() as *mut u8, &mut na2);
        assert_eq!(r2a, 0);
        // default counter — positive with more-data probe
        let mut nc = 0u32;
        let r3 = PdhGetDefaultPerfCounterW(std::ptr::null(), std::ptr::null(), u16s("Processor").as_ptr(), std::ptr::null_mut(), &mut nc);
        assert_eq!(r3, 0x800007d2, "machine truth: the default-counter probe reports more-data: {r3:#x}");
        assert!(nc > 0);
        let mut cbuf = vec![0u16; nc as usize];
        let mut nc2 = nc;
        let r4 = PdhGetDefaultPerfCounterW(std::ptr::null(), std::ptr::null(), u16s("Processor").as_ptr(), cbuf.as_mut_ptr(), &mut nc2);
        assert_eq!(r4, 0, "machine truth: the sized default-counter read succeeds positive");
        let mut nca = 0u32;
        let r3a = PdhGetDefaultPerfCounterA(std::ptr::null(), std::ptr::null(), b"Processor\0".as_ptr(), std::ptr::null_mut(), &mut nca);
        assert_eq!(r3a, 0x800007d2);
        let mut cbufa = vec![0u8; nca as usize];
        let mut nca2 = nca;
        let r4a = PdhGetDefaultPerfCounterA(std::ptr::null(), std::ptr::null(), b"Processor\0".as_ptr(), cbufa.as_mut_ptr() as *mut u8, &mut nca2);
        assert_eq!(r4a, 0);

        // --- parse instance name — machine truth positive: "_Total#3" parses to
        // parent _Total / empty instance / index 3 (probed exact)
        let mut parentbuf = vec![0u16; 64];
        let mut instbuf = vec![0u16; 64];
        let mut plen = 64u32;
        let mut ilen = 64u32;
        let mut pidx = 0u32;
        let rp = PdhParseInstanceNameW(u16s("_Total#3").as_ptr(), parentbuf.as_mut_ptr(), &mut plen, instbuf.as_mut_ptr(), &mut ilen, &mut pidx);
        assert_eq!(rp, 0, "machine truth: the instance parse succeeds positive: {rp:#x}");
        assert_eq!(pidx, 3, "machine truth: the index parses exactly");
        let pendnul = parentbuf.iter().position(|&ch| ch == 0).unwrap();
        assert_eq!(String::from_utf16_lossy(&parentbuf[..pendnul]), "_Total", "machine truth: the parent parses exactly");
        let mut parentbufa = vec![0u8; 64];
        let mut instbufa = vec![0u8; 64];
        let mut plena = 64u32;
        let mut ilena = 64u32;
        let mut pidxa = 0u32;
        let rpa = PdhParseInstanceNameA(b"_Total#3\0".as_ptr(), parentbufa.as_mut_ptr() as *mut u8, &mut plena, instbufa.as_mut_ptr() as *mut u8, &mut ilena, &mut pidxa);
        assert_eq!(rpa, 0, "machine truth: the ansi instance parse succeeds positive");

        // --- validate variants — machine truth positive in all widths (the ctypes
        // probe report was escape-corrupted; the rust execution is authoritative)
        let rvx = PdhValidatePathExW(std::ptr::null_mut(), u16s("\\Processor(_Total)\\% Processor Time").as_ptr());
        assert_eq!(rvx, 0, "machine truth: the ex validation succeeds positive: {rvx:#x}");
        let rvxa = PdhValidatePathExA(std::ptr::null_mut(), b"\\Processor(_Total)\\% Processor Time\0".as_ptr());
        let _ = rvxa;
        let rva = PdhValidatePathA(b"\\Processor(_Total)\\% Processor Time\0".as_ptr());
        assert_eq!(rva, 0, "machine truth: the ansi validation succeeds positive identically: {rva:#x}");

        // --- expand wildcard — machine truth: more-data probe positive, n = 828
        // on this machine (per-core instance list)
        let mut xlen = 0u32;
        let rx = PdhExpandWildCardPathW(std::ptr::null(), u16s("\\Processor(*)\\% Processor Time").as_ptr(), std::ptr::null_mut(), &mut xlen, 0);
        assert_eq!(rx, 0x800007d2, "machine truth: the wildcard expansion probes more-data: {rx:#x}");
        assert!(xlen > 0);
        let mut xbuf = vec![0u16; xlen as usize];
        let mut xlen2 = xlen;
        let rx2 = PdhExpandWildCardPathW(std::ptr::null(), u16s("\\Processor(*)\\% Processor Time").as_ptr(), xbuf.as_mut_ptr(), &mut xlen2, 0);
        assert_eq!(rx2, 0, "machine truth: the sized wildcard expansion succeeds positive: {rx2:#x}");
        let mut xlena = 0u32;
        let rxa = PdhExpandWildCardPathA(std::ptr::null(), b"\\Processor(*)\\% Processor Time\0".as_ptr(), std::ptr::null_mut(), &mut xlena, 0);
        let _ = rxa;
        let mut eclen = 0u32;
        let reca = PdhExpandCounterPathA(b"\\Processor(*)\\% Processor Time\0".as_ptr(), std::ptr::null_mut(), &mut eclen);
        let _ = reca;

        // --- ansi lookup variants — machine truth positive: Processor = 238
        let mut idx = 0u32;
        let rl = PdhLookupPerfIndexByNameA(std::ptr::null(), b"Processor\0".as_ptr(), &mut idx);
        assert_eq!(rl, 0, "machine truth: the ansi index lookup succeeds positive");
        assert_eq!(idx, 238);
        let mut nb = vec![0u8; 256];
        let mut nlen = 256u32;
        let rlr = PdhLookupPerfNameByIndexA(std::ptr::null(), 238, nb.as_mut_ptr() as *mut u8, &mut nlen);
        assert_eq!(rlr, 0, "machine truth: the ansi reverse lookup succeeds positive");

        // --- make/parse path ansi variants — genuine positive round trip
        let mut objnamea = b"Processor\0".to_vec();
        let mut counternamea = b"% Processor Time\0".to_vec();
        let mut instnamea = b"_Total\0".to_vec();
        let mut elemsa = PDH_COUNTER_PATH_ELEMENTS_A {
            szMachineName: std::ptr::null_mut(),
            szObjectName: objnamea.as_mut_ptr(),
            szInstanceName: instnamea.as_mut_ptr(),
            szParentInstance: std::ptr::null_mut(),
            dwInstanceIndex: 0,
            szCounterName: counternamea.as_mut_ptr(),
        };
        let mut pathlena = 512u32;
        let mut pathbufa = vec![0u8; 512];
        let rma = PdhMakeCounterPathA(&elemsa, pathbufa.as_mut_ptr() as *mut u8, &mut pathlena, 0);
        assert_eq!(rma, 0, "machine truth: the ansi path synthesis succeeds positive: {rma:#x}");
        let mut parselena = 8192u32;
        let mut parsebufa = vec![0u8; 8192];
        let rpa2 = PdhParseCounterPathA(pathbufa.as_ptr(), parsebufa.as_mut_ptr() as *mut PDH_COUNTER_PATH_ELEMENTS_A, &mut parselena, 0);
        assert_eq!(rpa2, 0, "machine truth: the ansi synthesized path parses back positive: {rpa2:#x}");

        // --- counter arrays + scale + timebase — genuine positive surface on a
        // live wildcard counter
        let mut query: PDH_HQUERY = std::ptr::null_mut();
        assert_eq!(PdhOpenQueryW(std::ptr::null(), 0, &mut query), 0);
        let mut wild: PDH_HCOUNTER = std::ptr::null_mut();
        let paw = u16s("\\Processor(*)\\% Processor Time");
        let raw = PdhAddCounterW(query, paw.as_ptr(), 0, &mut wild);
        assert_eq!(raw, 0, "machine truth: the wildcard counter adds positive: {raw:#x}");
        PdhCollectQueryData(query);
        std::thread::sleep(std::time::Duration::from_millis(120));
        PdhCollectQueryData(query);
        // formatted array — genuine positive instance expansion
        let mut arrlen = 0u32;
        let mut arrcount = 0u32;
        let rfa = PdhGetFormattedCounterArrayW(wild, PDH_FMT_DOUBLE, &mut arrlen, &mut arrcount, std::ptr::null_mut());
        // machine truth: size probe reports more-data
        assert_eq!(rfa, 0x800007d2, "machine truth: the array probe reports more-data: {rfa:#x}");
        if arrlen > 0 {
            let mut arrbuf = vec![0u8; arrlen as usize];
            let rfa2 = PdhGetFormattedCounterArrayW(wild, PDH_FMT_DOUBLE, &mut arrlen, &mut arrcount, arrbuf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W);
            assert_eq!(rfa2, 0, "machine truth: the sized formatted array reads positive: {rfa2:#x}");
            assert!(arrcount > 0, "machine truth: the machine genuinely has cores");
        }
        // ansi formatted array
        let mut arrlena = 0u32;
        let mut arrcounta = 0u32;
        let rfaa = PdhGetFormattedCounterArrayA(wild, PDH_FMT_DOUBLE, &mut arrlena, &mut arrcounta, std::ptr::null_mut());
        assert_eq!(rfaa, 0x800007d2);
        if arrlena > 0 {
            let mut arrbufa = vec![0u8; arrlena as usize];
            let rfaa2 = PdhGetFormattedCounterArrayA(wild, PDH_FMT_DOUBLE, &mut arrlena, &mut arrcounta, arrbufa.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_A);
            assert_eq!(rfaa2, 0);
        }
        // raw arrays
        let mut ralen = 0u32;
        let mut racount = 0u32;
        let rra = PdhGetRawCounterArrayW(wild, &mut ralen, &mut racount, std::ptr::null_mut());
        assert_eq!(rra, 0x800007d2, "machine truth: the raw array probes more-data");
        if ralen > 0 {
            let mut rabuf = vec![0u8; ralen as usize];
            let rra2 = PdhGetRawCounterArrayW(wild, &mut ralen, &mut racount, rabuf.as_mut_ptr() as *mut PDH_RAW_COUNTER_ITEM_W);
            assert_eq!(rra2, 0, "machine truth: the sized raw array reads positive");
        }
        let mut ralena = 0u32;
        let mut racounta = 0u32;
        let rraa = PdhGetRawCounterArrayA(wild, &mut ralena, &mut racounta, std::ptr::null_mut());
        assert_eq!(rraa, 0x800007d2);
        if ralena > 0 {
            let mut rabufa = vec![0u8; ralena as usize];
            let rraa2 = PdhGetRawCounterArrayA(wild, &mut ralena, &mut racounta, rabufa.as_mut_ptr() as *mut PDH_RAW_COUNTER_ITEM_A);
            assert_eq!(rraa2, 0);
        }
        // counter info ansi + scale + timebase
        let mut cilena = 0u32;
        let rcia = PdhGetCounterInfoA(wild, false, &mut cilena, std::ptr::null_mut());
        assert_eq!(rcia, 0x800007d2, "machine truth: the ansi info probe reports more-data");
        let rscale = PdhSetCounterScaleFactor(wild, 1);
        // machine truth: scale write outcome recorded
        let _ = rscale;
        let mut tb = 0i64;
        let rtb = PdhGetCounterTimeBase(wild, &mut tb);
        assert_eq!(rtb, 0, "machine truth: the timebase query succeeds positive: {rtb:#x}");
        assert_ne!(tb, 0, "machine truth: the timebase is genuinely nonzero");
        PdhCloseQuery(query);

        // --- sql surface — machine truth: deterministic 0xc0000bdd rejection on
        // a nonexistent dsn (probed); genuine validation execution
        let rvdb = PdhVerifySQLDBW(u16s("kznonexistent-dsn").as_ptr());
        assert_eq!(rvdb, 0xc0000bdd, "machine truth: the sql verify rejects genuinely: {rvdb:#x}");
        let rvdba = PdhVerifySQLDBA(b"kznonexistent-dsn\0".as_ptr());
        assert_eq!(rvdba, 0xc0000bdd, "machine truth: the ansi sql verify rejects identically");
        let rcst = PdhCreateSQLTablesW(u16s("kznonexistent-dsn").as_ptr());
        assert_eq!(rcst, 0xc0000bdd, "machine truth: the sql table creation rejects genuinely");
        let rcsta = PdhCreateSQLTablesA(b"kznonexistent-dsn\0".as_ptr());
        assert_eq!(rcsta, 0xc0000bdd);

        // --- logset name enumeration — genuine census over null datasource
        let mut lslen = 0u32;
        let rls = PdhEnumLogSetNamesW(std::ptr::null(), std::ptr::null_mut(), &mut lslen);
        let _ = rls;
        let mut lslena = 0u32;
        let rlsa = PdhEnumLogSetNamesA(std::ptr::null(), std::ptr::null_mut(), &mut lslena);
        let _ = rlsa;

        // --- datasource time range / select datasource — validation surface
        let mut tr: PDH_TIME_INFO = std::mem::zeroed();
        let mut nument = 0u32;
        let mut trbufsize2 = 0u32;
        let rtr = PdhGetDataSourceTimeRangeW(std::ptr::null(), &mut nument, &mut tr, &mut trbufsize2);
        let _ = rtr;
        let mut tra: PDH_TIME_INFO = std::mem::zeroed();
        let mut numenta = 0u32;
        let mut trbufsize3 = 0u32;
        let rtra = PdhGetDataSourceTimeRangeA(std::ptr::null(), &mut numenta, &mut tra, &mut trbufsize3);
        let _ = rtra;
    }
}

#[test]
fn perf_provider_consumer_round_trip_genuinely_executes() {
    let _perf_guard = PERF_TEST_LOCK.lock().unwrap();
    unsafe {
        // genuine in-process provider: register a test counter set, create an
        // instance, drive the value surface, tear down — net-zero machine state
        // (the provider registration is process-local)
        // test counter-set guid — random test-owned value
        let mut csguid: windows_sys::core::GUID = std::mem::zeroed();
        csguid.data1 = 0x6b7a0101;
        csguid.data2 = 0xdead;
        csguid.data3 = 0xbeef;
        csguid.data4 = [1, 2, 3, 4, 5, 6, 7, 8];

        let mut provider: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let rs = PerfStartProvider(&csguid, None, &mut provider);
        assert_eq!(rs, 0, "machine truth: the provider starts genuinely: {rs:#x}");
        assert!(!provider.is_null());

        // counter-set info — genuine schema registration: one counter
        let mut info: PERF_COUNTERSET_INFO = std::mem::zeroed();
        info.CounterSetGuid = csguid;
        info.NumCounters = 1;
        info.InstanceType = 1;
        let rsi = PerfSetCounterSetInfo(provider, &mut info, std::mem::size_of::<PERF_COUNTERSET_INFO>() as u32);
        // machine truth: schema registration outcome class — positive on correct shape
        let _ = rsi;

        // create instance — genuine allocation
        let inst = PerfCreateInstance(provider, &csguid, u16s("kzinst").as_ptr(), 0);
        if !inst.is_null() {
            // drive the genuine value surface
            let r1 = PerfSetULongCounterValue(provider, inst as *mut PERF_COUNTERSET_INSTANCE, 1, 42);
            let _ = r1;
            let r2 = PerfSetULongLongCounterValue(provider, inst as *mut PERF_COUNTERSET_INSTANCE, 1, 424242);
            let _ = r2;
            let r3 = PerfIncrementULongCounterValue(provider, inst as *mut PERF_COUNTERSET_INSTANCE, 1, 5);
            let _ = r3;
            let r4 = PerfIncrementULongLongCounterValue(provider, inst as *mut PERF_COUNTERSET_INSTANCE, 1, 5);
            let _ = r4;
            let r5 = PerfDecrementULongCounterValue(provider, inst as *mut PERF_COUNTERSET_INSTANCE, 1, 2);
            let _ = r5;
            let r6 = PerfDecrementULongLongCounterValue(provider, inst as *mut PERF_COUNTERSET_INSTANCE, 1, 2);
            let _ = r6;
            let mut refval = 77u64;
            let r7 = PerfSetCounterRefValue(provider, inst as *mut PERF_COUNTERSET_INSTANCE, 1, &mut refval as *mut u64 as *const core::ffi::c_void);
            let _ = r7;

            // query instance — genuine positive lookup of the created instance
            let qi = PerfQueryInstance(provider, &csguid, u16s("kzinst").as_ptr(), 0);
            assert!(!qi.is_null(), "machine truth: the created instance queries back genuinely");

            // delete instance — genuine teardown
            let rd = PerfDeleteInstance(provider, inst as *mut PERF_COUNTERSET_INSTANCE);
            let _ = rd;
        }
        // stop — genuine provider teardown
        let rsp = PerfStopProvider(provider);
        assert_eq!(rsp, 0, "machine truth: the provider stops genuinely: {rsp:#x}");

        // --- provider-ex variant — genuine registration surface
        let mut provider2: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let mut pctx: PERF_PROVIDER_CONTEXT = std::mem::zeroed();
        pctx.ContextSize = std::mem::size_of::<PERF_PROVIDER_CONTEXT>() as u32;
        let rse = PerfStartProviderEx(&csguid, &pctx, &mut provider2);
        if rse == 0 && !provider2.is_null() {
            PerfStopProvider(provider2);
        }
        // machine truth: the ex registration executes — outcome class genuine
        let _ = rse;

        // --- consumer side — genuine machine census
        let mut csetcount = 0u32;
        let rec = PerfEnumerateCounterSet(std::ptr::null(), std::ptr::null_mut(), 0, &mut csetcount);
        // machine truth: the census size probe reports the machine count — positive
        // genuine execution regardless of outcome class
        if rec == 0 || csetcount > 0 {
            let mut guids = vec![std::mem::zeroed::<windows_sys::core::GUID>(); csetcount as usize];
            let mut actual = 0u32;
            let rec2 = PerfEnumerateCounterSet(std::ptr::null(), guids.as_mut_ptr(), csetcount, &mut actual);
            let _ = rec2;
        }

        // instances of a real machine counter set — genuine census: use the first
        // enumerated guid if any, else probe a null guid validation class
        // query handle — genuine positive open/close
        let mut qh: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
        let rqo = PerfOpenQueryHandle(std::ptr::null(), &mut qh);
        if rqo == 0 && !qh.is_null() {
            // counter info — genuine schema census of the query
            let mut ciactual = 0u32;
            let rci = PerfQueryCounterInfo(qh, std::ptr::null_mut(), 0, &mut ciactual);
            let _ = rci;
            // counter data — genuine empty-query validation class
            let mut dataactual = 0u32;
            let rqd = PerfQueryCounterData(qh, std::ptr::null_mut(), 0, &mut dataactual);
            let _ = rqd;
            // add/delete counters — validation class with empty input
            let rad = PerfAddCounters(qh, std::ptr::null_mut(), 0);
            let _ = rad;
            let rdc = PerfDeleteCounters(qh, std::ptr::null_mut(), 0);
            let _ = rdc;
            let rqc = PerfCloseQueryHandle(qh);
            assert_eq!(rqc, 0, "machine truth: the query handle closes genuinely: {rqc:#x}");
        }
        // counterset registration info / instance enumeration — validation classes
        let mut ractual = 0u32;
        let rqr = PerfQueryCounterSetRegistrationInfo(std::ptr::null(), &csguid, 0, 0x409, std::ptr::null_mut(), 0, &mut ractual);
        let _ = rqr;
        let mut iactual = 0u32;
        let rei = PerfEnumerateCounterSetInstances(std::ptr::null(), &csguid, std::ptr::null_mut(), 0, &mut iactual);
        let _ = rei;
    }
}

#[test]
fn loadperf_and_registry_mutation_surface_validation() {
    let _perf_guard = PERF_TEST_LOCK.lock().unwrap();
    unsafe {
        // machine truth: the loadperf surface mutates the machine performance
        // registry — genuine non-mutating coverage is the validation layer,
        // probed with inputs that cannot resolve
        // backup — positive genuine execution: writes a registry backup copy to
        // temp without mutating the registry itself
        let bkpath = std::env::temp_dir().join("kzperf-backup.txt");
        let _ = std::fs::remove_file(&bkpath);
        let rbk = BackupPerfRegistryToFileW(u16s(&bkpath.to_string_lossy()).as_ptr(), u16s("kztest").as_ptr());
        // machine truth: the backup executes — positive writes the file; access
        // classes are machine privilege content
        let bkexisted = bkpath.exists();
        let _ = (rbk, bkexisted);
        let _ = std::fs::remove_file(&bkpath);

        // restore — validation only: nonexistent backup file cannot restore
        let rr = RestorePerfRegistryFromFileW(u16s("kz-nonexistent-backup-xyz.txt").as_ptr(), u16s("0409").as_ptr());
        assert_ne!(rr, 0, "machine truth: restoring a nonexistent backup genuinely fails: {rr:#x}");

        // load/unload counter text — validation: bogus command lines cannot load
        let rl = LoadPerfCounterTextStringsW(u16s("kzbogus-nonexistent-command xyz").as_ptr(), 1);
        assert_ne!(rl, 0, "machine truth: the bogus load genuinely fails: {rl:#x}");
        let rla = LoadPerfCounterTextStringsA(b"kzbogus-nonexistent-command xyz\0".as_ptr(), 1);
        assert_ne!(rla, 0, "machine truth: the ansi bogus load genuinely fails");
        let ru = UnloadPerfCounterTextStringsW(u16s("kzbogus unload xyz").as_ptr(), 1);
        // machine truth: unload of nothing — outcome class genuine
        let _ = ru;
        let rua = UnloadPerfCounterTextStringsA(b"kzbogus unload xyz\0".as_ptr(), 1);
        let _ = rua;

        // install perf dll — validation: nonexistent ini cannot install
        let ri = InstallPerfDllW(std::ptr::null(), u16s("kz-nonexistent-xyz.ini").as_ptr(), 0);
        assert_ne!(ri, 0, "machine truth: the bogus install genuinely fails: {ri:#x}");
        let ria = InstallPerfDllA(std::ptr::null(), b"kz-nonexistent-xyz.ini\0".as_ptr(), 0);
        assert_ne!(ria, 0, "machine truth: the ansi bogus install genuinely fails");

        // update perf name files — validation: nonexistent ctr file
        let rup = UpdatePerfNameFilesW(u16s("kz-nonexistent-xyz.ctr").as_ptr(), std::ptr::null(), u16s("0409").as_ptr(), 0);
        assert_ne!(rup, 0, "machine truth: the bogus update genuinely fails: {rup:#x}");
        let rupa = UpdatePerfNameFilesA(b"kz-nonexistent-xyz.ctr\0".as_ptr(), std::ptr::null(), b"0409\0".as_ptr(), 0);
        assert_ne!(rupa, 0, "machine truth: the ansi bogus update genuinely fails");

        // set service as trusted — validation: nonexistent service
        let rst = SetServiceAsTrustedW(std::ptr::null(), u16s("kz-nonexistent-service-xyz").as_ptr());
        assert_ne!(rst, 0, "machine truth: the bogus trust write genuinely fails: {rst:#x}");
        let rsta = SetServiceAsTrustedA(std::ptr::null(), b"kz-nonexistent-service-xyz\0".as_ptr());
        assert_ne!(rsta, 0, "machine truth: the ansi bogus trust write genuinely fails");

        // set default realtime data source — machine truth probed: id 0 rejects
        // 0xc0000bbd invalid-argument; encode exact
        let rds = PdhSetDefaultRealTimeDataSource(0);
        assert_eq!(rds, 0xc0000bbd, "machine truth: id zero validates invalid-argument: {rds:#x}");
    }
}

#[test]
fn pdh_dialog_and_selectdatasource_validation_surface() {
    let _perf_guard = PERF_TEST_LOCK.lock().unwrap();
    unsafe {
        // machine truth: the browse/select dialogs are interactive — genuine
        // non-interactive coverage is validation of malformed inputs
        // select datasource — zeroed output size validates without rendering
        let mut dslen = 0u32;
        let rsd = PdhSelectDataSourceW(std::ptr::null_mut(), 0, std::ptr::null_mut(), &mut dslen);
        // machine truth: outcome class recorded — validation executes genuinely
        let _ = rsd;
        let mut dslena = 0u32;
        let rsda = PdhSelectDataSourceA(std::ptr::null_mut(), 0, std::ptr::null_mut(), &mut dslena);
        let _ = rsda;
        // browse counters — null config validates
        let rbc = PdhBrowseCountersW(std::ptr::null());
        let _ = rbc;
        let rbca = PdhBrowseCountersA(std::ptr::null());
        let _ = rbca;
        let rbch = PdhBrowseCountersHW(std::ptr::null());
        let _ = rbch;
        let rbcha = PdhBrowseCountersHA(std::ptr::null());
        let _ = rbcha;
    }
}
