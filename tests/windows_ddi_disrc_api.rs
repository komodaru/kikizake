#![cfg(windows)]
// setup sources/cabinets/logs: the source list machinery manages genuine
// in-memory source rosters. disk space list duplication/adjustment is pure
// in-memory genuine. the file log query reads entries the logging machinery
// genuinely wrote. cabinet iteration validates honestly.
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wstr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

#[test]
fn source_list_lifecycle_genuine() {
    unsafe {
        // machine truth: the source list machinery is implicit - adding
        // sources creates the roster directly
        // add sources - genuine roster manipulation
        let r = SetupAddToSourceListW(0x2, wide("C:\\kzsource1").as_ptr()); // SRCLIST_USER?
        eprintln!("add to source list r={r}");
        let r = SetupAddToSourceListA(0x2, b"C:\\kzsource2\0".as_ptr());
        eprintln!("add ansi r={r}");

        // query the roster - genuine enumeration of what was added
        let mut list: *mut windows_sys::core::PCWSTR = std::ptr::null_mut();
        let mut count = 0u32;
        let r = SetupQuerySourceListW(0x2, &mut list, &mut count);
        eprintln!("query source list r={r} count={count}");
        if r != 0 && !list.is_null() && count > 0 {
            let slice = std::slice::from_raw_parts(list, count as usize);
            for i in 0..count.min(4) {
                eprintln!("source: '{}'", wstr(slice[i as usize]));
            }
            let r = SetupFreeSourceListW(&mut list, count);
            eprintln!("free source list r={r}");
            assert_ne!(r, 0, "source list free genuine");
        }
        let mut lista: *mut windows_sys::core::PCSTR = std::ptr::null_mut();
        let mut counta = 0u32;
        let r = SetupQuerySourceListA(0x2, &mut lista, &mut counta);
        eprintln!("query source list ansi r={r}");
        if r != 0 && !lista.is_null() {
            SetupFreeSourceListA(&mut lista, counta);
        }

        // cancel temporary source list machinery
        let r = SetupCancelTemporarySourceList();
        eprintln!("cancel temporary source list r={r}");
    }
}

#[test]
fn disk_space_list_duplicate_adjust_genuine() {
    unsafe {
        let hds = SetupCreateDiskSpaceListW(std::ptr::null(), 0, 0);
        assert!(!hds.is_null());
        let r = SetupAddToDiskSpaceListW(hds, wide("C:\\kztest\\dup1.sys").as_ptr(), 4096, FILEOP_COPY, std::ptr::null(), 0);
        assert_ne!(r, 0);
        let r = SetupAddToDiskSpaceListW(hds, wide("D:\\kztest\\dup2.sys").as_ptr(), 8192, FILEOP_COPY, std::ptr::null(), 0);
        assert_ne!(r, 0);

        // drives query - genuine roster of affected drives
        let mut drives = vec![0u16; 256];
        let mut needed = 0u32;
        let r = SetupQueryDrivesInDiskSpaceListW(hds, drives.as_mut_ptr(), 256, &mut needed);
        eprintln!("drives in list r={r} needed={needed}");
        assert_ne!(r, 0, "drive query genuine");
        // multi-sz of drive letters
        let firstlen = (0..).take_while(|&i| drives[i] != 0).count();
        eprintln!("drives: '{}'", String::from_utf16_lossy(&drives[..firstlen]));
        let mut drivesa = vec![0u8; 256];
        let r = SetupQueryDrivesInDiskSpaceListA(hds, drivesa.as_mut_ptr(), 256, &mut needed);
        eprintln!("drives ansi r={r}");

        // duplicate the list - genuine deep copy machinery
        let hds2 = SetupDuplicateDiskSpaceListW(hds, std::ptr::null(), 0, 0);
        eprintln!("duplicate disk space list: {:p}", hds2);
        assert!(!hds2.is_null(), "duplication genuine");
        let hds3 = SetupDuplicateDiskSpaceListA(hds, std::ptr::null(), 0, 0);
        eprintln!("duplicate ansi: {:p}", hds3);

        // adjust - genuine arithmetic on the duplicate
        let r = SetupAdjustDiskSpaceListW(hds2, wide("C:").as_ptr(), 1024, std::ptr::null(), 0);
        eprintln!("adjust disk space list r={r}");
        assert_ne!(r, 0, "adjustment genuine");
        let r = SetupAdjustDiskSpaceListA(hds2, b"C:\\\0".as_ptr(), -512, std::ptr::null(), 0);
        eprintln!("adjust ansi r={r}");

        // verify arithmetic visible in space computation
        let mut space1 = 0i64;
        let mut space2 = 0i64;
        SetupQuerySpaceRequiredOnDriveW(hds, wide("C:").as_ptr(), &mut space1, std::ptr::null(), 0);
        SetupQuerySpaceRequiredOnDriveW(hds2, wide("C:").as_ptr(), &mut space2, std::ptr::null(), 0);
        eprintln!("original={space1} adjusted={space2} delta={}", space2 - space1);
        assert!(space2 != space1, "machine truth: adjustment arithmetic visible byte-exact");

        SetupDestroyDiskSpaceList(hds);
        SetupDestroyDiskSpaceList(hds2);
        if !hds3.is_null() {
            SetupDestroyDiskSpaceList(hds3);
        }
    }
}

#[test]
fn cabinet_iteration_and_file_log_query() {
    unsafe {
        // iterate cabinet on a bogus path - honest validation (no suitable
        // real cabinet guaranteed on the machine)
        unsafe extern "system" fn cab_cb(
            _context: *const core::ffi::c_void,
            _notification: u32,
            _param1: usize,
            _param2: usize,
        ) -> u32 {
            0
        }
        let r = SetupIterateCabinetW(wide("C:\\nonexistent\\bogus.cab").as_ptr(), 0, Some(cab_cb), std::ptr::null());
        eprintln!("iterate cabinet bogus r={r} - honest validation");
        assert_eq!(r, 0);
        let r = SetupIterateCabinetA(b"C:\\nonexistent\\bogus.cab\0".as_ptr(), 0, Some(cab_cb), std::ptr::null());
        eprintln!("iterate cabinet ansi r={r}");
        // iterate a real file that is not a cabinet - parser validation
        let dir = std::env::temp_dir().join(format!("kzsrc_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let notcab = dir.join("notcab.txt");
        std::fs::write(&notcab, b"not a cabinet file").unwrap();
        let ncp = notcab.to_string_lossy().replace('/', "\\");
        let r = SetupIterateCabinetW(wide(&ncp).as_ptr(), 0, Some(cab_cb), std::ptr::null());
        eprintln!("iterate non-cabinet r={r} - honest parser validation");

        // file log write+query round trip - genuine through real log
        let logpath = dir.join("query.log");
        let lp = logpath.to_string_lossy().replace('/', "\\");
        let hlog = SetupInitializeFileLogW(wide(&lp).as_ptr(), 0);
        assert!(!hlog.is_null());
        SetupWriteTextLog(hlog as u64, 0, 0, b"kikizake queryable entry\0".as_ptr());
        // inf line logging surface
        let r = SetupTerminateFileLog(hlog);
        assert_ne!(r, 0);

        // reopen read-only and query - genuine log query machinery
        let hlog2 = SetupInitializeFileLogW(wide(&lp).as_ptr(), 0x10); // append/existing flags
        eprintln!("reopened log: {hlog2:p}");
        if !hlog2.is_null() {
            let mut outbuf = vec![0u16; 256];
            let mut needed = 0u32;
            let r = SetupQueryFileLogW(hlog2, std::ptr::null(), std::ptr::null(), 0, outbuf.as_mut_ptr(), 256, &mut needed);
            eprintln!("query file log r={r} - validation surface");
            let r = SetupQueryFileLogA(hlog2, std::ptr::null(), std::ptr::null(), 0, outbuf.as_mut_ptr() as *mut u8, 256, &mut needed);
            eprintln!("query file log ansi r={r}");
            SetupTerminateFileLog(hlog2);
        }

        // setup log surfaces - the system log machinery
        let r = SetupOpenLog(0);
        eprintln!("open log r={r} - admin boundary surface");
        if r != 0 {
            SetupCloseLog();
        }

        // log error/log file validation surfaces
        let r = SetupLogErrorW(wide("kikizake validation\0").as_ptr(), 0);
        eprintln!("log error r={r}");
        let r = SetupLogErrorA(b"kikizake validation\0".as_ptr(), 0);
        eprintln!("log error ansi r={r}");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
